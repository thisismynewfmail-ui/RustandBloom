//! What is strung, and what two old houses make of powder and of the sun: bows for whoever keeps one (Hob, Shirakawa,
//! Sethar, nobody in particular), crossbows out of four workshops (Hob, Eisenbart, Wrackham, Verrier), the matchlocks of
//! Shirakawa, and what the House of Sethar carries into the desert or holds at the hip.
//!
//! There are no pictures of any of these. They were made to stand beside `concept_special_shotgun_00`,
//! `concept_blunderbust_00` and `concept_pistol_alien_00`: long bars on their corners, squares on their corners for whatever is
//! worth looking at, thin sheet for the small works, and gold no yellower than it is there.
//!
//! Nearly everything here is bent, so nearly everything is made with `chain`: boxes end to end, mitred. And nearly
//! everything here moves, so what a string does is worked out (`give`) and not guessed: a limb turns about the end of the
//! handle, half the string turns about the tip of the limb, and at the end of the way the two halves meet where they should.

use super::*;
use crate::kit::{Bone, Cut, Face, Joint, Palm, F, P3};
use crate::look::*;
use crate::paint::{Facing, Mat, Tile, Weave};
use glam::{Vec2, Vec3};

// ------------------------------------------------------------- tools

/// One place along a bent piece: where the middle of it is, how wide it is there and how deep.
#[derive(Clone, Copy)]
struct Stop {
    at: Vec3,
    wide: f32,
    deep: f32,
}
fn stop(at: P3, wide: f32, deep: f32) -> Stop {
    Stop { at: at.into(), wide, deep }
}

/// A bent piece: boxes end to end, each beginning with the very cut the last one ended in, so that nothing gapes on
/// the outside of the bend. Its width lies along `across`; `Top` is the side one sees first when `across` points right
/// and the piece runs away from one.
fn chain(b: &mut Bench, across: P3, v: &[Stop], mat: Mat, mut then: impl FnMut(usize, Cut)) {
    let (a, n) = (Vec3::from(across), v.len());
    if n < 2 {
        return;
    }
    let way = |i: usize| (v[i + 1].at - v[i].at).normalize_or(Vec3::NEG_Z);
    // (every other piece is a hair wider, so that the flanks of two neighbours never lie quite in one plane)
    let end = |i: usize, more: f32| -> [P3; 4] {
        let (d, e) = (way(i.max(1) - 1), way(i.min(n - 2)));
        let t = (d + e).normalize_or(d);
        let (c, w) = (v[i].at, a * (v[i].wide * 0.5 + more));
        let h = a.cross(t).normalize_or(Vec3::Y) * (v[i].deep * 0.5 / t.dot(d).max(0.5));
        [c - w - h, c + w - h, c + w + h, c - w + h].map(|p| p.into())
    };
    for i in 0..n - 1 {
        let more = (i % 2) as f32 * 0.045;
        let (p, q) = (end(i, more), end(i + 1, more));
        let cut = b.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], mat);
        then(i, cut);
    }
}

/// Two faces in one plane flicker, each thinking itself the nearer. So the later of the two is lifted off by a hair, and
/// whatever shares its corners goes along, so that nothing gapes. Every part does this last, whatever it was put next to:
/// `new` is how many faces there were before it began.
fn apart(b: &mut Bench, new: usize) {
    // an end with more than four corners is several faces with one painting, and they belong in one plane. They are only
    // told apart by which way they are said to look, by less than anybody can see
    let mut i = new;
    while i < b.faces.len() {
        let n = b.faces[i..].iter().take_while(|f| f.tile == b.faces[i].tile).count();
        if n > 1 {
            let (up, side) = (b.faces[i].n, (b.faces[i].p[3] - b.faces[i].p[0]).normalize_or(Vec3::Y));
            for k in 1..n {
                let lean = (k as f32 * 0.5).ceil() * if k % 2 == 0 { -0.045 } else { 0.045 };
                b.faces[i + k].n = (up + side * lean).normalize_or(up);
            }
        }
        i += n;
    }
    for j in new..b.faces.len() {
        // a sheet has nothing that could gape: it only moves aside, and away from what it is lying on
        let mut aside = None;
        for _ in 0..8 {
            let g = b.faces[j];
            let Some(hit) = b.faces[..j].iter().find(|f| (g.two || !f.two) && one_plane(f, &g)).copied() else { break };
            if g.two {
                let way = *aside.get_or_insert(hit.n);
                b.faces[j].p.iter_mut().for_each(|p| *p += way * 0.055);
                continue;
            }
            // (the faces of one solid follow one another)
            let end = (j + 10).min(b.faces.len());
            for f in b.faces[new.max(j.saturating_sub(9))..end].iter_mut().filter(|f| f.bone == g.bone && !f.two) {
                f.p.iter_mut().filter(|p| g.p.iter().any(|q| q.distance_squared(**p) < 1e-6)).for_each(|p| *p += g.n * 0.05);
            }
        }
        // and a sheet that was there first moves off whatever solid has been put against it, if there is room beside it
        let g = b.faces[j];
        for i in (0..j).filter(|_| !g.two) {
            if !b.faces[i].two || !one_plane(&b.faces[i], &g) {
                continue;
            }
            for far in [0.06, -0.06, 0.12] {
                let mut f = b.faces[i];
                f.p.iter_mut().for_each(|p| *p += g.n * far);
                if !b.faces[..=j].iter().enumerate().any(|(k, q)| k != i && one_plane(q, &f)) {
                    b.faces[i] = f;
                    break;
                }
            }
        }
    }
}
/// Do they lie in one plane, and one over the other? A sheet is seen from both sides, so it does not matter which way it looks.
fn one_plane(f: &Face, g: &Face) -> bool {
    let (c, same) = ((f.p[0] + f.p[2]) * 0.5, f.n.dot(g.n));
    let same = if f.two || g.two { same.abs() } else { same };
    if f.tile == g.tile || same < 0.9992 || (g.p[0] - c).dot(f.n).abs() > 0.034 {
        return false;
    }
    let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
    let rect = |p: &[Vec3; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |b, q| { let v = Vec2::new((*q - c).dot(u), (*q - c).dot(w)); (b.0.min(v), b.1.max(v)) });
    let (a, e) = (rect(&f.p), rect(&g.p));
    let over = a.1.min(e.1) - a.0.max(e.0);
    over.x > 0.25 && over.y > 0.25
}

/// Some rows of a face painted of something else: the sapwood of a bow, a strip of horn, an inlaid line.
fn rows(t: &mut Tile, d: &mut crate::dice::Dice, from: i32, n: i32, mat: Mat) {
    let q = Tile::of(mat, t.w, n, Facing::Side, d);
    for v in 0..n {
        for u in 0..t.w {
            if from + v < t.h {
                t.put(u, from + v, q.get(u, v));
            }
        }
    }
}

/// How far a limb has to give, and how far its half of the string has to turn about the tip, for the middle of the
/// string to come back by `way`. All of it seen from the side: out along the limb, and back toward the archer.
fn give(root: Vec2, tip: Vec2, nock: Vec2, way: f32) -> (f32, f32) {
    let (arm, half, there) = (tip - root, nock - tip, nock + Vec2::new(0.0, way));
    let bent = |a: f32| root + Vec2::from_angle(a).rotate(arm);
    // the further it bends, the nearer the tip comes: halve the difference until the string just reaches
    let (mut lo, mut hi) = (0.0f32, 1.1f32);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if (bent(mid) - there).length() > half.length() { lo = mid } else { hi = mid }
    }
    let turn = half.angle_to(there - bent(lo)) - lo;
    let turn = if turn < -std::f32::consts::PI { turn + std::f32::consts::TAU } else { turn };
    (lo.to_degrees(), turn.to_degrees())
}

// ------------------------------------------------------------- bows
//
// A bow has no barrel and no shoulder, so its seat is read another way: `crown` is where the upper limb leaves the
// handle (z, -, y) and `chin` where the lower one does (z, y); `tail` is the string at rest, how high the arrow lies
// on it and how far it is drawn; `port` is the upper tip (y, z, how many degrees it leans back), `well` and `face`
// the lower one, and `bore` how thick they are.

/// What any handle leaves behind it for the rest of the bow: how high its top is, and its foot.
fn bow_seat(b: &mut Bench, s: &mut Seat, top: f32, foot: f32) {
    // (a charm hangs below the hand, out of the way of the arrow)
    *s = Seat { nose: -1.4, face: 20.0, chin: [0.0, foot], tail: [8.0, 1.5, 14.0], hand: [0.0, -1.8], well: [-30.0, 8.0], crown: [0.0, 0.0, top], flank: [1.5, foot + 1.3, 0.0], wide: 2.8, port: [30.0, 8.0, 20.0], bore: 1.6 };
    b.at.eye = [0.0, 5.6, 9.0].into();
}

/// What it is strung with, by who strung it.
fn gut(k: &Spec) -> Mat {
    match k.maker {
        Maker::Sethar => BOWSTRING.stained(0xB08030, 0.35),
        Maker::Nobody => BOWSTRING.toned(0.72, 0.7),
        _ => BOWSTRING,
    }
}

/// One limb as it is drawn on the wall of the shop, from the handle outward: how far along (a share of the whole), how
/// far back, how far aside, how wide and how deep.
type Shape = [[f32; 5]];

/// Both limbs of a bow, and its string. Of each limb: its shape, at which of its stops the string lies against it, and how
/// long it is. `way` is how far the string is drawn. `then` paints each piece. What comes back is where they run.
#[allow(clippy::too_many_arguments)]
fn limbs(b: &mut Bench, s: &mut Seat, k: &Spec, up: (&Shape, usize, f32), down: (&Shape, usize, f32), way: f32, mat: Mat, mut then: impl FnMut(usize, Cut)) -> [Vec<Stop>; 2] {
    let (gut, l) = (gut(k), b.look);
    let roots = [Vec2::new(s.crown[2], s.crown[0]), Vec2::new(s.chin[1], s.chin[0])];
    let runs = [(up, roots[0], 1.0f32), (down, roots[1], -1.0)].map(|((shape, _, long), r, m)| shape.iter().map(|q| stop([q[2], r.x + q[0] * long * m, r.y + q[1]], q[3], q[4])).collect::<Vec<_>>());
    // where the string comes away from each limb: on the archer's side of it
    let hooks = [(up.1, 1.0f32), (down.1, -1.0)].map(|(h, m)| {
        let r = if m > 0.0 { &runs[0] } else { &runs[1] };
        let h = h.clamp(1, r.len() - 1);
        let d = (r[(h + 1).min(r.len() - 1)].at - r[h - 1].at).normalize_or(Vec3::Y) * m;
        r[h].at + Vec3::new(0.0, -d.z, d.y) * (r[h].deep * 0.5 + 0.2)
    });
    let y = s.tail[1];
    let nock = hooks[1].lerp(hooks[0], (y - hooks[1].y) / (hooks[0].y - hooks[1].y).max(1.0));
    for (i, (limb, half, m)) in [(Bone::LimbU, Bone::StringU, 1.0f32), (Bone::LimbD, Bone::StringD, -1.0)].into_iter().enumerate() {
        let (run, root, hook) = (&runs[i], roots[i], hooks[i]);
        b.on(limb, |b| {
            chain(b, [-m, 0.0, 0.0], run, mat, &mut then);
            // on a bow whose tips turn away the string lies over a bridge, and is made fast further out
            let end = run[run.len() - 1];
            if (end.at.y - hook.y) * m > 2.5 {
                let d = (end.at - run[run.len() - 2].at).normalize_or(Vec3::Y) * m;
                let to = end.at + Vec3::new(0.0, -d.z, d.y) * (end.deep * 0.5) - d * m * 0.8;
                b.rod(hook.into(), to.into(), 0.5, false, gut);
            }
        });
        b.on(half, |b| {
            b.rod(hook.into(), nock.into(), 0.45, false, gut);
            // the middle of it is whipped with thread, where the arrow and the fingers go
            let d = (hook - nock).normalize_or(Vec3::Y);
            b.rod((nock + d * 2.4).into(), (nock - d * 0.2).into(), 0.75, false, l.dark);
        });
        let flat = |p: Vec3| Vec2::new((p.y - root.x) * m, p.z);
        let (bend, turn) = give(Vec2::new(0.0, root.y), flat(hook), flat(nock), way);
        b.swings(limb, [0.0, root.x, root.y], [m, 0.0, 0.0], bend);
        b.swings(half, hook.into(), [m, 0.0, 0.0], turn);
        b.hang(half, limb);
    }
    b.at.bolt = Some(nock);
    s.tail = [nock.z, y, way];
    let end = |r: &[Stop], m: f32| { let (e, d) = (r[r.len() - 1].at, r[r.len() - 1].at - r[r.len() - 2].at); [e.y, e.z, d.z.atan2(d.y * m).to_degrees()] };
    s.port = end(&runs[0], 1.0);
    let e = end(&runs[1], -1.0);
    (s.well, s.face) = ([e[0], e[1]], e[2]);
    s.bore = runs[0][runs[0].len() - 1].deep;
    runs
}

/// Something fastened to both limbs at the same place, `t` counted in stops from the handle. It is made as if the limb
/// stood upright there with its middle at nought: outward is up, the target is toward -z.
fn along(b: &mut Bench, runs: &[Vec<Stop>; 2], t: f32, mut f: impl FnMut(&mut Bench, f32, f32)) {
    for (i, r) in runs.iter().enumerate() {
        let n = (t.max(0.0) as usize).min(r.len() - 2);
        let (p, q, x) = (r[n], r[n + 1], t - n as f32);
        let (c, d) = (p.at.lerp(q.at, x), q.at - p.at);
        limb_end(b, i, c, d.z.atan2(d.y.abs()).to_degrees(), |b| f(b, p.wide + (q.wide - p.wide) * x, p.deep + (q.deep - p.deep) * x));
    }
}
/// The same out at the very tips.
fn on_tips(b: &mut Bench, s: &Seat, mut f: impl FnMut(&mut Bench, bool)) {
    for (i, [y, z, lean]) in [s.port, [s.well[0], s.well[1], s.face]].into_iter().enumerate() {
        limb_end(b, i, Vec3::new(0.0, y, z), lean, |b| f(b, i == 0));
    }
}
fn limb_end(b: &mut Bench, i: usize, at: Vec3, lean: f32, f: impl FnOnce(&mut Bench)) {
    let (bone, over) = if i == 0 { (Bone::LimbU, 0.0) } else { (Bone::LimbD, 180.0) };
    b.on(bone, |b| b.moved(at.into(), |b| b.turned([0.0; 3], [0.0, 0.0, over], |b| b.turned([0.0; 3], [lean, 0.0, 0.0], f))));
}
/// How long a limb is, when the whole bow is to be so tall and the handle takes up its share.
fn reach(s: &Seat, tall: f32) -> f32 {
    ((tall - (s.crown[2] - s.chin[1])) * 0.5).max(14.0)
}

// ---- handles

/// The slip that is glued on the back of a stave: the same wood, only paler; or, if it is a pale one, its dark heart.
fn slip(m: Mat) -> Mat {
    if m.light() > 0.60 { m.toned(0.66, 1.1) } else { m.toned(1.45, 0.95) }
}

/// The middle of the stave itself, shaved flat, with a notch beside which the arrow lies.
pub fn bound_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.2, 0.0], [2.8, 8.2, 2.6], l.wood);
    b.cube([-1.05, 2.0, 0.0], [0.9, 2.5, 2.4], l.wood);
    b.cube([0.0, 4.9, 0.0], [2.8, 3.5, 2.6], l.wood);
    // a slip of bone for it to lie on
    b.cube([0.2, 0.93, 0.0], [2.2, 0.34, 2.9], BONE);
    b.cube([0.0, 6.5, 0.0], [3.3, 1.2, 3.1], l.dark);
    b.cube([0.0, -7.1, 0.0], [3.3, 1.2, 3.1], l.dark);
    bow_seat(b, s, 6.5, -7.1);
    apart(b, new);
}

/// Three woods glued side by side, swelling out above the fist and below it, and iron where it would split.
pub fn swelled_riser(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let pale = slip(l.wood);
    let pale = |_: usize, c: Cut| { c.draw(F::Sides, |t, d| { let v = t.h / 2 - 1; rows(t, d, v, 1, pale) }); };
    chain(b, [-1.0, 0.0, 0.0], &[stop([0.0, 3.3, -0.7], 3.0, 4.2), stop([0.0, 6.8, -0.8], 3.0, 4.0), stop([0.0, 9.6, -0.1], 2.8, 2.8)], l.wood, pale);
    chain(b, [-1.0, 0.0, 0.0], &[stop([0.0, -9.8, -0.1], 2.8, 2.8), stop([0.0, -7.2, -0.8], 3.0, 4.0), stop([0.0, -4.4, -0.4], 3.0, 3.6), stop([0.0, 0.7, -0.2], 2.6, 2.8)], l.wood, pale);
    b.cube([-1.05, 2.0, -0.7], [0.9, 2.9, 3.6], l.wood);
    b.cube([0.2, 0.84, -0.4], [2.4, 0.42, 3.6], BONE);
    for y in [9.6, -9.8] {
        b.cube([0.0, y, -0.1], [3.4, 1.3, 3.4], l.dark);
    }
    // two or three brass studs, as many as there were
    let n = 1 + (k.whim[2] * 1.99) as i32;
    for i in 0..n {
        b.gem(1.5, 6.6 - i as f32 * 2.0, -0.8, 1.5, 0.35, l.accent);
    }
    b.gem(1.5, -6.9, -0.8, 1.5, 0.35, l.accent);
    bow_seat(b, s, 9.6, -9.8);
    apart(b, new);
}

/// It broke. It has been put together again, with a splint of iron and a good deal of cord.
pub fn mended_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.35, -3.0, 0.2], [2.5, 7.8, 2.4], l.wood);
    b.cube([-1.3, 3.0, -0.2], [1.5, 6.4, 2.3], l.wood.toned(0.8, 1.0));
    b.cube([0.0, 5.6, 0.0], [2.9, 3.0, 2.7], l.wood);
    let cord = if k.maker == Maker::Nobody { l.wrap } else { ODD_TWINE }.weave(Weave::Plain);
    b.cube([-0.1, 4.6, 0.0], [3.4, 1.6, 3.2], cord);
    b.cube([0.1, -5.6, 0.1], [3.3, 2.0, 3.1], cord);
    b.cube([0.0, 7.2, 0.0], [3.2, 1.0, 3.0], l.dark);
    b.cube([0.0, -7.0, 0.0], [3.1, 1.0, 3.0], l.dark);
    // the splint, and the nails that hold it
    b.cube([0.2, 0.0, -1.55], [1.3, 9.0, 0.5], l.metal).print(F::Front, 0, 0, &["5", ".", ".", ".", ".", ".", ".", ".", "4"]);
    // the end of the cord was never cut off
    let long = 2 + (k.whim[3] * 3.0) as usize;
    b.plate(1.75, -5.0, 1.0, &["2.", "3.", "33", ".3", ".3"][..long.min(5)], cord);
    bow_seat(b, s, 7.2, -7.0);
    apart(b, new);
}

/// Slim and lacquered, and wound with cord above the fist and below it.
pub fn cane_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -4.4, 0.0], [2.5, 10.6, 2.3], l.wood);
    b.cube([-0.95, 2.1, 0.0], [0.7, 2.6, 2.2], l.wood);
    b.cube([0.0, 6.0, 0.0], [2.5, 5.6, 2.3], l.wood);
    b.cube([0.1, 0.96, 0.0], [2.0, 0.34, 2.5], l.trim);
    let n = 2 + (k.whim[0] * 1.99) as i32;
    for i in 0..n {
        let y = i as f32 * 1.9;
        b.cube([0.0, 4.4 + y, 0.0], [2.9, 1.0, 2.7], l.wrap.weave(Weave::Plain));
        b.cube([0.0, -5.7 - y, 0.0], [2.9, 1.0, 2.7], l.wrap.weave(Weave::Plain));
    }
    b.cube([0.0, 9.0, 0.0], [3.0, 0.9, 2.8], l.trim);
    b.cube([0.0, -9.9, 0.0], [3.0, 0.9, 2.8], l.trim);
    bow_seat(b, s, 9.0, -9.9);
    apart(b, new);
}

/// The house's crest in gold on both cheeks, and silk cord crossed over it so that it is not too plain to see.
pub fn crested_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let silk = l.wrap.weave(Weave::Plain);
    b.cube([0.0, -3.9, 0.0], [2.6, 9.6, 2.4], l.wood);
    b.cube([-1.0, 2.1, 0.0], [0.8, 2.7, 2.3], l.wood);
    b.cube([0.0, 6.3, -0.2], [3.0, 5.8, 3.4], l.wood);
    b.cube([0.1, 0.97, 0.0], [2.0, 0.34, 2.6], l.trim);
    b.gem(1.5, 6.4, -0.3, 2.9, 0.4, l.trim).print(F::Sides, 0, 0, &["fee", "ewd", "dcc"]);
    for y in [3.7, 9.0] {
        b.cube([0.0, y, -0.2], [3.4, 1.1, 3.8], silk);
    }
    b.cube([0.0, -6.0, 0.0], [3.0, 1.8, 2.8], silk);
    b.cube([0.0, 10.0, 0.0], [3.0, 1.0, 2.9], l.trim);
    b.cube([0.0, -8.9, 0.0], [3.0, 1.0, 2.9], l.trim);
    bow_seat(b, s, 10.0, -8.9);
    s.flank = [1.3, -7.6, 0.0];
    apart(b, new);
}

/// With an iron cheek in front of the knuckles, for those who go nearer than an archer should.
pub fn guarded_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.8, 0.0], [2.6, 9.4, 2.5], l.wood);
    b.cube([-1.0, 2.1, 0.0], [0.8, 2.7, 2.4], l.wood);
    b.cube([0.0, 5.2, 0.0], [2.8, 3.8, 2.7], l.wood);
    b.cube([0.1, 0.97, 0.0], [2.0, 0.34, 2.7], l.trim);
    // the cheek: two arms and a plate, bent toward the target
    let out = -4.6 - k.whim[0];
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -6.2, -1.0], 2.0, 1.0), stop([0.0, -5.2, out + 0.8], 2.6, 0.9), stop([0.0, -3.4, out], 3.6, 0.8), stop([0.0, -0.8, out], 3.6, 0.8), stop([0.0, 0.4, out + 1.0], 2.8, 0.8)], l.metal, |i, c| { if i == 2 { c.print(F::Under, 1, 1, &["e"]); } });
    b.cube([0.0, 7.2, 0.0], [3.2, 1.0, 3.1], l.trim);
    b.cube([0.0, -8.6, 0.0], [3.2, 1.0, 3.1], l.trim);
    bow_seat(b, s, 7.2, -8.6);
    apart(b, new);
}

/// Gold, with the disc of the sun in it, and its light coming off in front.
pub fn sun_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.8, 0.0], [2.8, 9.4, 2.7], l.metal);
    b.cube([-1.05, 2.0, 0.0], [0.9, 2.6, 2.5], l.metal);
    b.cube([0.1, 0.94, 0.0], [2.2, 0.36, 2.9], l.trim);
    b.cube([0.0, -6.5, 0.0], [3.2, 0.9, 3.1], l.trim);
    // the disc stands with its face to either side
    let (y, z, r) = (6.2, -0.6, 3.1);
    let q = r * 0.4142;
    let ring = [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + z, p[1] + y]);
    b.slab(&ring, -1.6, 1.6, l.metal).inlay(F::Sides, 1, l.trim);
    b.gem(1.6, y, z, 2.2, 0.5, l.accent);
    let n = 3 + (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        // a fan of them, from straight up to straight down in front
        let a = (90.0 - 150.0 * (i as f32 + 0.5) / n as f32).to_radians();
        let d = Vec3::new(0.0, a.sin(), -a.cos());
        b.plate_at((Vec3::new(0.0, y, z) + d * (r - 0.4) + Vec3::new(0.0, d.z, -d.y) * -0.5).into(), d.into(), Vec3::new(0.0, d.z, -d.y).into(), &["J432"], l.metal);
    }
    b.cube([0.0, 9.6, 0.0], [3.1, 1.1, 3.0], l.trim);
    b.cube([0.0, -8.9, 0.0], [3.1, 1.1, 3.0], l.trim);
    bow_seat(b, s, 9.6, -8.9);
    s.crown[1] = 1.0;
    s.flank = [1.4, -7.6, 0.0];
    apart(b, new);
}

/// A beetle in the middle and its wings laid along the limbs, feather by feather.
pub fn winged_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.4, 0.0], [2.8, 8.6, 2.7], l.metal);
    b.cube([-1.05, 2.0, 0.0], [0.9, 2.6, 2.5], l.metal);
    b.cube([0.0, 5.4, 0.0], [2.9, 4.4, 2.8], l.metal);
    b.cube([0.1, 0.94, 0.0], [2.2, 0.36, 2.9], l.trim);
    b.gem(1.45, 5.2, 0.0, 2.4, 0.5, l.accent);
    // each wing is a sheet with its feathers cut in steps
    let wing = ["333.......", "ccccc.....", "4333333...", "dcccccccc.", "4433333333"];
    for m in [1.0, -1.0] {
        let y = if m > 0.0 { 4.0 } else { -4.8 };
        for x in [1.55, -1.55] {
            b.plate_at([x, y, -4.0], [0.0, m, 0.0], [0.0, 0.0, 1.0], &wing, l.metal);
        }
    }
    b.cube([0.0, 7.8, 0.0], [3.3, 1.0, 3.1], l.trim);
    b.cube([0.0, -7.8, 0.0], [3.3, 1.0, 3.1], l.trim);
    bow_seat(b, s, 7.8, -7.8);
    s.flank = [1.4, -6.4, 0.0];
    apart(b, new);
}

/// A bundle of river reeds, tied tight: what the sun gives to those it has not noticed.
pub fn reed_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let reed = b.look.wood.weave(Weave::Flute);
    let l = b.look;
    for (x, z, up) in [(-0.75, -0.7, 7.4), (0.75, 0.7, 0.6), (-0.75, 0.7, 6.6), (0.75, -0.7, 0.6)] {
        b.cube([x, (up - 7.4) * 0.5, z], [1.45, up + 7.4 - x * 0.1, 1.45], reed);
    }
    b.cube([0.75, 5.6, 0.0], [1.4, 3.6, 2.7], reed);
    let tie = 3 + (k.whim[0] * 2.0) as i32;
    for i in 0..tie {
        b.cube([0.0, -5.0 - i as f32 * 0.95, 0.0], [3.3, 0.6, 3.2], if i % 2 == 0 { l.wrap } else { l.trim });
    }
    b.cube([0.0, 5.2, 0.0], [3.3, 1.8, 3.2], l.wrap);
    b.cube([0.0, 7.2, 0.0], [3.1, 0.9, 3.0], l.trim);
    b.cube([0.0, -7.6, 0.0], [3.1, 0.9, 3.0], l.trim);
    bow_seat(b, s, 7.2, -7.6);
    apart(b, new);
}

/// A branch with a rag round it. The knot is where a twig was.
pub fn stick_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    chain(b, [-1.0, 0.0, 0.0], &[stop([0.1, -7.2, 0.1], 2.7, 2.6), stop([-0.3, -3.0, -0.2], 2.6, 2.7), stop([-0.2, 0.9, 0.1], 2.6, 2.5)], l.wood, |_, _| {});
    b.cube([-1.2, 2.2, 0.1], [1.2, 3.4, 2.4], l.wood.toned(0.84, 1.0));
    chain(b, [-1.0, 0.0, 0.0], &[stop([-0.4, 3.2, 0.1], 2.7, 2.5), stop([0.0, 7.0, 0.0], 2.7, 2.6)], l.wood, |_, _| {});
    // where the arrow has worn it, and the stump of the twig
    b.cube_r([1.3, 4.9, -1.2], [1.0, 1.2, 1.6], [20.0, -30.0, 0.0], ODD_PEELED);
    let n = (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        b.cube([0.0, -5.4 - i as f32 * 1.0, 0.0], [3.1, 0.7, 3.0], [l.wrap, l.accent][i as usize % 2].weave(Weave::Plain));
    }
    b.cube([0.0, 6.6, 0.0], [3.0, 1.0, 2.9], l.wrap.weave(Weave::Plain));
    bow_seat(b, s, 7.0, -7.2);
    apart(b, new);
}

/// Water pipe, a tee, and the tap that came with it. The tap still turns. Nothing comes out.
pub fn tap_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.3, 0.0], [2.5, 8.2, 2.5], l.metal);
    b.cube([-1.15, 2.1, 0.0], [1.1, 3.0, 2.6], l.dark);
    b.cube([0.0, 5.0, 0.0], [2.5, 4.0, 2.5], l.metal);
    b.cube([0.1, 0.92, 0.0], [2.4, 0.36, 2.8], l.dark);
    for y in [4.2, 7.0, -4.9, -7.2] {
        b.cube([0.0, y, 0.0], [3.3, 1.3, 3.3], l.dark);
    }
    // the wheel of the tap, in whatever they paint the wheels of taps
    let paint = l.accent.weave(Weave::Plain);
    b.rod([1.0, 5.6, 0.0], [3.4, 5.6, 0.0], 1.0, false, l.trim);
    b.plate_at([3.3, 7.6, 2.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], &["3443", "4__4", "3__3", "2332"], paint);
    b.cube([3.4, 5.6, 0.0], [0.6, 1.4, 1.4], l.trim);
    bow_seat(b, s, 7.0, -7.2);
    apart(b, new);
}

/// A block of bed-frame, and two bolts through it with everything they could find in the way of washers.
pub fn bolted_block(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -3.4, 0.3], [3.0, 8.4, 3.0], l.wood);
    b.cube([-1.1, 2.1, 0.3], [1.0, 2.8, 2.8], l.wood.toned(0.84, 1.0));
    b.cube([0.0, 5.6, 0.3], [3.0, 4.6, 3.0], l.wood);
    b.cube([0.1, 0.9, 0.2], [2.4, 0.4, 3.2], l.metal);
    for y in [6.0, -5.6] {
        b.cube([0.0, y, -1.5], [3.8, 1.6, 0.8], l.metal);
        b.both(|b| {
            b.rod([1.3, y, -2.4], [1.3, y, 2.6], 0.7, false, l.dark);
            b.cube([1.3, y, -2.3], [1.2, 1.2, 0.8], l.dark);
        });
        // (what the archer has before his nose: a strap, and the head of each bolt)
        b.cube([0.0, y, 2.0], [3.8, 1.4, 0.6], l.metal);
        b.both(|b| { b.cube([1.3, y, 2.5], [0.8, 0.8, 0.5], l.dark); });
    }
    if k.whim[0] > 0.5 {
        b.cube([0.0, -7.2, 0.3], [3.4, 0.8, 3.4], l.accent.weave(Weave::Plain));
    }
    bow_seat(b, s, 7.9, -7.6);
    apart(b, new);
}

// ---- limbs

/// Bent in one long curve, pale on the outside and dark on the inside, as the tree had it.
pub fn ash_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long));
    let shape = [[0.0, 0.0, 0.0, 2.7, 2.5], [0.24, 0.7, 0.0, 2.8, 2.3], [0.46, 2.1, 0.0, 2.6, 2.1], [0.66, 3.9, 0.0, 2.3, 1.9], [0.84, 6.0, 0.0, 2.0, 1.7], [1.0, 8.2, 0.0, 1.6, 1.5]];
    limbs(b, s, k, (&shape, 5, long), (&shape, 5, long), 14.0, l.wood, |_, c| { c.draw(F::Sides, |t, d| rows(t, d, 0, 1, slip(l.wood))).inlay(F::Top, 0, slip(l.wood)); });
    apart(b, new);
}

/// Horn inside, sinew outside, a little wood to keep them apart, and thread wound round wherever they might think of parting.
pub fn whipped_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.94));
    let shape = [[0.0, 0.0, 0.0, 2.9, 2.9], [0.18, 0.8, 0.0, 3.0, 2.7], [0.38, 2.7, 0.0, 2.8, 2.4], [0.58, 5.2, 0.0, 2.5, 2.2], [0.77, 7.5, 0.0, 2.2, 2.0], [0.91, 8.4, 0.0, 2.0, 1.9], [1.0, 8.1, 0.0, 1.7, 1.8]];
    let runs = limbs(b, s, k, (&shape, 5, long), (&shape, 5, long), 13.5, l.wood, |_, c| { c.draw(F::Sides, |t, d| { let h = t.h; rows(t, d, h - 1, 1, l.dark) }).inlay(F::Top, 0, slip(l.wood)).inlay(F::Under, 0, l.dark); });
    let n = 3 + (k.whim[0] * 2.0) as i32;
    for i in 0..n {
        let t = 0.7 + 4.2 * i as f32 / (n - 1) as f32;
        along(b, &runs, t, |b, w, h| { b.cube([0.0; 3], [w + 0.4, 1.5, h + 0.4], l.wrap.weave(Weave::Wrap)); });
    }
    apart(b, new);
}

/// Broad as a paddle where it bends and thin as a finger where it does not, with somebody's marks burnt into it.
pub fn paddle_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.98));
    let shape = [[0.0, 0.0, 0.0, 2.6, 2.4], [0.13, 0.3, 0.0, 3.8, 2.0], [0.34, 1.5, 0.0, 5.0, 1.5], [0.55, 3.5, 0.0, 4.4, 1.5], [0.68, 4.9, 0.0, 2.6, 1.7], [0.85, 6.8, 0.0, 1.7, 1.7], [1.0, 8.4, 0.0, 1.5, 1.6]];
    let mark = [["..h..", ".h.h.", "h.w.h", ".h.h.", "..h.."], ["h....", ".h.h.", "..h..", ".h.h.", "h...."], [".hh..", "h.hh.", "..hhh", "h.hh.", ".hh.."]][(k.whim[2] * 2.99) as usize];
    limbs(b, s, k, (&shape, 6, long), (&shape, 6, long), 14.0, l.wood, |i, c| if i == 2 { c.print(F::Top, 0, 0, &mark); });
    apart(b, new);
}

/// Cut out of a hedge, bark and all. It bends where it likes.
pub fn hedge_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.92));
    let (p, q) = (k.whim[0] - 0.5, k.whim[1] - 0.5);
    let up = [[0.0, 0.0, 0.0, 2.6, 2.5], [0.2, 0.3 + p, 0.5, 2.6, 2.4], [0.38, 1.9, -0.4 + q, 2.3, 2.3], [0.6, 3.0 + q, 0.5, 2.1, 2.0], [0.78, 5.6, 0.2 - p, 1.9, 1.8], [1.0, 7.8, 0.0, 1.5, 1.4]];
    let down = [[0.0, 0.0, 0.0, 2.6, 2.5], [0.26, 1.4 - q, -0.5, 2.5, 2.3], [0.48, 2.2 + p, 0.4, 2.2, 2.1], [0.7, 4.7, -0.3, 2.0, 1.9], [1.0, 7.6, 0.0, 1.5, 1.5]];
    // every second length is a shade darker, where a twig was and the bark has closed over it
    let runs = limbs(b, s, k, (&up, 5, long), (&down, 4, long * 0.94), 13.0, l.wood, |i, c| if i % 2 == 1 { c.draw(F::Round, |t, _| (0..t.h).for_each(|v| t.lift(0, v, -2))); });
    // twigs that nobody took off
    for (t, m) in [(0.7 + k.whim[2], 1.0f32), (2.6 + k.whim[3] * 0.8, -1.0)] {
        along(b, &runs, t, |b, w, _| {
            b.rod([w * 0.4 * m, 0.0, -0.4], [(w * 0.5 + 1.4) * m, 1.3, -1.4], 0.7, false, l.wood.toned(0.8, 1.0));
        });
    }
    if k.whim[2] > 0.6 {
        // it is not quite dead
        along(b, &runs, 1.6, |b, _, h| { b.plate(0.2, 1.6, -h * 0.5 - 0.1, &[".33", "344", "33."], ODD_LEAF); });
    }
    apart(b, new);
}

/// How a tall bow of Shirakawa bends: the grip a third of the way up, and the ends turned away from the archer.
const TALL: [[f32; 5]; 8] = [[0.0, 0.0, 0.0, 2.4, 2.2], [0.14, 0.9, 0.0, 2.5, 2.2], [0.31, 2.9, 0.0, 2.4, 2.1], [0.49, 5.4, 0.0, 2.3, 2.0], [0.66, 7.2, 0.0, 2.1, 1.9], [0.81, 7.6, 0.0, 1.9, 1.8], [0.92, 6.3, 0.0, 1.7, 1.7], [1.0, 4.6, 0.0, 1.5, 1.5]];
const TALL_FOOT: [[f32; 5]; 6] = [[0.0, 0.0, 0.0, 2.4, 2.2], [0.24, 1.2, 0.0, 2.5, 2.1], [0.49, 3.9, 0.0, 2.3, 2.0], [0.72, 6.6, 0.0, 2.1, 1.9], [0.88, 7.0, 0.0, 1.9, 1.8], [1.0, 5.6, 0.0, 1.6, 1.6]];
fn tall(s: &Seat, k: &Spec) -> (f32, f32) {
    let all = (k.long * 1.34).clamp(74.0, 86.0) - (s.crown[2] - s.chin[1]);
    (all * 0.655, all * 0.345)
}

/// Taller than whoever draws it, and lacquered, with a ring of gold here and there.
pub fn tall_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, (up, down)) = (b.look, tall(s, k));
    let runs = limbs(b, s, k, (&TALL, 5, up), (&TALL_FOOT, 4, down), 16.0, l.wood, |_, c| { c.draw(F::Sides, |t, _| { let c = t.mat.at(1); for u in 0..t.w { t.put(u, t.h - 1, c) } }); });
    let n = 3 + (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        let t = 0.8 + 3.0 * i as f32 / (n - 1) as f32;
        along(b, &runs, t, |b, w, h| { b.cube([0.0; 3], [w + 0.35, 0.9, h + 0.35], l.trim); });
    }
    apart(b, new);
}

/// Lacquered, and wound from end to end with bands of white cane, two and two: so many for a captain, so many more for a general.
pub fn wound_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (up, down) = tall(s, k);
    let l = b.look;
    let (cane, step) = (l.accent.weave(Weave::Plain), 5 + (k.whim[0] * 1.99) as i32);
    let runs = limbs(b, s, k, (&TALL, 5, up), (&TALL_FOOT, 4, down), 16.0, l.wood, |_, mut c| {
        for u in 0..4 {
            c = c.band(1 + u * step, 1, cane).band(3 + u * step, 1, cane);
        }
    });
    for t in [0.3, 3.4] {
        along(b, &runs, t, |b, w, h| { b.cube([0.0; 3], [w + 0.5, 1.8, h + 0.5], l.wrap); });
    }
    apart(b, new);
}

/// Bamboo as it grew, knuckle after knuckle.
pub fn bamboo_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (up, down) = tall(s, k);
    let l = b.look;
    let cane = l.wood.weave(Weave::Plain);
    let runs = limbs(b, s, k, (&TALL, 5, up * 0.95), (&TALL_FOOT, 4, down * 0.95), 15.0, cane, |_, _| {});
    for t in 1..6 {
        along(b, &runs, t as f32 + 0.02, |b, w, h| {
            b.cube([0.0, 0.4, 0.0], [w + 0.6, 0.8, h + 0.6], cane.toned(1.25, 0.95));
            b.cube([0.0, -0.4, 0.0], [w + 0.4, 0.8, h + 0.4], cane.toned(0.65, 1.0));
        });
    }
    if k.grade > 0 {
        for t in [0.5, 2.5] {
            along(b, &runs, t, |b, w, h| { b.cube([0.0; 3], [w + 0.3, 1.6, h + 0.3], l.wrap); });
        }
    }
    apart(b, new);
}

/// Short enough for a palanquin, bent back on itself, and bolted to the handle with plates like the hinges of a chest.
pub fn travelling_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.86));
    let shape = [[0.0, 0.1, 0.0, 2.6, 2.4], [0.17, 1.4, 0.0, 3.0, 2.1], [0.38, 4.6, 0.0, 3.0, 1.9], [0.58, 7.4, 0.0, 2.7, 1.8], [0.75, 8.0, 0.0, 2.2, 1.8], [0.89, 6.4, 0.0, 1.8, 1.8], [1.0, 4.2, 0.0, 1.5, 1.6]];
    let runs = limbs(b, s, k, (&shape, 4, long), (&shape, 4, long), 13.0, l.wood, |i, c| if i == 3 { c.band(1, 1, l.trim).band(3, 1, l.trim); });
    along(b, &runs, 0.45, |b, w, h| {
        b.cube([0.0, 0.0, 0.0], [w + 0.6, 3.6, h + 0.5], l.trim).print(F::Sides, 0, 0, &[".g.", "...", ".g."]).print(F::Front, 1, 1, &["g", ".", "g"]);
    });
    along(b, &runs, 2.0, |b, w, h| { b.cube([0.0; 3], [w + 0.4, 1.2, h + 0.4], l.accent); });
    apart(b, new);
}

/// Horn, sinew and gold leaf, sprung back like a snake that has been trodden on.
pub fn serpent_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.86));
    let shape = [[0.0, 0.2, 0.0, 2.8, 2.6], [0.14, 2.0, 0.0, 3.2, 2.3], [0.33, 5.4, 0.0, 3.4, 1.9], [0.53, 7.8, 0.0, 3.2, 1.8], [0.70, 8.1, 0.0, 2.6, 1.9], [0.84, 5.9, 0.0, 2.0, 2.2], [1.0, 2.4, 0.0, 1.6, 2.0]];
    let along_it = (k.whim[1] * 2.99) as i32;
    let runs = limbs(b, s, k, (&shape, 4, long), (&shape, 4, long), 13.0, l.metal, |i, c| {
        // horn on the side of the string, and on the other what everybody sees who is in front of it
        c.inlay(F::Under, 0, l.wood).draw(F::Sides, |t, d| { let h = t.h; rows(t, d, h - 1, 1, l.wood) }).draw(F::Top, |t, _| for u in 0..t.w { for v in 0..t.h {
            let on = match along_it { 0 => v == t.h / 2, 1 => u % 4 == 1 && (i == 1 || i == 2), _ => (v == 0 || v == t.h - 1) && t.h > 2 };
            if let Some(k) = t.step(u, v).filter(|_| on) { t.put(u, v, l.trim.at(k)) }
        } });
    });
    for t in [1.0, 3.0] {
        along(b, &runs, t, |b, w, h| { b.cube([0.0; 3], [w + 0.4, 1.2, h + 0.4], l.trim); });
    }
    // the bridge that the string lies over, and a jewel where the horn turns
    along(b, &runs, 4.0, |b, w, h| {
        b.cube([0.0, 0.0, 0.1], [w + 0.4, 2.0, h + 0.2], l.trim);
        b.gem(w * 0.5 + 0.2, 0.0, 0.0, 1.3, 0.3, l.accent);
    });
    apart(b, new);
}

/// The two horns of one goat, set with their thick ends to the handle.
pub fn ibex_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.88));
    let horn = if k.whim[1] < 0.6 { horn(b) } else { l.wood };
    let shape = [[0.0, 0.0, 0.0, 3.0, 3.0], [0.12, -1.3, 0.0, 3.4, 3.4], [0.28, -1.5, 0.0, 3.2, 3.2], [0.45, 0.2, 0.0, 2.9, 2.8], [0.62, 3.2, 0.0, 2.4, 2.4], [0.79, 6.4, 0.0, 1.9, 2.0], [0.92, 8.2, 0.0, 1.5, 1.6], [1.0, 8.4, 0.0, 1.2, 1.3]];
    let runs = limbs(b, s, k, (&shape, 6, long), (&shape, 6, long), 13.0, horn, |_, _| {});
    // the rings by which one tells how old it was
    let n = 7 + (k.whim[0] * 3.0) as i32;
    for i in 0..n {
        along(b, &runs, 0.5 + i as f32 * 0.52, |b, w, h| { b.cube([0.0, 0.0, -0.15], [w + 0.5, 0.8, h + 0.4], horn.toned(1.3, 1.0)); });
    }
    along(b, &runs, 0.12, |b, w, h| { b.cube([0.0; 3], [w + 0.7, 1.5, h + 0.6], l.trim); });
    apart(b, new);
}

/// Straight as two rulers: strung, it makes three sides of a gable with the string for a floor.
pub fn gable_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.96));
    let shape = [[0.0, 0.0, 0.0, 2.8, 2.6], [0.08, 0.5, 0.0, 2.8, 2.5], [0.36, 3.6, 0.0, 2.7, 2.2], [0.64, 6.8, 0.0, 2.5, 2.0], [0.91, 9.6, 0.0, 2.1, 1.8], [1.0, 9.9, 0.0, 1.8, 1.6]];
    let runs = limbs(b, s, k, (&shape, 4, long), (&shape, 4, long), 13.0, l.wood, |i, c| {
        // a broad band in a gold rim, as on a wall
        if i > 0 && i < 4 { c.band(2, 1, l.metal).band(3, 2, l.trim).band(5, 1, l.metal); }
    });
    along(b, &runs, 3.98, |b, w, h| { b.cube([0.0; 3], [w + 0.4, 1.4, h + 0.4], l.metal); });
    apart(b, new);
}

/// Gilded, with a row of little flames along the back, all of them blowing the same way.
pub fn flaming_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.9));
    let shape = [[0.0, 0.1, 0.0, 2.8, 2.6], [0.17, 1.2, 0.0, 3.0, 2.4], [0.37, 3.8, 0.0, 2.9, 2.2], [0.57, 6.6, 0.0, 2.6, 2.0], [0.74, 8.0, 0.0, 2.2, 2.0], [0.88, 7.0, 0.0, 1.9, 1.9], [1.0, 5.0, 0.0, 1.6, 1.7]];
    let runs = limbs(b, s, k, (&shape, 4, long), (&shape, 4, long), 13.0, l.metal, |_, c| { c.draw(F::Sides, |t, d| rows(t, d, 0, 1, l.trim)); });
    let n = 5 + (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        let big = i % 2 == 0;
        along(b, &runs, 0.5 + 4.6 * i as f32 / n as f32, |b, _, h| {
            let f: &[&str] = if big { &["3...", "43..", "J43.", "J443"] } else { &["3..", "J3.", "J43"] };
            b.plate_at([0.0, 2.2, -h * 0.5 + 0.2], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], f, l.metal);
        });
    }
    along(b, &runs, 4.0, |b, w, h| { b.cube([0.0, 0.0, 0.1], [w + 0.4, 1.8, h + 0.2], l.accent); });
    apart(b, new);
}

/// Four leaves out from under a lorry, the longest behind.
pub fn spring_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.86));
    let shape = [[0.0, 0.2, 0.0, 3.4, 1.1], [0.24, 0.9, 0.0, 3.4, 1.0], [0.48, 2.9, 0.0, 3.4, 1.0], [0.72, 5.8, 0.0, 3.4, 1.0], [0.93, 8.8, 0.0, 3.3, 1.0], [1.0, 9.2, 0.0, 3.2, 1.6]];
    let runs = limbs(b, s, k, (&shape, 4, long), (&shape, 4, long), 12.0, l.metal, |_, _| {});
    // each of the others is shorter, and lies in front, and has less light on it
    for (j, n) in [(1, 3usize), (2, 2)] {
        for (i, r) in runs.iter().enumerate() {
            let m = if i == 0 { 1.0 } else { -1.0 };
            let v: Vec<Stop> = r[..=n].iter().map(|q| Stop { at: q.at + Vec3::new(0.0, 0.0, -1.02 * j as f32), wide: q.wide - 0.12 * j as f32, deep: 1.0 }).collect();
            b.on(if i == 0 { Bone::LimbU } else { Bone::LimbD }, |b| chain(b, [-m, 0.0, 0.0], &v, l.metal.toned(1.0 - 0.18 * j as f32, 1.0), |_, _| {}));
        }
    }
    for t in [1.6, 2.7] {
        along(b, &runs, t, |b, w, _| { b.cube([0.0, 0.0, -0.8 + (t - 1.6) * 0.5], [w + 0.7, 1.4, 3.4 - (t - 1.6)], l.dark); });
    }
    apart(b, new);
}

/// Conduit, bent at the joints and nowhere else.
pub fn conduit_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, long) = (b.look, reach(s, k.long * 0.9));
    let shape = [[0.0, 0.0, 0.0, 2.0, 2.0], [0.3, 0.6, 0.0, 2.0, 2.0], [0.66, 4.2, 0.0, 1.8, 1.8], [1.0, 8.8, 0.0, 1.8, 1.8]];
    let runs = limbs(b, s, k, (&shape, 3, long), (&shape, 3, long), 13.0, l.metal, |_, _| {});
    for t in [1.0, 2.0] {
        along(b, &runs, t, |b, w, h| {
            b.cube([0.0; 3], [w + 1.0, 2.4, h + 1.0], l.dark);
            b.cube([0.0, 0.0, -h * 0.5 - 0.8], [0.8, 0.8, 0.8], l.trim);
        });
    }
    along(b, &runs, 0.5 + k.whim[0] * 0.3, |b, w, h| { b.cube([0.0; 3], [w + 0.4, 1.8, h + 0.4], l.accent.weave(Weave::Plain)); });
    apart(b, new);
}

/// A pair of skis. They were not a pair.
pub fn ski_limbs(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let long = reach(s, k.long * 1.02);
    let l = b.look;
    let paints = [ODD_FIRE_RED, ODD_ENAMEL_BLUE, ODD_BUS_YELLOW, ODD_PICKET, ODD_LEAF];
    let (p, q) = ((k.whim[0] * 4.99) as usize, (k.whim[1] * 4.99) as usize);
    // (on something that has been painted, so have they; and whose they were still shows in the stripes)
    let own = if l.wood.weave == Weave::Grain { paints[p] } else { l.wood };
    let other = |i: usize| if paints[i].apart(&own) > 0.15 { paints[i] } else { paints[(i + 1) % 5] };
    let shape = [[0.0, 0.0, 0.0, 3.0, 1.6], [0.2, 0.4, 0.0, 3.2, 1.5], [0.42, 2.0, 0.0, 3.2, 1.3], [0.64, 4.6, 0.0, 3.1, 1.2], [0.82, 7.2, 0.0, 3.0, 1.1], [0.93, 7.6, 0.0, 2.6, 1.0], [1.0, 6.2, 0.0, 1.8, 1.0]];
    let mut n = 0;
    limbs(b, s, k, (&shape, 4, long), (&shape, 4, long * 0.94), 13.0, own, |i, c| {
        let other = other(if n < 6 { q } else { (p + 2) % 5 });
        n += 1;
        let c = c.inlay(F::Under, 0, ODD_WILLOW);
        if i == 2 || i == 3 { c.draw(F::Top, |t, d| rows(t, d, 1, 1, other)).band(1, 1, other); }
    });
    apart(b, new);
}

// ---- tips

/// Black horn on both ends, with a groove for the string.
pub fn horn_nocks(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let h = s.bore;
    on_tips(b, s, |b, _| {
        b.cube([0.0, -0.1, 0.0], [h + 0.7, 2.2, h + 0.6], OX_HORN);
        b.cube([0.0, 1.6, -0.2], [h, 1.6, h], OX_HORN.toned(1.2, 1.0));
        b.cube([0.0, 2.9, -0.7], [h - 0.5, 1.4, h - 0.4], OX_HORN.toned(1.5, 0.9));
    });
    apart(b, new);
}

/// Iron thimbles, driven on hot, with a rivet through.
pub fn iron_thimbles(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, _| {
        b.cube([0.0, 0.0, 0.0], [h + 0.8, 2.6, h + 0.7], l.dark).print(F::Sides, 1, 1, &["4"]);
        b.cube([0.0, 1.6, 0.1], [h + 0.2, 1.0, h + 0.2], l.metal);
        b.plate(0.0, 3.6, 1.2, &["23.", "1_2", "321"], l.metal);
    });
    apart(b, new);
}

/// A tine of a stag's antler on each end, forked.
pub fn antler_tips(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (h, bone) = (s.bore, BONE.toned(0.86, 0.9));
    let far = 3.6 + k.whim[1] * 1.6;
    on_tips(b, s, |b, up| {
        b.cube([0.0, -0.2, 0.0], [h + 0.6, 1.6, h + 0.6], CORD.toned(0.7, 0.8));
        b.rod([0.0, -0.4, 0.0], [0.0, 2.6, -0.7], 1.5, false, bone.toned(0.85, 1.0));
        b.rod([0.0, 2.2, -0.6], [0.0, far + 1.2, -3.0], 1.1, false, bone);
        b.rod([0.0, 1.6, -0.4], [if up { 1.6 } else { -1.6 }, far * 0.9, 1.4], 0.9, false, bone.toned(1.1, 1.0));
    });
    apart(b, new);
}

/// Caps of gold, and on the upper one a tassel, so that one can see which way the wind is.
pub fn gilt_caps(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, _| {
        b.cube([0.0, 0.2, 0.0], [h + 0.6, 2.2, h + 0.6], l.trim);
        b.cube([0.0, 1.8, -0.2], [h + 0.1, 1.2, h + 0.1], l.dark);
        b.cube([0.0, 2.8, -0.4], [h - 0.4, 1.0, h - 0.4], l.trim);
    });
    // it hangs from the tip and swings by itself
    let [y, z, _] = s.port;
    let silk = if k.whim[0] < 0.6 { l.accent } else { l.wrap }.weave(Weave::Plain);
    b.on(Bone::Charm, |b| {
        b.plate(0.0, y + 0.4, z - 1.6, &["2", "3", "2"], silk);
        b.cube([0.0, y - 3.2, z - 2.1], [1.2, 1.2, 1.2], l.trim);
        b.cube([0.0, y - 5.2, z - 2.1], [0.9, 3.0, 0.9], silk);
        b.plate(0.0, y - 6.4, z - 1.6, &["3", "2"], silk);
    });
    b.swings(Bone::Charm, [0.0, y + 0.4, z - 2.1], [1.0, 0.0, 0.0], 40.0);
    b.hang(Bone::Charm, Bone::LimbU);
    apart(b, new);
}

/// A spear point on the upper end: for when the quiver is empty and the day is not.
pub fn bow_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    // (nobody can carry more than so much of it through a door)
    let room = (92.0 - (s.port[0] - s.well[0])).clamp(6.0, 13.0);
    let long = (8.0 + k.whim[0] * 5.0).min(room) as usize;
    let cut = |r: &str| -> String { r.chars().take(3).chain(r.chars().skip(3 + 13 - long.min(13))).collect() };
    let blade: Vec<String> = ["...455555555555.", "1112222222222235", "...344444444444."].iter().map(|r| cut(r)).collect();
    let blade: Vec<&str> = blade.iter().map(|r| r.as_str()).collect();
    on_tips(b, s, |b, up| {
        b.cube([0.0, 0.2, 0.0], [h + 0.6, 2.4, h + 0.6], l.trim);
        if up {
            b.cube([0.0, 1.9, 0.0], [h, 1.6, h], l.dark);
            b.plate_at([0.0, 1.6, -1.5], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &blade, l.blade);
            b.at.edge = Some([b.spot([0.0, 1.0, 0.0]), b.spot([0.0, 1.6 + blade[1].len() as f32, 0.0])]);
        } else {
            b.cube([0.0, 1.9, 0.0], [h - 0.3, 1.4, h - 0.3], l.dark);
        }
    });
    apart(b, new);
}

/// Turned like the bill of a crane, with a black line where the string bites.
pub fn crane_nocks(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let h = s.bore;
    let l = b.look;
    on_tips(b, s, |b, _| {
        chain(b, [-1.0, 0.0, 0.0], &[stop([0.0, -1.0, 0.0], h + 0.5, h + 0.5), stop([0.0, 1.4, -0.3], h + 0.2, h + 0.2), stop([0.0, 3.6, -1.6], h - 0.2, h - 0.3), stop([0.0, 5.2, -3.6], 0.8, 0.7)], l.accent.weave(Weave::Plain).grain(0.3), |i, c| if i == 0 { c.band(1, 1, l.dark); });
    });
    apart(b, new);
}

/// A little sun at each end of it, with its rays.
pub fn sun_tips(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, _| {
        b.cube([0.0, 0.0, 0.0], [h + 0.6, 1.8, h + 0.6], l.trim);
        b.cube_r([0.0, 2.4, -0.4], [h - 0.2, 2.8, 2.8], [45.0, 0.0, 0.0], l.metal).inlay(F::Sides, 1, l.accent);
        b.plate(0.0, 5.9, 3.1, &["...4...", "4..3..4", ".3...3.", "43...34", ".3...3.", "4..3..4", "...4..."], l.metal);
    });
    apart(b, new);
}

/// Curled round upon themselves like the horns of a ram.
pub fn ram_tips(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, _| {
        chain(b, [-1.0, 0.0, 0.0], &[stop([0.0, -0.8, 0.0], h + 0.4, h + 0.4), stop([0.0, 1.8, -0.2], h + 0.3, h + 0.2), stop([0.0, 3.6, -1.8], h + 0.1, h - 0.1), stop([0.0, 3.4, -4.2], h, h - 0.3), stop([0.0, 1.4, -4.8], h - 0.2, h - 0.5), stop([0.0, 0.4, -3.2], h - 0.4, h - 0.6)], l.metal, |i, c| if i % 2 == 1 { c.band(1, 1, l.trim); });
    });
    apart(b, new);
}

/// Buds of the blue water-lily, not yet open.
pub fn lily_tips(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, _| {
        b.cube([0.0, -0.1, 0.0], [h + 0.5, 1.4, h + 0.5], l.metal);
        b.cube([0.0, 1.6, 0.0], [h + 0.2, 2.4, h + 0.2], l.trim);
        b.cube_r([0.0, 3.0, 0.0], [h - 0.4, h, h], [45.0, 0.0, 0.0], l.trim.toned(1.2, 1.0));
        for x in [-1.0, 1.0] {
            b.plate(x * (h * 0.5 + 0.3), 3.8, 1.5, &["2.2", "323", "343"], l.metal);
        }
        b.plate(0.0, 4.6, 2.5, &["2...2", "3...3", "32.23", "23.32"], l.metal);
    });
    apart(b, new);
}

/// Wire. It is always wire, in the end.
pub fn wire_tips(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    let long = k.whim[0] > 0.5;
    on_tips(b, s, |b, up| {
        b.cube([0.0, -0.8, 0.0], [h + 0.8, 2.0, h + 0.7], l.trim);
        b.cube([0.0, 1.0, 0.1], [h - 0.1, 1.6, h - 0.1], l.accent.weave(Weave::Plain));
        if up == long {
            b.plate(0.3, 1.4, -0.7, &["..2", ".2.", "2.2", "2.."], l.dark);
        } else {
            b.plate(-0.3, 0.8, -0.8, &["22.", "..2", ".2."], l.dark);
        }
    });
    apart(b, new);
}

/// Two spoons, bound on by their handles. The string goes round the necks.
pub fn spoon_tips(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let (l, h) = (b.look, s.bore);
    on_tips(b, s, |b, up| {
        b.cube([0.0, -1.2, 0.0], [h + 0.8, 2.6, h + 0.8], l.accent.weave(Weave::Plain));
        // (it said two spoons, but nobody looked)
        let spoon: &[&str] = if up { &[".444.", "43335", "43355", ".444.", "..3..", "..3..", "..3.."] } else { &["4.4.4", "4.4.4", "44444", ".333.", "..3..", "..3..", "..3.."] };
        b.plate_at([-2.5, 6.6, -0.3], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], spoon, ODD_CUTLERY);
    });
    apart(b, new);
}

// ---- what the hand closes on

fn grip_at(b: &mut Bench, s: &Seat, off: f32) -> [f32; 2] {
    let [z, y] = s.hand;
    b.at.grip = b.spot([0.0, y + off, z]);
    b.at.rake = 0.0;
    [z, y]
}

/// Leather, wound on wet and left to shrink.
pub fn leather_wrap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    b.cube([0.0, y, z], [3.5, 5.0, 3.4], l.wrap);
    if k.whim[2] > 0.4 {
        b.cube([0.0, y - 2.4, z], [3.8, 0.8, 3.7], l.dark);
    }
    apart(b, new);
}

/// Swelling to fill the palm, and cut in squares so that it does not slip.
pub fn palm_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    let chequered = l.wrap.weave(Weave::Check);
    chain(b, [-1.0, 0.0, 0.0], &[stop([0.0, y - 2.7, z], 3.2, 3.0), stop([0.0, y - 0.9, z + 0.4], 3.9, 3.9), stop([0.0, y + 0.9, z + 0.3], 3.8, 3.7), stop([0.0, y + 2.6, z], 3.3, 3.1)], chequered, |_, _| {});
    apart(b, new);
}

/// Cord crossed over ray skin on something that is held upright: on one of its faces a lozenge of `under` in every gap, and
/// on both sides of that the turns, one over the other.
fn laced_up(t: &mut Tile, under: Mat) {
    let mid = (t.w - 1) / 2;
    for v in 0..t.h {
        for u in 0..t.w {
            let gap = v % 3 == 1;
            let middle = u == mid || t.w % 2 == 0 && u == mid + 1;
            if gap && middle && t.w > 2 {
                t.put(u, v, under.at(if v * 2 < t.h { 4 } else { 3 }));
            } else {
                t.own(u, v, match v % 3 { 0 => 4 - (u != 0) as i32, 1 => 1, _ => 2 } - (v * 3 > t.h * 2) as i32);
            }
        }
    }
}

/// Cord over ray skin, crossed, with a lozenge left at every crossing.
pub fn laced_handle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    b.cube([0.0, y, z], [3.3, 5.2, 3.2], l.wrap.weave(Weave::Plain)).draw(F::Sides, |t, _| laced_up(t, l.accent)).draw(F::Ends, |t, _| laced_up(t, l.accent));
    b.cube([0.0, y + 2.5, z], [3.5, 0.5, 3.4], l.trim);
    b.cube([0.0, y - 2.6, z], [3.5, 0.5, 3.4], l.trim);
    apart(b, new);
}

/// Deerskin, folded over once and sewn down the front. It takes the mark of the hand in a year or two.
pub fn deerskin_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    let hide = l.wrap.weave(Weave::Plain).toned(1.05, 0.95).grain(0.5);
    b.cube([0.0, y, z], [3.4, 5.0, 3.3], hide).print(F::Front, 1, 0, &["w", "0", "w", "0", "w"]);
    b.cube([0.0, y + 1.7, z + 0.1], [3.7, 1.7, 3.5], hide.toned(1.12, 1.0));
    b.cube([0.0, y - 2.6, z], [3.6, 0.6, 3.5], l.accent.weave(Weave::Plain));
    apart(b, new);
}

/// Cane from the heel to the thumb, with a thread of another colour run through it for no reason but that it is another colour.
pub fn cane_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    let cane = l.wrap.weave(Weave::Plain);
    for i in 0..5 {
        let odd = i % 2;
        b.cube([0.0, y - 2.0 + i as f32, z], [3.3 + odd as f32 * 0.3, 0.98, 3.2 + odd as f32 * 0.3], if odd == 1 { cane.toned(1.2, 1.0) } else { cane.toned(0.85, 1.0) }).print(F::Sides, 1, 0, &[if odd == 0 { "w" } else { "." }]);
    }
    b.cube([0.0, y + 2.6, z], [3.5, 0.6, 3.4], l.trim);
    apart(b, new);
}

/// Rings of gold and glaze by turns, and leather between them.
pub fn ringed_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    b.cube([0.0, y, z], [3.3, 5.2, 3.2], l.wrap);
    let n = 2 + (k.whim[0] * 1.99) as i32;
    for i in 0..=n {
        let h = -2.3 + 4.6 * i as f32 / n as f32;
        b.cube([0.0, y + h, z], [3.7, 0.7, 3.6], if i % n == 0 { l.metal } else { l.trim });
    }
    apart(b, new);
}

/// Strips of old linen. Somebody has been wrapped in it before, but he was not using it.
pub fn linen_wrap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let [z, y] = grip_at(b, s, 0.0);
    let linen = b.look.wrap.weave(Weave::Wrap);
    for (i, (h, w)) in [(1.7f32, 3.5f32), (0.2, 3.8), (-1.4, 3.6)].into_iter().enumerate() {
        b.cube_r([0.0, y + h, z], [w, 1.9, w - 0.1], [if i % 2 == 0 { 5.0 } else { -5.0 }, 0.0, 0.0], linen.toned(1.0 - 0.07 * (i % 2) as f32, 1.0));
    }
    // one end has come loose
    let long = 3 + (k.whim[3] * 2.99) as usize;
    b.plate(1.95, y - 1.6, z + 1.6, &["34.", ".43", "..3", ".34", ".4."][..long.min(5)], linen);
    apart(b, new);
}

/// Rag, tape, more rag.
pub fn rag_wrap(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    let cloth = l.wrap.weave(Weave::Plain);
    // each turn of it lies a little over the last
    let folds = |c: Cut| { c.draw(F::All, |t, _| if !matches!(t.way, Facing::Top | Facing::Under) { for v in (1..t.h).step_by(2) { (0..t.w).for_each(|u| t.lift(u, v, -2)) } }); };
    folds(b.cube([0.0, y + 0.9, z], [3.6, 3.0, 3.4], cloth));
    folds(b.cube([0.1, y - 1.5, z + 0.1], [3.8, 2.0, 3.6], l.accent.weave(Weave::Plain)));
    if k.whim[1] > 0.4 {
        b.plate(1.95, y - 2.0, z + 1.2, &["34.", ".33", ".2."], cloth);
    }
    apart(b, new);
}

/// Sheepskin, wool side out. It is warm, at least.
pub fn fleece_wrap(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = grip_at(b, s, 0.0);
    let wool = BONE.toned(0.92, 0.5).weave(Weave::Pebble);
    b.cube([0.0, y, z], [3.7, 4.4, 3.7], wool);
    b.cube([0.0, y - 0.2, z], [4.1, 1.2, 4.0], l.wrap);
    for (x, h) in [(1.9, 2.6), (-1.9, 1.8)] {
        b.plate(x, y + h, z + 1.6, &["3.2.", "2323"], wool);
    }
    apart(b, new);
}

// ---- arrows

/// The shaft and the feathers of an arrow; where its head goes is what comes back.
fn shaft(b: &mut Bench, s: &Seat, long: f32, wood: Mat, vane: &[&str], feather: Mat, cock: Mat) -> f32 {
    let (z, y) = (s.tail[0], s.tail[1]);
    let l = b.look;
    b.bar([0.0, y], 0.8, z + 0.5, z - long, wood);
    b.bar([0.0, y], 1.05, z + 0.7, z - 0.7, l.dark);
    // three feathers, and the odd one is of another colour
    for (deg, m) in [(0.0f32, cock), (120.0, feather), (240.0, feather)] {
        let r = Vec3::new(deg.to_radians().sin(), deg.to_radians().cos(), 0.0);
        let h = vane.len() as f32;
        b.plate_at((Vec3::new(0.0, y, z - 1.2) + r * (h + 0.3)).into(), [0.0, 0.0, -1.0], (-r).into(), vane, m);
    }
    z - long
}
/// An arrow goes back with the string, and what flies away is measured from its point. If there is something in it, one
/// can see it burning behind the head.
fn nocked(b: &mut Bench, s: &Seat, k: &Spec, neck: f32, point: f32) {
    let y = s.tail[1];
    b.slides(Bone::Round, [0.0, 0.0, s.tail[2]]);
    b.at.muzzle = [0.0, y, point].into();
    if k.kind != Load::Plain {
        let l = b.look;
        b.bar([0.0, y], 1.7, neck + 3.4, neck + 1.2, l.glow);
        b.bar([0.0, y], 2.0, neck + 3.9, neck + 3.2, l.dark);
        b.at.lamp = Some(([0.0, y, neck + 2.3].into(), 0.6));
    }
}
const GOOSE_VANE: [&str; 3] = ["332..", "2332.", "32332"];
const LONG_VANE: [&str; 3] = ["3323...", "23323..", "3232332"];

/// Ash, goose, and a head with two broad wings.
pub fn broad_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 31.0, ASH, &GOOSE_VANE, GOOSE, l.accent);
        let y = s.tail[1];
        b.bar([0.0, y], 1.1, z + 1.4, z - 0.6, l.dark);
        b.plate(0.0, y + 2.5, z + 0.6, &["34.....", ".3444..", "2334455", ".12334.", "12....."], l.blade);
        nocked(b, s, k, z, z - 6.4);
    });
    apart(b, new);
}

/// A plain spike with four corners: it was made for mail, and there is still some about.
pub fn bodkin_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 32.0, ASH.toned(0.9, 0.9), &GOOSE_VANE, GOOSE.toned(0.7, 0.8), GOOSE);
        let y = s.tail[1];
        b.bar([0.0, y], 1.5, z + 0.8, z - 0.8, l.blade);
        b.taper([z - 0.8, y, 1.4, 1.4], [z - 5.6, y, 0.4, 0.4], l.blade);
        nocked(b, s, k, z, z - 5.6);
    });
    apart(b, new);
}

/// For birds, windows, and the neighbour's dog: it has a knob where the point should be.
pub fn blunt_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 31.0, ASH, &["33..", "3333"], GOOSE, l.accent);
        let y = s.tail[1];
        b.bar([0.0, y], 1.6, z + 0.6, z - 1.0, l.wood);
        b.bar([0.0, y], 2.3, z - 1.0, z - 3.2, l.wood.toned(1.2, 1.0));
        nocked(b, s, k, z, z - 3.2);
    });
    apart(b, new);
}

/// It goes in more easily than it comes out.
pub fn barbed_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 32.0, l.wood.toned(1.2, 0.9), &GOOSE_VANE, GOOSE.toned(0.8, 1.0), l.accent);
        let y = s.tail[1];
        b.bar([0.0, y], 1.1, z + 1.2, z - 0.6, l.dark);
        b.plate(0.0, y + 3.5, z + 2.6, &["34......", ".234....", "..2344..", "...23455", "..1234..", ".123....", "12......"], l.blade);
        nocked(b, s, k, z + 1.0, z - 5.4);
    });
    apart(b, new);
}

/// A turnip of lacquer with holes in it. One hears it coming, and is meant to.
pub fn whistling_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 34.0, l.wood.weave(Weave::Plain), &LONG_VANE, GOOSE, l.accent.weave(Weave::Plain));
        let y = s.tail[1];
        b.bar([0.0, y], 1.5, z + 1.6, z + 0.2, l.trim);
        b.bar([0.0, y], 2.5, z + 0.2, z - 2.8, l.wood.weave(Weave::Plain)).print(F::Flanks, 1, 1, &["#"]);
        b.bar([0.0, y], 1.7, z - 2.8, z - 4.2, l.trim);
        b.plate(0.0, y + 1.5, z - 3.6, &[".555..", "222225", ".444.."], l.blade);
        nocked(b, s, k, z + 1.0, z - 9.4);
    });
    apart(b, new);
}

/// Shaped like a swallow with its beak open: it does not make a hole, it takes something off.
pub fn swallow_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 34.0, l.wood.weave(Weave::Plain), &LONG_VANE, GOOSE, l.accent.weave(Weave::Plain));
        let y = s.tail[1];
        b.bar([0.0, y], 1.2, z + 1.6, z - 0.4, l.trim);
        b.plate(0.0, y + 3.5, z, &[".....35", "...235.", ".1225..", "2224...", ".1225..", "...235.", ".....35"], l.blade);
        nocked(b, s, k, z, z - 6.6);
    });
    apart(b, new);
}

/// Long and thin as a willow leaf, and folded as carefully as any sword.
pub fn willow_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 33.0, l.wood.weave(Weave::Plain), &LONG_VANE, GOOSE.toned(0.62, 1.2), l.accent.weave(Weave::Plain));
        let y = s.tail[1];
        b.bar([0.0, y], 1.15, z + 1.8, z - 0.4, l.wrap.weave(Weave::Plain));
        b.plate(0.0, y + 1.5, z, &["..5555555..", "22222222235", "..4444444.."], l.blade);
        nocked(b, s, k, z, z - 10.6);
    });
    apart(b, new);
}

/// A river reed, and three little fins of bronze.
pub fn reed_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 30.0, l.wood, &["333..", "2323."], l.accent, l.trim);
        let y = s.tail[1];
        b.bar([0.0, y], 1.3, z + 2.0, z - 0.2, l.dark);
        b.bar([0.0, y], 0.9, z - 0.2, z - 3.6, l.blade);
        for deg in [0.0f32, 120.0, 240.0] {
            let r = Vec3::new(deg.to_radians().sin(), deg.to_radians().cos(), 0.0);
            b.plate_at((Vec3::new(0.0, y, z - 0.2) + r * 2.0).into(), [0.0, 0.0, -1.0], (-r).into(), &["34...", "23451"], l.blade);
        }
        nocked(b, s, k, z, z - 5.2);
    });
    apart(b, new);
}

/// The head is a small sun with all its rays, and every one of them is sharp.
pub fn sun_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 30.0, l.wood, &["cc...", "dddd.", "ccccc"], l.trim, l.accent);
        let y = s.tail[1];
        b.bar([0.0, y], 1.4, z + 1.8, z - 0.2, l.metal);
        b.plate(0.0, y + 3.5, z + 0.8, &["...3....", ".4.3.4..", ".34c43..", "33cvc345", ".34c43..", ".4.3.4..", "...3...."], l.metal);
        b.plate_at([-1.5, y, z - 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &[".44.", "3cc3", ".44."], l.metal);
        nocked(b, s, k, z + 0.6, z - 6.8);
    });
    apart(b, new);
}

/// Tow and pitch in a little cage, and it has been lit.
pub fn fire_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let fire = if k.kind == Load::Plain { LAVA } else { l.glow };
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 32.0, l.wood, &GOOSE_VANE, l.trim, l.accent);
        let y = s.tail[1];
        b.bar([0.0, y], 1.7, z + 2.6, z - 1.0, l.wrap.toned(0.7, 1.0));
        b.bar([0.0, y], 1.9, z + 1.8, z - 0.2, fire);
        b.plate(0.0, y + 2.0, z + 2.6, &["23332", "2...2", "....", "2...2", "23332"], l.dark);
        b.plate(0.0, y + 4.0, z + 1.6, &[".3.", "242", ".4."], fire);
        b.taper([z - 1.0, y, 1.3, 1.3], [z - 4.8, y, 0.4, 0.4], l.blade);
        b.slides(Bone::Round, [0.0, 0.0, s.tail[2]]);
        b.at.muzzle = [0.0, y, z - 4.8].into();
        b.at.lamp = Some(([0.0, y, z + 1.0].into(), 0.7));
    });
    apart(b, new);
}

/// A broom handle, a nail, and two playing cards.
pub fn nail_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    // (a red two, or a black one)
    let pip = if k.whim[2] > 0.5 { 'R' } else { '#' };
    let l = crate::look::Look { wrap: if pip == 'R' { ODD_FIRE_RED } else { l.wrap }, ..l };
    let was = std::mem::replace(&mut b.look, l);
    let card = [format!("444{pip}."), format!("4{pip}444"), "44444".to_string()];
    let card: Vec<&str> = card.iter().map(|r| r.as_str()).collect();
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 30.0, was.wood, &card, ODD_PICKET, ODD_PICKET);
        let y = s.tail[1];
        b.bar([0.0, y], 1.3, z + 2.2, z - 0.4, was.accent.weave(Weave::Plain));
        b.bar([0.0, y], 0.7, z - 0.4, z - 5.0, ODD_CUTLERY);
        nocked(b, s, k, z, z - 5.0);
    });
    b.look = was;
    apart(b, new);
}

/// It is a fork. It was always a fork. It goes in like anything else.
pub fn fork_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let vane = l.wrap.weave(Weave::Plain);
        let z = shaft(b, s, 30.0, l.wood, &["3.3.", "3333", "2222"], vane, vane.toned(0.8, 1.0));
        let y = s.tail[1];
        b.bar([0.0, y], 1.35, z + 2.4, z - 0.6, l.accent.weave(Weave::Plain));
        b.plate(0.0, y + 2.5, z + 0.4, &["...4445", "..34...", "3344445", "..34...", "...4445"], ODD_CUTLERY);
        nocked(b, s, k, z + 0.8, z - 6.6);
    });
    apart(b, new);
}

/// The end of a bottle. The glass was green, and what was in it is gone.
pub fn bottle_arrow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = shaft(b, s, 30.0, l.wood, &["3.3.", "3333"], GOOSE.toned(0.6, 1.0), GOOSE);
        let y = s.tail[1];
        b.bar([0.0, y], 1.3, z + 2.0, z - 0.8, l.wrap.weave(Weave::Plain));
        b.plate(0.0, y + 2.5, z + 0.2, &["..35..", ".2335.", "223335", ".2235.", "..2..."], ODD_BOTTLE_GREEN.toned(1.25, 1.0));
        nocked(b, s, k, z + 0.6, z - 5.8);
    });
    apart(b, new);
}

// ---- above the hand, below it, and what is hung on

/// Three bristles set in wax: for twenty paces, for forty, and for luck.
pub fn bristle_sight(b: &mut Bench, _: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([-1.6, 5.0, -1.5], [0.9, 3.4, 1.6], BONE);
    let n = 2 + (k.whim[1] * 1.99) as i32;
    for i in 0..n {
        let y = 4.2 + i as f32 * 1.1;
        b.rod([-1.2, y, -2.0], [1.9, y, -2.5], 0.35, false, l.dark);
        b.cube([2.1, y, -2.5], [0.7, 0.7, 0.7], l.accent);
    }
    b.at.eye = [2.1, 4.2, 9.0].into();
    apart(b, new);
}

/// A curtain ring on a stalk. What is inside it is what is meant.
pub fn hoop_sight(b: &mut Bench, _: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.rod([0.6, 4.4, -1.8], [2.6, 4.4, -2.2], 0.7, false, l.dark);
    b.plate_at([2.2, 7.0, -2.2], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".444.", "4...4", "3...3", "3...3", ".333."], l.trim);
    b.at.eye = [4.7, 4.5, 9.0].into();
    apart(b, new);
}

/// A fork of bone for the arrow to ride in, worn shiny.
pub fn bone_rest(b: &mut Bench, _: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    b.cube([0.1, 0.1, -2.1], [1.4, 1.0, 1.4], BONE.toned(0.8, 1.0));
    b.rod([0.4, 0.4, -2.2], [1.5, 2.9, -2.5], 0.7, false, BONE);
    b.rod([-0.3, 0.4, -2.2], [-1.2, 2.5, -2.4], 0.7, false, BONE);
    apart(b, new);
}

/// A ring of gilt with a piece out of it, no bigger than a thumb: the moon, on the night one ought to have gone.
pub fn gilt_notch(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let y = s.crown[2] - 2.6;
    b.cube([0.0, y, -1.7], [1.6, 2.0, 0.9], l.trim);
    b.plate(0.0, y + 2.5, -1.9, &[".343.", "34.44", "3....", "33.34", ".332."], l.trim);
    b.cube_r([0.0, y, -4.6], [0.7, 0.9, 0.9], [45.0, 0.0, 0.0], l.accent);
    apart(b, new);
}

/// A bead on a silk thread. When it stops trembling, let go.
pub fn thread_bead(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let top = s.crown[2] - 0.8;
    b.cube([-1.5, top, -1.4], [0.7, 1.2, 1.0], l.trim);
    b.rod([-1.5, top, -1.8], [2.4, top + 0.3, -3.2], 0.5, false, l.trim);
    b.rod([2.3, top + 0.2, -3.2], [1.3, 1.4, -2.0], 0.25, false, l.wrap.weave(Weave::Plain));
    b.cube([1.85, top - 1.9, -2.7], [0.95, 0.95, 0.95], l.accent.weave(Weave::Plain));
    b.at.eye = [1.85, top - 1.9, 9.0].into();
    apart(b, new);
}

/// A leaf of brass for the arrow to lie on, with its veins drawn in.
pub fn leaf_rest(b: &mut Bench, _: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.2, 0.3, -1.8], [1.2, 1.0, 1.2], l.trim);
    b.plate_at([-1.2, 0.86, -1.6], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &[".343..", "343434", ".343.."], l.trim);
    b.plate(1.5, 2.4, -2.0, &["..3", ".34", "34."], l.trim);
    apart(b, new);
}

/// An eye, with its lashes and the tear under it. It is looking where the arrow is going.
pub fn wide_eye(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    // (where there is a disc already, it looks out from below the hand)
    let y = if s.crown[1] > 0.0 { -3.2 } else { 9.0 };
    b.plate(1.75, y, 1.2, &["..34443..", ".4dddd44.", "44dg#dd34", ".33dcd344", "..4.3....", ".4..23...", "4....2..."], l.metal);
    b.cube([1.6, y - 2.7, -0.6], [0.5, 1.0, 1.0], l.metal);
    apart(b, new);
}

/// A hawk no larger than a thumb, sitting where the arrow goes past, and seeing everything first.
pub fn little_hawk(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let y = s.crown[2] - 0.4;
    let l = b.look;
    b.cube([0.0, y - 1.0, -2.0], [1.6, 1.2, 1.8], l.trim);
    hawk(b, [0.0, y - 0.4, -1.4]);
    apart(b, new);
}
/// The bird itself, on its feet at a place, looking forward.
fn hawk(b: &mut Bench, at: P3) {
    let l = b.look;
    let [x, y, z] = at;
    b.cube([x, y + 1.9, z - 0.4], [1.3, 2.6, 1.6], l.metal);
    b.cube([x, y + 3.8, z - 0.9], [1.3, 1.4, 1.5], l.metal).print(F::Sides, 0, 0, &[".#"]);
    b.cube([x, y + 3.5, z - 1.9], [0.6, 0.6, 0.7], l.dark);
    b.both(|b| { b.plate(x + 0.8, y + 3.2, z + 1.6, &[".ccc", "ddd.", "cc..", "d..."], l.metal); });
    b.cube([x, y + 0.3, z - 0.4], [1.0, 0.8, 1.0], l.accent);
}

/// Two little horns with their points crossed, and the arrow lies in the crossing.
pub fn crossed_horns(b: &mut Bench, _: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let horn = horn(b).toned(1.0 + k.whim[1] * 0.4, 1.0);
    b.cube([0.1, 0.0, -2.0], [2.2, 1.1, 1.3], l.metal);
    b.rod([-0.8, 0.2, -2.1], [1.2, 3.0, -2.4], 0.7, false, horn);
    b.rod([0.9, 0.2, -2.4], [-1.0, 2.8, -2.6], 0.7, false, horn);
    b.cube([1.3, 3.1, -2.4], [0.7, 0.7, 0.7], l.trim);
    b.cube([-1.1, 2.9, -2.6], [0.7, 0.7, 0.7], l.trim);
    apart(b, new);
}

/// Hammered in and bent over.
pub fn bent_nail(b: &mut Bench, _: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.rod([-0.8, 0.4, -1.8], [1.9, 0.5, -1.9], 0.6, false, l.trim);
    b.rod([1.8, 0.4, -1.9], [2.1, 2.5, -2.0], 0.6, false, l.trim);
    b.cube([2.1, 2.7, -2.0], [1.1, 0.4, 1.1], l.trim.toned(1.2, 1.0));
    apart(b, new);
}

/// Three more, close to hand: heads up in a leather hood, feathers down.
pub fn stave_quiver(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, top) = (-3.1, s.crown[2].min(8.0));
    b.cube([x, top - 1.6, -0.6], [2.2, 4.6, 4.8], l.wrap.weave(Weave::Plain)).print(F::Sides, 0, 0, &["11111", "3...3"]);
    b.cube([x, top + 0.9, -0.6], [2.5, 0.8, 5.1], l.dark);
    b.cube([x + 0.8, s.chin[1] + 1.6, -0.6], [2.8, 0.9, 4.4], l.dark);
    let n = 2 + (k.whim[3] * 1.99) as i32;
    for i in 0..n {
        let z = -0.6 + (i as f32 - (n - 1) as f32 * 0.5) * 1.5;
        let foot = -20.0 - (i % 2) as f32 * 1.4;
        b.rod([x, top - 3.0, z], [x, foot, z], 0.7, false, ASH);
        b.plate_at([x, foot + 0.4, z + 0.9], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0], &["3332.", "33322"], if i == 0 { l.accent } else { GOOSE });
    }
    apart(b, new);
}

/// A knob of brass on a rod, pushed out in front so that the bow sits still.
pub fn counterweight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, out) = (s.chin[1] + 1.4, -9.0 - k.whim[0] * 4.0);
    b.cube([0.0, y, -1.5], [2.0, 1.8, 1.6], l.dark);
    b.bar([0.0, y], 0.9, -1.8, out, l.metal);
    b.bar([0.0, y], 2.3, out + 0.6, out - 2.4, l.accent);
    b.bar([0.0, y], 1.4, out - 2.4, out - 3.2, l.dark);
    apart(b, new);
}

/// The end of a hedging hook, riveted under the hand. It is still a good edge.
pub fn foot_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let y = s.chin[1] + 2.0;
    b.cube([0.0, y, -1.4], [1.8, 2.6, 1.2], l.dark).print(F::Sides, 0, 0, &["e", ".", "e"]);
    // (dark in the back of it, and bright along the edge)
    let cut = if k.whim[2] > 0.5 { ["22222.....", "2333322...", "..5533322.", "....553332", ".......533", "........55"] } else { ["22222222..", ".333333322", "...5553333", "......555.", "..........", ".........."] };
    b.plate(0.0, y + 1.4, -1.2, &cut, l.blade);
    b.at.edge = Some([[0.0, y, -1.6].into(), [0.0, y - 2.6, -10.6].into()]);
    apart(b, new);
}

/// A little lantern with panes of horn, for whoever hunts what comes out at night.
pub fn horn_lantern(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.chin[1] + 1.6, -4.6);
    b.rod([0.0, y, -1.0], [0.0, y + 0.2, z], 0.8, false, l.dark);
    b.on(Bone::Coil, |b| {
        b.cube([0.0, y - 2.6, z], [2.4, 2.8, 2.4], l.glow);
    });
    b.cube([0.0, y - 0.7, z], [2.8, 1.0, 2.8], l.dark);
    b.cube([0.0, y - 4.4, z], [2.8, 0.9, 2.8], l.dark);
    for (x, q) in [(1.2, 1.2), (1.2, -1.2), (-1.2, 1.2), (-1.2, -1.2)] {
        b.cube([x, y - 2.6, z + q], [0.5, 3.0, 0.5], l.dark);
    }
    b.at.lamp = Some(([0.0, y - 2.6, z].into(), 0.8));
    apart(b, new);
}

/// Line on a reel, for shooting at fish and being able to prove it.
pub fn line_reel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.chin[1] + 1.2, -3.4);
    b.cube([0.0, y, -1.6], [1.6, 1.4, 1.6], l.dark);
    let ring = |r: f32| { let q = r * 0.4142; [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + z, p[1] + y]) };
    b.slab(&ring(1.7), -1.0, 1.0, ODD_TWINE.weave(Weave::Plain));
    let plate = l.accent.weave(Weave::Plain);
    b.slab(&ring(2.4), 1.0, 1.5, plate).print(F::R, 2, 2, &["g"]);
    b.slab(&ring(2.4), -1.5, -1.0, plate).print(F::L, 2, 2, &["g"]);
    b.rod([1.5, y + 1.2, z - 0.6], [2.6, y + 1.2, z - 0.6], 0.8, false, l.dark);
    // the line runs up to the arrow
    b.rod([0.0, y + 1.6, z], [0.7, 1.0, -2.2], 0.3, false, gut(k));
    apart(b, new);
}

/// Two ribbons from the foot of it, as long as an arm. The wind is written on them.
pub fn silk_streamers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let y = s.chin[1] + 1.8;
    let silk = if k.whim[2] < 0.65 { l.accent } else { l.wrap }.weave(Weave::Plain);
    b.cube([0.0, y, -0.2], [3.2, 1.2, 3.2], silk);
    b.cube([0.0, y, -1.9], [1.4, 1.4, 0.8], l.trim);
    b.plate(0.3, y + 0.4, -1.8, &["3...", "33..", ".43.", "..43", "..33", ".32.", "32..", "22..", ".21.", "..1."], silk);
    b.plate(-0.4, y + 0.4, -1.6, &["33....", ".333..", "..433.", "...43.", "...33.", "....32", "....22", ".....1"], silk);
    apart(b, new);
}

/// An iron fan, open. It is for giving orders with, and for the arrow that nobody ordered.
pub fn war_fan(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let y = s.chin[1] + 2.0;
    b.cube([0.0, y, -1.7], [1.8, 2.0, 1.4], l.trim);
    b.plate(0.0, y + 3.4, -2.0, &["..effe..", ".elilie.", "eililile", "dlililid", ".dilild.", "..clic..", "...cc...", "...b...."], l.dark);
    b.cube([0.0, y - 0.2, -2.6], [0.8, 0.8, 0.8], l.trim);
    apart(b, new);
}

/// A case for scrolls, with arrows in it. They are also a kind of letter.
pub fn scroll_case(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, top) = (-3.2, s.crown[2].min(7.0));
    let foot = top - 15.0;
    b.post(&round8([x, -0.6], 1.6), foot, top, l.wood);
    for (y, m) in [(top - 0.4, l.metal), (top - 5.0, l.trim), (foot + 5.0, l.trim), (foot + 0.4, l.metal)] {
        b.post(&round8([x, -0.6], 1.95), y - 0.6, y + 0.6, m);
    }
    for y in [3.8, -4.6] {
        b.cube([-1.8, y, -0.4], [2.6, 0.9, 2.2], l.dark);
    }
    let n = 3;
    for i in 0..n {
        let z = -0.6 + (i as f32 - 1.0) * 1.1;
        let up = top + 4.4 + ((i as f32 + k.whim[0] * 3.0) % 2.0);
        b.rod([x, top - 1.0, z], [x, up, z], 0.6, false, l.wood.toned(1.15, 1.0));
        b.plate_at([x, up, z + 0.8], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], &["333", "233"], if i == 1 { l.accent } else { l.trim });
    }
    apart(b, new);
}

/// Something that hangs from a point and swings there, unless there is something swinging already.
fn dangle(b: &mut Bench, from: P3, f: impl FnOnce(&mut Bench)) {
    // a staple in the flank to hang it from
    b.cube([from[0] - 0.4, from[1] + 0.1, from[2]], [1.7, 0.55, 0.55], b.look.dark);
    if b.joints.iter().any(|j| j.bone == Bone::Charm) {
        f(b);
    } else {
        let at = b.spot(from);
        b.on(Bone::Charm, f);
        b.swings(Bone::Charm, at.into(), [1.0, 0.0, 0.0], 40.0);
    }
}

/// Feathers on a thong. One of them is not from any bird that he knows.
pub fn tied_feathers(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.35;
    let odd = [GOOSE.toned(0.45, 1.0), l.accent, ODD_ENAMEL_BLUE.toned(1.15, 1.0)][(k.whim[3] * 2.99) as usize];
    dangle(b, [x, y, z], |b| {
        b.cube([x, y, z], [0.8, 0.8, 1.2], l.wrap.weave(Weave::Plain));
        // (the quill is the light line in the middle, and the tip of it is dark)
        b.plate(x, y - 0.2, z + 1.4, &[".4", "34", "34", "34", "34", "1."], GOOSE);
        b.plate(x + 0.25, y - 0.2, z + 0.2, &["4.", "43", "43", ".1"], odd);
    });
    apart(b, new);
}

/// A hare's foot. It was not lucky for the hare.
pub fn hares_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.6;
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 0.5, &["2", "3"], CORD);
        b.cube([x, y - 2.0, z], [0.9, 0.7, 1.1], l.accent);
        b.cube([x, y - 3.6, z], [1.1, 2.6, 1.3], DRIFT.toned(1.0, 1.2));
        b.cube([x, y - 5.1, z - 0.3], [1.0, 0.9, 1.7], BONE);
    });
    apart(b, new);
}

/// Paper, cut and folded so that it falls like lightning. Something is meant to notice.
pub fn paper_slips(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    let paper = SNOW_LACQUER.weave(Weave::Plain);
    dangle(b, [x, y, z], |b| {
        b.cube([x, y, z], [0.9, 0.7, 2.4], l.wrap.weave(Weave::Plain));
        b.plate(x, y - 0.2, z + 1.4, &["44.", "44.", ".55", ".55", "33.", "33."], paper);
        if k.whim[1] > 0.4 {
            b.plate(x + 0.3, y - 0.2, z - 0.2, &["4.", "4.", ".5", ".5", "3."], paper);
        }
    });
    apart(b, new);
}

/// Two little bells on a cord. They do not ring unless something is wrong.
pub fn two_bells(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.6;
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 1.0, &["343", "2.3", "2.2", "..2"], l.wrap.weave(Weave::Plain));
        b.cube([x, y - 3.6, z + 0.6], [1.9, 1.9, 1.9], l.trim).print(F::Sides, 0, 0, &["ed", "#c"]);
        b.cube([x, y - 4.9, z - 1.5], [1.9, 1.9, 1.9], l.trim).print(F::Sides, 0, 0, &["ed", "c#"]);
    });
    apart(b, new);
}

/// A tassel of silk, the length of a hand, with a knot that means something to six families.
pub fn red_tassel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.5;
    let silk = if k.whim[2] < 0.6 { l.accent } else { l.wrap }.weave(Weave::Plain).grain(0.3);
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 1.0, &[".3.", "343", "3.3", "232", ".2."], silk);
        b.cube([x, y - 5.0, z - 0.5], [1.4, 1.1, 1.4], l.trim);
        b.cube([x, y - 7.4, z - 0.5], [1.2, 3.8, 1.8], silk).draw(F::Round, |t, _| for v in 0..t.h { for u in 0..t.w { t.own(u, v, if v == t.h - 1 { 1 } else { 3 - (u & 1) }) } });
    });
    apart(b, new);
}

/// A bead of blue glass with an eye in it: it looks back.
pub fn blue_eye(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.5;
    let blue = NIGHT_STONE.toned(1.12, 1.0).fleck((0, 0.0));
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 0.5, &["3", "2"], l.dark);
        b.cube_r([x, y - 3.2, z], [0.8, 2.6, 2.6], [45.0, 0.0, 0.0], blue).inlay(F::Sides, 1, ALABASTER).print(F::Sides, 1, 1, &["#"]);
        if k.whim[2] > 0.4 {
            b.plate(x, y - 5.0, z + 0.5, &["4", "3", "4"], l.trim);
            b.plate(x, y - 5.0, z + 1.9, &["3", "4"], l.metal);
        }
    });
    apart(b, new);
}

/// A net of beads, such as is laid over somebody's chest when everything else has been tried.
pub fn bead_net(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    let v: [&str; 6] = if k.whim[1] > 0.5 { ["4444444", "ccccccc", "3333333", "vvvvvvv", "ccccccc", ".3.3.3."] } else { ["4444444", "ccccccc", ".33333.", ".ccccc.", "..vvv..", "...3..."] };
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.3, z + 3.4, &v, l.metal);
        b.cube([x - 0.1, y - 0.1, z], [0.7, 0.9, 1.4], l.metal);
    });
    apart(b, new);
}

/// A pair of scales. One of the pans is always a little lower. Nobody has worked out which.
pub fn little_scales(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.5;
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.3, z + 0.5, &["4", "3"], l.metal);
        b.plate(x, y - 1.6, z + 3.5, &["3434343", "2.....2", "2.....3", "3.....2", "......3"], l.metal);
        b.cube([x, y - 5.8, z + 3.0], [2.0, 0.6, 2.0], l.metal);
        b.cube([x, y - 6.8, z - 3.0], [2.0, 0.6, 2.0], l.metal);
        b.cube([x, y - 6.3, z - 3.0], [0.7, 0.6, 1.0], l.accent);
    });
    apart(b, new);
}

/// Bottle tops on a wire: a tally of something.
pub fn bottle_tops(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 0.5, &["2", "1", "2", "2", "1"], l.dark);
        let n = 2 + (k.whim[0] * 1.99) as i32;
        for i in 0..n {
            let m = [ODD_FIRE_RED, ODD_BUS_YELLOW, ODD_CUTLERY][((i as f32 + k.whim[3] * 2.99) as usize) % 3];
            b.cube([x + 0.2, y - 1.6 - i as f32 * 1.7, z - 0.3 + (i % 2) as f32 * 0.8], [0.5, 1.6, 1.8], m);
        }
    });
    apart(b, new);
}

/// The number off a house. There is no use going there now.
pub fn house_number(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    let n = [["###", "..#", ".#.", ".#."], [".#.", "##.", ".#.", "###"], ["##.", "..#", ".#.", "###"], ["#.#", "#.#", "###", "..#"]][(k.whim[1] * 3.99) as usize];
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 0.5, &["2", "1"], l.dark);
        b.turned([x, y - 1.5, z], [10.0, 0.0, 0.0], |b| {
            // white on blue enamel, to be read from either side
            b.cube([x + 0.1, y - 4.4, z], [0.4, 6.0, 5.0], ODD_ENAMEL_BLUE)
                .draw(F::R, |t, _| (0..12).filter(|i| n[i / 3].as_bytes()[i % 3] == b'#').for_each(|i| t.put(1 + i as i32 % 3, 1 + i as i32 / 3, ODD_PICKET.at(4))))
                .draw(F::L, |t, _| (0..12).filter(|i| n[i / 3].as_bytes()[i % 3] == b'#').for_each(|i| t.put(3 - i as i32 % 3, 1 + i as i32 / 3, ODD_PICKET.at(4))));
        });
    });
    apart(b, new);
}

/// A ribbon from the fair. She won it for something. She will not say what.
pub fn fair_ribbon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    use crate::look::{HOB_APRON_RED, HOB_CART_YELLOW, HOB_LEAF, HOB_LINEN, HOB_SHOW_BLUE};
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    let silk = [HOB_APRON_RED, HOB_SHOW_BLUE.toned(1.15, 1.0), HOB_CART_YELLOW, HOB_LEAF][(k.whim[0] * 3.99) as usize];
    dangle(b, [x, y, z], |b| {
        // a rosette, and two tails
        b.cube_r([x, y - 0.6, z], [0.6, 2.2, 2.2], [45.0, 0.0, 0.0], silk);
        b.cube([x + 0.3, y - 0.6, z], [0.5, 1.2, 1.2], HOB_LINEN);
        b.plate(x, y - 1.6, z + 1.8, &[".32", "23.", "32.", "3.2"], silk);
        b.plate(x + 0.2, y - 1.6, z - 0.1, &["32.", ".23", ".33", "3.2", "..3"], silk);
    });
    apart(b, new);
}

// ------------------------------------------------------------- crossbows
//
// Here the seat means what it means on a gun, with this besides: `nose` is the front of the tiller, where the bow is let
// in, `port` is the nut that holds the string, and `well` a bare place underneath for whatever draws it.

/// What a tiller leaves behind it for the rest.
struct Tiller {
    nose: f32,
    nut: f32,
    tail: [f32; 3],
    hand: [f32; 2],
    well: [f32; 2],
    /// how low the underside of its front is, and how high its top behind the nut
    under: f32,
    top: f32,
    wide: f32,
}
fn tiller_seat(b: &mut Bench, s: &mut Seat, t: Tiller) {
    *s = Seat {
        nose: t.nose, face: t.nose, chin: [t.nose + 3.0, t.under], tail: t.tail, hand: t.hand, well: t.well, crown: [t.tail[0] - 1.0, t.nut + 2.0, t.top],
        flank: [t.wide * 0.5, (t.under + t.top) * 0.5, (t.nose + t.nut) * 0.5], wide: t.wide, port: [0.0, 0.0, t.nut], bore: 1.0,
    };
    b.at.gate = Some([0.0, 0.4, t.nut - 5.0].into());
    b.at.eye = [0.0, 2.6, t.tail[0] - 1.0].into();
    b.at.muzzle = [0.0, 0.0, t.nose].into();
    b.at.fore = Some(([0.0, t.under, (t.nose + t.well[0]) * 0.5].into(), Palm::Under));
}

/// The nut that holds the string, and the spring that keeps the bolt from sliding off when one looks down.
fn nut(b: &mut Bench, z: f32, wheel: Mat, spring: Mat) {
    b.cube([0.0, -0.35, z + 0.75], [1.9, 1.7, 1.5], wheel);
    b.cube([0.0, 0.6, z + 1.1], [0.9, 0.5, 0.8], wheel);
    b.cube_r([0.0, 1.0, z + 1.4], [0.7, 0.35, 5.6], [6.0, 0.0, 0.0], spring);
    b.cube([0.0, 0.6, z + 3.9], [1.0, 1.6, 0.8], spring);
}

/// A trigger, and a guard round it as thin as a line. `z` is where the trigger hangs, `y` the underside there.
fn trigger(b: &mut Bench, y: f32, z: f32, tongue: Mat, guard: &[&str], line: Mat) {
    b.on(Bone::Trigger, |b| { b.plate(0.0, y, z, &["2", "1"], tongue); });
    b.swings(Bone::Trigger, [0.0, y, z - 0.5], [1.0, 0.0, 0.0], 22.0);
    b.plate(0.0, y, z + 1.6, guard, line);
}
const LOOP: [&str; 4] = ["....2", "....1", "1..12", ".212."];

/// Both halves of the bow let into the front of a tiller, and the string from tip to tip. `shape` is one half from the
/// tiller outward: how far along it (a share of the whole), how far back, how high, how tall and how thick. The string is
/// tied at the stop numbered `hook`. What comes back is where the two halves run, the left one first.
#[allow(clippy::too_many_arguments)]
fn prod(b: &mut Bench, s: &mut Seat, at: [f32; 2], shape: &Shape, hook: usize, long: f32, mat: Mat, cord: Mat, mut then: impl FnMut(usize, Cut)) -> [Vec<Stop>; 2] {
    let ([z, y], l) = (at, b.look);
    let root = s.wide * 0.5 + 0.1;
    let nut = s.port[2] - 0.2;
    let runs = [-1.0f32, 1.0].map(|m| shape.iter().map(|q| stop([m * (root + q[0] * long), y + q[2], z + q[1]], q[3], q[4])).collect::<Vec<_>>());
    let mut line = 0.0;
    for (i, (limb, half, m)) in [(Bone::LimbU, Bone::StringU, -1.0f32), (Bone::LimbD, Bone::StringD, 1.0)].into_iter().enumerate() {
        let run = &runs[i];
        let h = hook.clamp(1, run.len() - 1);
        let d = (run[(h + 1).min(run.len() - 1)].at - run[h - 1].at).normalize_or(Vec3::X * m);
        let tie = run[h].at + Vec3::new(-d.z * m, 0.0, d.x * m) * (run[h].deep * 0.5 + 0.15);
        let mid = Vec3::new(0.0, 0.0, tie.z);
        line = tie.z;
        b.on(limb, |b| chain(b, [0.0, m, 0.0], run, mat, &mut then));
        b.on(half, |b| {
            b.rod(tie.into(), mid.into(), 0.5, false, cord);
            let d = (tie - mid).normalize_or(Vec3::X);
            b.rod((mid + d * 3.0).into(), (mid - d * 0.2).into(), 0.85, false, l.dark);
            // and a loop of it round the end
            b.cube([tie.x, tie.y, tie.z - 0.1], [0.9, run[h].wide + 0.5, 0.8], cord);
        });
        let flat = |p: Vec3| Vec2::new(p.x * m, p.z);
        let (bend, turn) = give(Vec2::new(root, z), flat(tie), flat(mid), (nut - tie.z).max(3.0));
        b.swings(limb, [root * m, y, z], [0.0, -m, 0.0], bend);
        b.swings(half, tie.into(), [0.0, -m, 0.0], turn);
        b.hang(half, limb);
    }
    b.at.bolt = Some([0.0, 0.0, line].into());
    runs
}
/// How long one half of the bow of a crossbow is.
fn half_span(k: &Spec, by: f32) -> f32 {
    (k.long * 0.84 * by).clamp(11.0, 19.0)
}
/// Something on both halves of a prod, at stop `t`: made as if the limb ran off to the right there, with its middle at nought.
fn abeam(b: &mut Bench, runs: &[Vec<Stop>; 2], t: f32, mut f: impl FnMut(&mut Bench, f32, f32)) {
    for (i, r) in runs.iter().enumerate() {
        let n = (t.max(0.0) as usize).min(r.len() - 2);
        let (p, q, x) = (r[n], r[n + 1], t - n as f32);
        let (c, d) = (p.at.lerp(q.at, x), q.at - p.at);
        let (tall, deep) = (p.wide + (q.wide - p.wide) * x, p.deep + (q.deep - p.deep) * x);
        let lean = d.z.atan2(d.x.abs()).to_degrees();
        let (bone, over) = if i == 0 { (Bone::LimbU, 180.0) } else { (Bone::LimbD, 0.0) };
        // turned over for the left one, so that outward is still outward and the target still ahead
        b.on(bone, |b| b.moved(c.into(), |b| b.turned([0.0; 3], [0.0, 0.0, over], |b| b.turned([0.0; 3], [0.0, -lean, 0.0], |b| f(b, tall, deep)))));
    }
}

// ---- tillers

/// One length of ash, thick where the lock is and thin where it is not, with a lath of bone along the top.
pub fn ash_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.3, 9.0], 3.0, 3.2), stop([0.0, -2.3, 4.6], 3.3, 3.7), stop([0.0, -2.3, -1.0], 3.3, 3.6), stop([0.0, -2.0, -7.0], 3.0, 3.0), stop([0.0, -1.8, -13.0], 2.9, 2.5)], l.wood, |_, _| {});
    b.cube([0.0, -0.55, -6.2], [2.6, 0.5, 13.0], BONE).print(F::Top, 0, 1, &["1..1..1..1..1"]);
    b.both(|b| { b.cube([1.75, -2.2, 3.4], [0.5, 2.4, 6.6], l.metal).print(F::R, 0, 0, &["5.....5", ".......", "4..4..4"]); });
    nut(b, 1.0, OX_HORN, l.metal);
    trigger(b, -4.0, 4.4, l.metal, &LOOP, l.dark);
    if k.whim[2] > 0.5 {
        b.gem(1.6, -2.2, -4.6, 1.5, 0.35, l.accent);
    }
    tiller_seat(b, s, Tiller { nose: -13.0, nut: 1.0, tail: [9.0, -2.3, 3.2], hand: [6.9, -3.7], well: [-3.6, -3.8], under: -3.4, top: -0.6, wide: 3.1 });
    apart(b, new);
}

/// Two boards with a gap between them and a good many nails. It lives in a hayloft and nobody has ever seen it.
pub fn poachers_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    for (x, m) in [(0.95, 1.0f32), (-0.95, 1.22)] {
        chain(b, [1.0, 0.0, 0.0], &[stop([x, -2.5, 8.6], 1.4, 3.3), stop([x, -2.6, 1.0], 1.4, 3.6), stop([x, -1.9, -11.8], 1.4, 2.7)], l.wood.toned(m, 1.0), |i, c| { c.print(F::Sides, 1 + i as i32 * 2, 1, &["g...g"]); });
    }
    b.cube([0.0, -1.1, -4.0], [0.9, 0.8, 15.0], l.dark);
    for z in [-9.4, 4.8] {
        b.cube([0.0, -2.2, z], [3.8, 4.4, 1.3], l.metal);
    }
    nut(b, 0.6, l.accent, l.metal);
    trigger(b, -4.2, 3.6, l.dark, if k.whim[1] > 0.5 { &["...2", "...1", "2121"] } else { &["....", "...2", "..12"] }, l.dark);
    tiller_seat(b, s, Tiller { nose: -11.8, nut: 0.6, tail: [8.6, -2.5, 3.2], hand: [6.4, -3.9], well: [-3.4, -4.1], under: -3.5, top: -0.7, wide: 3.4 });
    apart(b, new);
}

/// It was a gatepost. It still has the hinge on it, and there is a field somewhere with the cows out.
pub fn gatepost_tiller(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let post = l.wood.toned(0.95, 0.85);
    b.cube([0.0, -2.5, -1.6], [3.7, 3.7, 20.4], post);
    b.taper([9.4, -2.6, 3.0, 3.0], [8.4, -2.5, 3.6, 3.6], post);
    b.cube([0.0, -0.75, -5.4], [2.0, 0.5, 12.6], l.dark);
    // the hinge: a strap that narrows to a leaf, and the eye it swung on
    b.both(|b| { b.plate(1.92, -1.0, 7.0, &["3333333322222...", "3g33g33g33g22211", "3333333322222..."], l.metal); });
    b.bar([2.2, -2.5], 1.6, 8.6, 6.4, l.metal);
    for z in [-9.8, -3.4] {
        b.cube([0.0, -2.5, z], [4.1, 4.1, 1.0], l.metal);
    }
    nut(b, 0.8, l.accent, l.metal);
    trigger(b, -4.3, 4.0, l.metal, &["...2", "...1", "1212"], l.dark);
    tiller_seat(b, s, Tiller { nose: -11.8, nut: 0.8, tail: [9.2, -2.6, 3.0], hand: [6.8, -4.0], well: [-3.4, -4.4], under: -4.4, top: -0.6, wide: 3.7 });
    s.flank = [2.0, -3.4, -6.6];
    apart(b, new);
}

/// Black steel, cut through in a row of pointed arches like the nave of something. What it saves in weight it had to spare.
pub fn arcade_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -1.35, -2.4], [3.4, 1.6, 21.2], l.metal);
    b.cube([0.0, -4.0, -3.2], [2.7, 3.9, 19.4], l.metal).print(F::Sides, 1, 0, &["d_d33d_d33d_d33d_d", "___32___32___32___", "___22___22___22___", "___11___11___11___"]);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -5.6, 8.2], 3.2, 2.2), stop([0.0, -6.3, 3.4], 3.4, 1.5), stop([0.0, -6.3, -7.0], 3.2, 1.4), stop([0.0, -4.6, -12.6], 3.0, 2.2)], l.dark, |_, _| {});
    b.cube([0.0, -3.6, 7.0], [3.3, 3.6, 3.6], l.dark);
    // a line of silver along both edges of the top, and the groove between them
    b.both(|b| { b.cube([1.45, -0.45, -5.6], [0.6, 0.45, 13.6], l.trim); });
    b.cube([0.0, -0.6, -5.6], [1.7, 0.3, 13.4], l.dark);
    nut(b, 1.6, l.trim, l.dark);
    if k.whim[0] > 0.35 {
        b.gem(1.7, -3.6, 6.8, 1.9, 0.4, l.accent);
    }
    trigger(b, -6.9, 4.6, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -13.0, nut: 1.6, tail: [8.8, -3.0, 5.0], hand: [7.0, -6.2], well: [-3.4, -7.0], under: -7.0, top: -0.55, wide: 3.4 });
    s.flank = [1.75, -1.3, -6.0];
    apart(b, new);
}

/// The shape of a coffin, for a reason he will explain if one asks. Six sides, black, and a small window let into the lid.
pub fn coffin_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.taper([9.0, -2.9, 3.0, 4.0], [3.2, -3.0, 4.0, 5.2], l.metal);
    b.taper([3.2, -3.0, 4.0, 5.2], [-12.8, -2.2, 3.1, 3.2], l.metal).print(F::Sides, 5, 1, &[".d.", "dwd", "dvd"]);
    for (z, w, h) in [(3.2, 4.3, 5.5), (-6.0, 3.8, 4.3)] {
        b.cube([0.0, -2.9 + (3.2 - z) * 0.05, z], [w, h, 0.9], l.dark);
    }
    b.cube([0.0, -0.45, -5.4], [2.3, 0.7, 13.6], l.dark).print(F::Top, 0, 0, &["cddddddddddddc"]);
    nut(b, 1.4, l.trim, l.dark);
    if k.whim[1] > 0.5 {
        b.cube([0.0, -0.1, 6.4], [2.2, 0.6, 4.4], l.wood);
    }
    trigger(b, -5.5, 4.6, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -12.8, nut: 1.4, tail: [9.0, -2.9, 4.0], hand: [7.0, -5.0], well: [-3.0, -5.1], under: -4.2, top: -0.4, wide: 3.5 });
    apart(b, new);
}

/// A steel box with ribs, and a rail on it: from the year they thought crossbows might come back.
pub fn ribbed_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -2.8, 4.2], [3.7, 4.4, 9.4], l.metal).print(F::Sides, 1, 1, &["#.#", "#.#"]);
    b.cube([0.0, -2.0, -6.4], [3.0, 2.8, 12.6], l.metal);
    let n = 4 + (k.whim[0] * 1.99) as i32;
    for i in 0..n {
        b.cube([0.0, -2.1, -2.0 - i as f32 * 9.6 / n as f32], [3.5, 3.4, 0.8], l.dark);
    }
    b.cube([0.0, -4.3, -5.6], [1.6, 1.8, 9.6], l.dark);
    b.both(|b| { b.cube([1.3, -0.35, -5.0], [0.5, 0.6, 12.0], l.trim); });
    nut(b, 1.4, l.trim, l.dark);
    b.gem(1.85, -2.6, 5.6, 2.2, 0.45, l.trim).print(F::Sides, 1, 1, &["w"]);
    trigger(b, -5.0, 4.4, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -12.7, nut: 1.4, tail: [8.9, -2.7, 4.2], hand: [6.8, -4.8], well: [-3.4, -5.2], under: -5.2, top: -0.6, wide: 3.5 });
    apart(b, new);
}

/// A baulk of ship's timber in two bronze bands, with a trough on top that would hold a broomstick.
pub fn whalers_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -2.7, -2.2], [3.8, 3.8, 21.4], l.wood);
    b.cube([0.0, -2.5, 7.0], [3.2, 3.2, 5.0], l.wood);
    for z in [-10.6, -4.6, 3.6] {
        b.cube([0.0, -2.6, z], [4.4, 4.4, 1.8], l.metal).print(F::Sides, 0, 0, &["5.", "..", "..", ".4"]);
    }
    b.both(|b| {
        b.cube([1.45, -0.4, -5.6], [0.9, 1.0, 13.6], l.metal);
        b.cube([1.95, -2.6, 0.2], [0.5, 2.6, 4.8], l.trim).print(F::R, 0, 0, &["4...4", ".....", "4...4"]);
    });
    b.cube([0.0, -0.75, -5.6], [2.2, 0.3, 13.4], l.dark);
    nut(b, 1.4, l.trim, l.dark);
    // a cleat on the left cheek, to make a line fast to
    b.plate(-2.5, -1.6, -5.6, &["3.....3", "2323232", "..1.1.."], l.trim);
    b.cube([-2.2, -2.8, -9.0 + k.whim[0]], [0.7, 0.9, 2.6], l.trim);
    trigger(b, -4.7, 4.9, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -12.9, nut: 1.4, tail: [9.4, -2.5, 3.2], hand: [7.2, -4.1], well: [-7.6, -4.7], under: -4.7, top: -0.7, wide: 3.8 });
    apart(b, new);
}

/// A boat-hook that came up in the world: a pole, and in the middle of it a lock box of green bronze.
pub fn gaff_tiller(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.bar([0.0, -2.1], 2.4, 10.4, -12.6, l.wood);
    b.cube([0.0, -2.3, 2.6], [3.6, 3.8, 8.0], l.metal).print(F::Sides, 0, 0, &["3......4", "........", ".#......", "2......3"]);
    b.cube([0.0, -2.0, -8.0], [3.5, 3.4, 1.4], l.trim);
    b.cube([0.0, -2.0, -11.8], [3.3, 3.2, 1.6], l.metal);
    b.cube([0.0, -0.35, -5.6], [1.9, 0.5, 13.6], l.trim).print(F::Top, 0, 0, &["bababababababa"]);
    nut(b, 1.2, l.accent, l.dark);
    trigger(b, -4.2, 4.4, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -12.6, nut: 1.2, tail: [10.0, -2.1, 3.0], hand: [7.2, -3.9], well: [-3.6, -3.8], under: -3.8, top: -0.4, wide: 3.4 });
    s.flank = [1.8, -3.0, 0.0];
    apart(b, new);
}

/// Off the rail of something larger: a bronze gutter on a pin, and it still turns on the pin.
pub fn swivel_tiller(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    // a gutter of bronze, open above, and banded
    b.cube([0.0, -1.9, -4.6], [3.4, 1.9, 16.2], l.metal);
    b.both(|b| { b.cube([1.5, -0.6, -4.8], [0.9, 1.3, 15.4], l.metal); });
    for z in [-11.8, -6.0, 0.4] {
        b.cube([0.0, -1.5, z], [4.3, 3.1, 1.5], l.trim);
    }
    // the breech is round, and wood behind it
    b.bar([0.0, -2.0], 3.1, 5.4, 2.4, l.metal);
    b.cube([0.0, -2.4, 6.6], [3.0, 3.2, 5.6], l.wood);
    b.cube([0.0, -3.4, 2.8], [2.8, 1.6, 6.0], l.dark);
    // the pin and its fork
    let z = -2.8;
    b.both(|b| { b.cube([2.2, -2.8, z], [0.8, 3.4, 1.8], l.trim).print(F::R, 0, 0, &["#"]); });
    b.cube([0.0, -4.3, z], [5.2, 0.9, 1.8], l.trim);
    b.bar([0.0, -5.6], 1.3, z + 0.7, z - 0.7, l.trim);
    b.cube([0.0, -6.0, z], [1.2, 3.0, 1.2], l.dark);
    nut(b, 1.2, l.accent, l.dark);
    trigger(b, -4.1, 4.8, l.trim, &LOOP, l.dark);
    tiller_seat(b, s, Tiller { nose: -12.5, nut: 1.2, tail: [9.2, -2.4, 3.0], hand: [7.4, -3.7], well: [-7.4, -3.0], under: -2.9, top: -0.75, wide: 3.6 });
    s.flank = [2.0, -1.9, 1.0];
    apart(b, new);
}

/// Walnut as slim as a wrist, with gold scrolls crept up both cheeks. It is for shooting at playing cards.
pub fn salon_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.4, 8.4], 2.6, 2.8), stop([0.0, -2.2, 4.0], 3.0, 3.6), stop([0.0, -1.9, -1.4], 2.8, 2.9), stop([0.0, -1.6, -6.0], 2.6, 2.2), stop([0.0, -1.7, -11.4], 2.6, 2.6)], l.wood, |_, _| {});
    b.cube([0.0, -0.42, -5.4], [1.9, 0.4, 12.6], l.trim);
    let scroll = if k.whim[1] > 0.5 { ["ddddddddddddd", ".............", ".............", "............."] } else { ["ddddddddddddd", "d...........d", "ddddddddddddd", "............."] };
    b.both(|b| { b.plate(1.62, -0.9, 6.8, &scroll, l.trim); });
    b.gem(1.45, -2.0, 4.4, 2.1, 0.4, l.trim).print(F::Sides, 1, 1, &["w"]);
    nut(b, 1.2, l.blade, l.dark);
    b.cube([0.0, -1.6, -11.2], [3.0, 3.0, 1.2], l.trim);
    trigger(b, -3.9, 4.2, l.trim, &["3....2", "3....2", ".3333."], l.trim);
    tiller_seat(b, s, Tiller { nose: -11.8, nut: 1.2, tail: [8.4, -2.4, 2.8], hand: [6.4, -3.7], well: [-3.4, -3.2], under: -2.9, top: -0.4, wide: 2.8 });
    apart(b, new);
}

/// Black, with ivory let into it, and the bolt runs in a barrel with a slot down each side for the string. Very quiet.
pub fn cabinet_tiller(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ebony = l.dark;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.8, 8.6], 2.8, 3.0), stop([0.0, -2.7, 3.6], 3.2, 3.6), stop([0.0, -2.2, -5.0], 3.0, 2.8), stop([0.0, -2.0, -11.8], 2.8, 2.4)], ebony, |i, c| if i > 0 { let v = if k.whim[0] > 0.5 { "d...d...d" } else { "d..d..d" }; c.print(F::Sides, 0, 1, &[v]); });
    // the barrel, in two halves with daylight between them
    b.cube([0.0, -0.75, -5.2], [2.0, 0.5, 12.8], l.metal);
    b.cube([0.0, 0.95, -6.6], [2.0, 0.9, 9.6], l.metal);
    for z in [-11.2, -1.9] {
        b.cube([0.0, 0.1, z], [2.5, 2.4, 0.9], l.trim);
    }
    nut(b, 1.4, l.blade, l.trim);
    b.gem(1.6, -2.6, 5.4, 1.8, 0.4, l.trim);
    trigger(b, -4.4, 4.2, l.trim, &["3....2", "3....2", ".3333."], l.trim);
    tiller_seat(b, s, Tiller { nose: -11.8, nut: 1.4, tail: [8.6, -2.8, 3.0], hand: [6.6, -4.2], well: [-3.4, -3.8], under: -3.3, top: 1.4, wide: 3.0 });
    apart(b, new);
}

/// Eleven keys of a spinet let into the side. If one presses the third from the left it plays, very softly, the wrong note.
pub fn spinet_tiller(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.6, 8.4], 2.6, 2.9), stop([0.0, -2.6, 3.8], 3.0, 3.7), stop([0.0, -2.5, -7.0], 3.0, 3.5), stop([0.0, -2.1, -11.8], 2.6, 2.7)], l.wood, |_, _| {});
    b.both(|b| {
        b.cube([1.55, -2.9, -1.8], [0.5, 1.9, 11.0], crate::coats::verrier::MV_IVORY).print(F::R, 0, 0, &["5g5g55g5g5g", "44444444444"]);
        b.cube([1.6, -1.7, -1.8], [0.5, 0.6, 11.6], l.trim);
        b.cube([1.6, -4.1, -1.8], [0.5, 0.6, 11.6], l.trim);
    });
    b.cube([0.0, -0.75, -5.4], [2.2, 0.5, 12.6], l.trim);
    nut(b, 1.2, l.blade, l.dark);
    b.gem(1.45, -2.5, 6.2, 1.8, 0.4, l.trim);
    trigger(b, -4.2, 4.6, l.trim, &["3....2", "3....2", ".3333."], l.trim);
    tiller_seat(b, s, Tiller { nose: -11.8, nut: 1.2, tail: [8.4, -2.6, 2.9], hand: [6.6, -4.0], well: [-3.0, -4.6], under: -4.0, top: -0.5, wide: 3.0 });
    apart(b, new);
}

// ---- the bow of it

/// Yew, bound to the tiller with cord, over and under and over.
pub fn yew_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.7;
    let shape = [[0.0, 0.0, 0.0, 2.9, 2.6], [0.26, 0.5, 0.1, 2.8, 2.3], [0.52, 1.6, 0.3, 2.5, 2.0], [0.78, 3.2, 0.5, 2.1, 1.7], [1.0, 5.0, 0.8, 1.7, 1.5]];
    let runs = prod(b, s, [z, -0.9], &shape, 4, half_span(k, 1.05), l.wood, BOWSTRING, |_, c| { c.inlay(F::Top, 0, slip(l.wood)); });
    b.cube([0.0, -0.95, z], [s.wide + 1.2, 3.0, 2.7], l.wood);
    let cord = l.wrap.weave(Weave::Wrap);
    b.cube([0.0, -1.5, z + 0.1], [s.wide + 0.5, 4.8, 1.4], cord);
    abeam(b, &runs, 0.06, |b, h, d| { b.cube([0.3, 0.0, 0.0], [1.5, h + 0.5, d + 0.6], cord); });
    abeam(b, &runs, 4.0, |b, h, d| { b.cube([0.3, 0.0, 0.0], [1.4, h + 0.3, d + 0.3], l.dark); });
    apart(b, new);
}

/// Horn and sinew glued up under birch bark, with marks on the bark that somebody could once read.
pub fn bark_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.8;
    let bark = BONE.toned(0.88, 0.9).grain(0.7);
    let shape = [[0.0, 0.0, 0.0, 3.4, 3.2], [0.22, 0.2, 0.1, 3.3, 3.0], [0.5, 1.2, 0.3, 2.9, 2.5], [0.76, 3.0, 0.5, 2.4, 2.0], [0.93, 4.2, 0.7, 2.0, 1.8], [1.0, 4.0, 0.8, 1.7, 1.6]];
    // (as dark as bark goes, and not as black as ink)
    let marks = [["00...", "...00"], ["...0.", ".00.."], [".0...", "...00"]][(k.whim[1] * 2.99) as usize];
    let runs = prod(b, s, [z, -1.0], &shape, 4, half_span(k, 0.92), bark, BOWSTRING, |i, c| if i < 3 { c.print(F::Top, 0, 0, &marks).print(F::Sides, 1 + i as i32 * 2, 1, &["00"]); });
    b.cube([0.0, -1.0, z], [s.wide + 0.9, 3.6, 3.3], bark);
    b.cube([0.0, -1.5, z + 0.2], [s.wide + 0.5, 5.2, 1.5], l.wrap.weave(Weave::Wrap));
    abeam(b, &runs, 4.4, |b, h, d| { b.cube([0.3, 0.0, 0.0], [1.6, h + 0.3, d + 0.3], l.dark); });
    abeam(b, &runs, 2.0, |b, h, d| { b.cube([0.0; 3], [1.0, h + 0.3, d + 0.3], l.wrap); });
    apart(b, new);
}

/// One bar of steel, beaten thin toward the ends. It never tires, and in a frost it may go like glass.
pub fn steel_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.4;
    let shape = [[0.0, 0.0, 0.0, 3.2, 1.5], [0.3, 0.6, 0.1, 3.0, 1.4], [0.6, 2.1, 0.4, 2.6, 1.3], [0.86, 4.0, 0.7, 2.1, 1.2], [0.96, 4.3, 0.8, 1.8, 1.3], [1.0, 3.6, 0.8, 1.6, 1.4]];
    let runs = prod(b, s, [z, -0.95], &shape, 4, half_span(k, 0.95), l.metal, BOWSTRING, |_, _| {});
    b.cube([0.0, -0.95, z], [s.wide + 0.6, 3.3, 1.7], l.dark);
    // the irons that hold it to the wood, and their wedges
    b.both(|b| {
        b.cube([s.wide * 0.5 - 0.1, -1.2, z + 1.6], [0.9, 3.9, 4.0], l.dark);
        b.cube([s.wide * 0.5 + 0.35, -1.0, z + 2.6], [0.5, 1.2, 1.2], l.trim);
    });
    abeam(b, &runs, 4.6, |b, h, d| { b.cube([0.0; 3], [0.8, h + 0.4, d + 0.4], l.trim); });
    apart(b, new);
}

/// A bow of black steel with a smaller one standing inside it, and struts between the two like the ribs of a vault.
pub fn vaulted_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let shape = [[0.0, 0.0, 0.0, 3.4, 1.7], [0.24, 0.2, 0.1, 3.2, 1.6], [0.48, 1.2, 0.3, 2.9, 1.5], [0.72, 3.2, 0.5, 2.5, 1.4], [0.92, 5.6, 0.7, 2.1, 1.3], [1.0, 6.0, 0.8, 1.9, 1.5]];
    let long = half_span(k, 1.0);
    let runs = prod(b, s, [z, -0.95], &shape, 4, long, l.metal, BOWSTRING, |i, c| if i == 2 { c.band(0, 1, l.trim); });
    b.cube([0.0, -0.95, z], [s.wide + 0.6, 3.7, 2.1], l.dark);
    // the inner one, and its struts
    for (i, r) in runs.iter().enumerate() {
        let m = if i == 0 { -1.0f32 } else { 1.0 };
        let inner = [(0.0, 3.6), (0.22, 3.4), (0.42, 3.6), (0.62, 4.2)].map(|(t, d): (f32, f32)| stop([m * (s.wide * 0.5 + 0.2 + t * long), -0.8 + t * 0.6, z + d], 1.3, 0.9));
        b.on(if i == 0 { Bone::LimbU } else { Bone::LimbD }, |b| {
            chain(b, [0.0, m, 0.0], &inner, l.dark, |_, _| {});
            for (n, q) in inner.iter().enumerate().skip(1) {
                let to = r[n].at.lerp(r[n + 1].at, 0.25);
                b.rod(q.at.into(), [to.x, to.y, to.z], 0.8, false, l.dark);
            }
        });
    }
    b.both(|b| { b.cube([s.wide * 0.5, -1.2, z + 2.0], [0.9, 3.6, 4.6], l.dark).print(F::R, 1, 1, &["c", ".", "c"]); });
    abeam(b, &runs, 4.5, |b, h, d| { b.cube([0.0; 3], [1.0, h + 0.4, d + 0.4], l.trim); });
    abeam(b, &runs, 5.0, |b, h, _| { b.cube_r([0.5, 0.0, 0.0], [1.5, h * 0.7, 1.5], [0.0, 45.0, 0.0], l.trim); });
    apart(b, new);
}

/// Two bows, one above the other, and the string between them. It takes two men, or one man and a windlass.
pub fn double_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.3;
    let shape = [[0.0, 0.0, 0.0, 1.9, 1.7], [0.3, 0.5, 0.0, 1.8, 1.6], [0.6, 2.0, 0.0, 1.7, 1.4], [0.88, 4.4, 0.0, 1.6, 1.3], [1.0, 5.2, 0.0, 1.5, 1.3]];
    let long = half_span(k, 0.94);
    let up = 1.7;
    let runs = prod(b, s, [z, up], &shape, 4, long, l.metal, BOWSTRING, |i, c| if i == 2 { c.band(1, 1, l.trim); });
    for (i, r) in runs.iter().enumerate() {
        let m = if i == 0 { -1.0f32 } else { 1.0 };
        let low: Vec<Stop> = r.iter().map(|q| Stop { at: q.at - Vec3::Y * (up * 2.0 + 0.4), ..*q }).collect();
        b.on(if i == 0 { Bone::LimbU } else { Bone::LimbD }, |b| {
            chain(b, [0.0, m, 0.0], &low, l.metal, |j, c| if j == 2 { c.band(1, 1, l.trim); });
            // the shackle that ties the two of them together
            let e = r[4].at;
            b.cube([e.x, -0.2, e.z], [1.0, 5.6, 1.7], l.dark);
        });
    }
    b.both(|b| { b.cube([s.wide * 0.5 + 0.05, -0.3, z + 0.6], [1.0, 6.2, 3.0], l.dark).print(F::R, 1, 0, &["c", ".", ".", ".", ".", "c"]); });
    b.cube([0.0, -3.0, z + 0.4], [s.wide + 0.2, 1.4, 2.4], l.dark);
    b.cube([0.0, 2.5, z + 0.2], [s.wide + 0.3, 1.0, 2.2], l.dark);
    apart(b, new);
}

/// The jaw of something that sank a boat first. It gives like nothing else does.
pub fn jawbone_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.8;
    let bone = WHALE_IVORY;
    let shape = [[0.0, 0.0, 0.0, 3.6, 2.9], [0.2, -0.5, 0.0, 3.7, 2.7], [0.46, 0.5, 0.2, 3.2, 2.2], [0.72, 2.8, 0.5, 2.6, 1.8], [0.92, 5.2, 0.8, 2.0, 1.5], [1.0, 5.8, 0.9, 1.7, 1.4]];
    let runs = prod(b, s, [z, -1.0], &shape, 4, half_span(k, 1.0), bone, l.wrap, |i, c| match i {
        1 => { c.print(F::Top, 1, 1, &["g.g.g"]); }
        // (the ends of it are painted like the rest of the boat)
        3.. => { c.inlay(F::All, 0, l.metal); }
        _ => {}
    });
    b.cube([0.0, -1.0, z], [s.wide + 0.8, 3.8, 3.0], bone);
    let rope = l.wrap;
    for t in [0.12, 2.6] {
        abeam(b, &runs, t, |b, h, d| { b.cube([0.2, 0.0, 0.0], [1.8, h + 0.5, d + 0.5], rope); });
    }
    b.both(|b| { b.cube([s.wide * 0.5, -1.2, z + 1.8], [0.9, 2.6, 3.8], l.metal); });
    abeam(b, &runs, 4.7, |b, h, d| { b.cube([0.0; 3], [1.0, h + 0.4, d + 0.4], l.trim); });
    apart(b, new);
}

/// It was an anchor, off a small boat. The flukes are where the string goes.
pub fn anchor_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let shape = [[0.0, 0.0, 0.0, 2.6, 2.4], [0.24, 0.3, 0.0, 2.5, 2.2], [0.5, 1.5, 0.2, 2.3, 2.0], [0.75, 3.5, 0.5, 2.0, 1.8], [0.93, 5.6, 0.7, 1.8, 1.6], [1.0, 6.4, 0.8, 1.6, 1.4]];
    let runs = prod(b, s, [z, -1.0], &shape, 4, half_span(k, 0.95), l.metal, l.wrap, |_, _| {});
    b.cube([0.0, -1.0, z], [s.wide + 0.9, 3.2, 2.8], l.metal);
    abeam(b, &runs, 4.5, |b, h, _| {
        // the flukes, broad as a hand and thin as a plate
        b.plate_at([-1.6, h * 0.5 + 0.1, -2.8], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], &["...4..", "..343.", ".23343", "223343", ".2233.", "..12.."], l.metal);
        b.cube([0.6, 0.0, 0.0], [0.8, h + 0.4, 2.0], l.dark);
    });
    // the ring that it hung by
    b.plate(0.0, 1.0, z - 1.2, &[".23.", "1..3", "1..2", ".12."], l.trim);
    b.both(|b| { b.cube([s.wide * 0.5, -1.2, z + 1.8], [0.9, 2.8, 3.6], l.trim).print(F::R, 1, 1, &["#"]); });
    apart(b, new);
}

/// Leaves of green bronze, laid one on another and pinned: made by somebody who mended pumps.
pub fn bronze_leaves(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 2.4;
    let shape = [[0.0, 0.0, 0.0, 3.0, 1.0], [0.3, 0.6, 0.1, 2.9, 1.0], [0.58, 2.0, 0.3, 2.7, 1.0], [0.84, 4.0, 0.6, 2.4, 1.0], [1.0, 5.0, 0.8, 2.0, 1.2]];
    let runs = prod(b, s, [z, -0.95], &shape, 4, half_span(k, 0.98), l.metal, l.wrap, |_, _| {});
    for (j, n) in [(1, 3usize), (2, 2)] {
        for (i, r) in runs.iter().enumerate() {
            let m = if i == 0 { -1.0f32 } else { 1.0 };
            let v: Vec<Stop> = r[..=n].iter().map(|q| Stop { at: q.at - Vec3::Z * 1.02 * j as f32, wide: q.wide + 0.14 * j as f32, deep: 1.0 }).collect();
            b.on(if i == 0 { Bone::LimbU } else { Bone::LimbD }, |b| chain(b, [0.0, m, 0.0], &v, if j == 1 { l.trim } else { l.metal }, |_, _| {}));
        }
    }
    b.cube([0.0, -0.95, z - 1.0], [s.wide + 0.6, 3.6, 3.6], l.dark);
    abeam(b, &runs, 1.5, |b, h, _| { b.cube([0.0, 0.0, -0.7], [1.0, h + 0.7, 3.2], l.trim); });
    abeam(b, &runs, 2.6, |b, h, _| { b.cube([0.0, 0.0, -0.4], [0.9, h + 0.6, 2.2], l.trim); });
    apart(b, new);
}

/// Blued, gilt at both ends, and no thicker than a cane. One would not think it could hurt anybody.
pub fn gilt_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let shape = [[0.0, 0.0, 0.0, 2.2, 1.4], [0.24, 0.9, 0.1, 2.2, 1.3], [0.5, 3.0, 0.3, 2.0, 1.2], [0.74, 4.7, 0.5, 1.8, 1.1], [0.9, 4.6, 0.6, 1.6, 1.1], [1.0, 3.2, 0.7, 1.4, 1.1]];
    let runs = prod(b, s, [z, -0.8], &shape, 4, half_span(k, 0.8), l.metal, BOWSTRING.toned(1.05, 0.7), |i, c| if i == 4 { c.inlay(F::All, 0, l.trim); } else if i == 0 { c.band(2, 1, l.trim); });
    b.cube([0.0, -0.8, z], [s.wide + 0.5, 2.6, 1.7], l.trim);
    abeam(b, &runs, 5.0, |b, _, _| {
        b.cube_r([0.6, 0.0, -0.4], [1.5, 1.5, 1.5], [45.0, 0.0, 45.0], l.trim);
    });
    abeam(b, &runs, 4.0, |b, h, d| { b.cube([0.0; 3], [0.8, h + 0.4, d + 0.4], l.trim); });
    apart(b, new);
}

/// Two swans with their necks bent back, and the string between their beaks.
pub fn swan_prod(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let shape = [[0.0, 0.0, 0.0, 3.0, 1.9], [0.18, -0.9, 0.0, 3.0, 1.9], [0.4, -0.2, 0.2, 2.6, 1.6], [0.62, 2.0, 0.4, 2.1, 1.4], [0.82, 4.0, 0.6, 1.7, 1.3], [0.95, 3.6, 0.7, 1.7, 1.6], [1.0, 2.6, 0.7, 1.6, 1.5]];
    let runs = prod(b, s, [z, -0.8], &shape, 4, half_span(k, 0.86), l.blade, BOWSTRING.toned(1.05, 0.7), |_, _| {});
    b.cube([0.0, -0.8, z - 0.1], [s.wide + 0.5, 3.2, 2.1], l.trim);
    abeam(b, &runs, 6.0, |b, _, _| {
        b.cube([0.3, 0.0, -0.5], [1.7, 1.8, 1.9], l.blade).print(F::Sides, 0, 0, &["#"]);
        b.cube([0.6, 0.0, -1.9], [0.8, 0.8, 1.6], l.trim);
    });
    // the wings, folded back along the tiller
    b.both(|b| { b.plate(s.wide * 0.5 + 0.55, 0.9, z + 7.4, &["55.....", "4444...", "333333.", "...2222"], l.blade); });
    apart(b, new);
}

// ---- the very front

/// Where the tiller ends, and how high the middle of it is there.
fn prow(s: &Seat) -> [f32; 2] {
    [s.nose, s.chin[1].max(-4.4) * 0.5 - 0.3]
}

/// A ring to put a boot in, while one leans on the string with everything one has.
pub fn iron_stirrup(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    let out = 5.0 + k.whim[0] * 1.4;
    b.cube([0.0, y, z - 0.2], [3.0, 1.8, 1.4], l.dark);
    let ring = [[-1.3, -0.4], [-2.9, -1.8], [-2.8, 1.4 - out], [-1.3, -out], [1.3, -out], [2.8, 1.4 - out], [2.9, -1.8], [1.3, -0.4]];
    chain(b, [0.0, 1.0, 0.0], &ring.map(|p| stop([p[0], y, z + p[1]], 1.3, 0.8)), l.metal, |_, _| {});
    s.nose = z - out;
    apart(b, new);
}

/// The same, but it comes to a point, as everything does with him.
pub fn lancet_stirrup(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    let out = 6.4 + k.whim[0] * 1.6;
    b.cube([0.0, y, z - 0.2], [3.4, 2.4, 1.6], l.dark).print(F::Front, 1, 0, &["cc"]);
    b.both(|b| {
        chain(b, [0.0, 1.0, 0.0], &[stop([1.2, y, z - 0.4], 1.5, 0.9), stop([2.9, y, z - 2.0], 1.5, 0.9), stop([2.6, y, z - out + 2.6], 1.4, 0.9), stop([0.15, y, z - out], 1.3, 0.9)], l.metal, |i, c| if i == 1 { c.band(1, 1, l.trim); });
    });
    b.cube_r([0.0, y, z - out - 0.3], [1.5, 1.6, 1.5], [0.0, 45.0, 0.0], l.trim);
    s.nose = z - out;
    apart(b, new);
}

/// A becket of tarred rope. A wet boot does not slip out of it.
pub fn rope_becket(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    let (out, rope) = (5.2 + k.whim[1], l.wrap);
    let ring = [[-1.6, 0.6], [-2.6, -1.8], [-2.3, 1.6 - out], [-1.0, -out], [1.0, -out], [2.3, 1.6 - out], [2.6, -1.8], [1.6, 0.6]];
    chain(b, [0.0, 1.0, 0.0], &ring.map(|p| stop([p[0], y - 0.2, z + p[1]], 1.1, 1.0)), rope, |_, _| {});
    b.cube([0.0, y - 0.2, z - out], [2.2, 1.5, 1.4], l.dark);
    b.cube([0.0, y, z + 0.5], [s.wide + 0.4, 1.4, 1.6], rope);
    s.nose = z - out;
    apart(b, new);
}

/// A hoop for the point to lie in, so that a long iron does not wander about.
pub fn harpoon_hoop(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose;
    b.cube([0.0, -2.2, z - 1.0], [2.0, 2.4, 2.8], l.metal);
    b.both(|b| { chain(b, [0.0, 0.0, 1.0], &[stop([0.4, -1.7, z - 1.4], 1.4, 0.9), stop([1.9, -0.9, z - 1.4], 1.4, 0.9), stop([1.9, 0.9, z - 1.4], 1.4, 0.9), stop([0.8, 2.0, z - 1.4], 1.4, 0.9)], l.trim, |_, _| {}); });
    b.cube([0.0, -2.2, z - 2.8], [1.2, 1.2, 1.4], l.dark);
    s.nose = z - 3.4;
    apart(b, new);
}

/// Two tusks of iron, for when they keep coming.
pub fn boar_tusks(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    b.cube([0.0, y, z - 0.6], [3.2, 2.2, 2.0], l.dark).print(F::Sides, 0, 0, &["4."]);
    let long = 8 + (k.whim[0] * 3.0) as usize;
    let row = ["22344455431", "11223332210"].map(|r| &r[..long.min(11)]);
    b.both(|b| { b.plate(1.2, y + 1.0, z - 1.0, &row, l.blade); });
    b.at.edge = Some([[0.0, y, z - 1.0].into(), [0.0, y, z - 1.0 - long as f32].into()]);
    s.nose = z - 1.8;
    apart(b, new);
}

/// Something with wings that sits on the end of it, and has its mouth open. When it rains, that is where the water comes out.
pub fn gargoyle(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    b.cube([0.0, y, z - 0.4], [3.2, 2.8, 2.0], l.metal);
    b.cube([0.0, y - 0.3, z - 2.2], [2.4, 2.4, 2.2], l.metal);
    b.cube([0.0, y + 0.6, z - 3.8], [2.6, 2.0, 2.2], l.metal).print(F::Sides, 0, 0, &[".#"]);
    b.cube([0.0, y + 0.8, z - 5.4], [1.7, 1.0, 1.4], l.trim);
    b.cube([0.0, y - 0.7, z - 5.0], [1.6, 0.6, 1.8], l.dark);
    b.both(|b| {
        b.plate(0.9, y + 3.6, z - 2.4, &["34.", ".34", "..3"], l.trim);
        b.plate(1.9, y + 3.8, z + 3.6, &["3......", "33.....", "2332...", ".23332.", ".2.2333", "...2.23"], l.metal);
        b.plate(0.6, y - 1.0, z - 3.6, &["323", "3.3"], l.dark);
    });
    s.nose = z - 5.6;
    apart(b, new);
}

/// A scallop shell in gilt bronze. It opens, and there is nothing in it but a very small mirror.
pub fn gilt_shell(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    b.cube([0.0, y, z - 0.5], [2.4, 2.4, 1.4], l.trim);
    b.both(|b| b.turned([0.8, y, z - 0.8], [0.0, -18.0, 0.0], |b| { b.plate(0.8, y + 3.5, z - 0.6, &["....4", "..344", ".2222", "24444", ".2222", "..344", "....4"], l.trim); }));
    b.cube_r([0.0, y, z - 1.6], [1.6, 1.5, 1.5], [45.0, 0.0, 0.0], l.accent);
    s.nose = z - 2.4;
    apart(b, new);
}

/// A lily in gold, as on the gates. It is quite sharp.
pub fn gilt_lily(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    b.cube([0.0, y, z - 0.5], [2.4, 2.2, 1.6], l.trim);
    b.plate(0.0, y + 3.0, z - 1.0, &[".444...", "4..44..", "..3333.", "4444444", "..3333.", "4..44.."], l.trim);
    b.plate_at([-2.5, y, z - 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &[".44..", "..33.", "44444", "..33.", ".44.."], l.trim);
    b.at.edge = Some([[0.0, y, z - 1.0].into(), [0.0, y, z - 8.0].into()]);
    s.nose = z - 4.0;
    apart(b, new);
}

/// A comedian's mask, smiling. The other one, that is not, was sent to a cousin.
pub fn smiling_mask(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = prow(s);
    let (face, silk) = (if k.whim[1] > 0.5 { crate::coats::verrier::MV_CHINA } else { l.trim }, crate::coats::verrier::silk(&l));
    b.cube([0.0, y, z - 0.6], [2.2, 2.2, 1.6], l.trim);
    b.cube([0.0, y - 0.2, z - 1.8], [4.6, 5.0, 1.0], face).print(F::Front, 0, 0, &["44444", "##4##", "44444", "#444#", "4###4"]);
    b.cube([0.0, y + 0.2, z - 2.6], [0.8, 1.2, 0.8], face);
    // and its ribbons
    b.both(|b| { b.plate(2.4, y + 1.4, z + 2.6, &["...3", "..32", ".33.", "32..", "3..."], silk); });
    s.nose = z - 3.0;
    apart(b, new);
}

// ---- butts

/// The middle of the butt plate: what is laid against the shoulder, or the cheek.
fn shoulder(b: &mut Bench, at: P3) {
    b.at.butt = Some(b.spot(at));
}

/// Ash, broad enough to split kindling on, with a horseshoe for a butt plate.
pub fn kindling_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = 9.5 + k.whim[1] * 2.0;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.4], 2.9, h - 0.2), stop([0.0, y - 0.7, z + long * 0.45], 3.0, h + 0.6), stop([0.0, y - 1.7, z + long], 3.2, 6.6)], l.wood, |_, _| {});
    b.cube([0.0, y - 1.7, z + long + 0.3], [3.6, 7.0, 0.9], l.metal).draw(F::Back, |t, _| for v in 0..t.h { for u in 0..t.w { let (rim, foot) = (u == 0 || u == t.w - 1, v >= t.h - 2); let c = if !rim && !foot { l.wood.at(3 - v % 2) } else if rim && v % 2 == 1 && !foot { l.dark.at(0) } else { continue }; t.put(u, v, c) } });
    if k.whim[0] > 0.45 {
        // it split all the same
        b.cube([0.0, y - 1.0, z + long * 0.6], [3.5, 6.2, 1.1], l.wrap.weave(Weave::Wrap));
    }
    shoulder(b, [0.0, y - 1.4, z + long + 0.8]);
    apart(b, new);
}

/// The branch had that bend in it already. It was why he took it.
pub fn crooked_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let dip = 2.2 + k.whim[0];
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.4], 2.8, h - 0.2), stop([0.0, y - dip, z + 4.4], 2.5, 2.9), stop([0.0, y - dip - 0.9, z + 7.4], 2.6, 3.2), stop([0.0, y - dip + 0.3, z + 10.6], 3.0, 5.4)], l.wood, |_, _| {});
    b.cube([0.0, y - dip + 0.3, z + 11.0], [3.3, 5.9, 0.9], l.dark);
    shoulder(b, [0.0, y - dip + 0.8, z + 11.5]);
    apart(b, new);
}

/// The plate or the pad that is set to the shoulder, finished as whoever carries it will see it: a screw above, a screw
/// below, and a seam between them.
fn chapel_heel(c: Cut, l: Look, seam: bool) {
    c.draw(F::Back, |t, _| {
        let (m, n) = (t.w / 2, t.h);
        if n < 4 { return }
        if seam { (2..n - 2).for_each(|v| t.lift(m, v, -2)) }
        for v in [1, n - 2] { t.put(m, v, l.trim.at(4)) }
    });
}

/// Hardly there at all: a frame of black steel with two arches in it, and a pad of leather where it touches one.
pub fn arcade_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    b.taper([z + 11.0, y - 1.6, 2.6, 8.0], [z - 0.4, y, 2.9, h], l.metal).draw(F::Sides, |t, _| {
        // the back is the left of the painting: two pointed openings, the taller one behind
        for (u, w, top, foot) in [(1, 3, 1, 6), (6, 3, 2, 5)] {
            for x in 0..w {
                for v in top + (x != 1) as i32..=foot.min(t.h - 2) {
                    t.put(u + x, v, crate::paint::HOLE);
                }
            }
        }
    });
    b.cube([0.0, y - 1.6, z + 11.3], [3.2, 8.4, 1.1], l.dark);
    chapel_heel(b.cube([0.0, y - 1.6, z + 12.1], [2.9, 7.2, 1.0], l.wrap.weave(Weave::Plain)), l, true);
    if k.whim[2] > 0.4 {
        b.cube([0.0, y + 2.1, z + 6.6], [2.6, 1.2, 5.2], l.wrap);
    }
    shoulder(b, [0.0, y - 1.2, z + 12.6]);
    apart(b, new);
}

/// Solid, black, and as heavy as it looks. It balances the other end, and it has been used by itself.
pub fn vault_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    b.taper([z + 10.4, y - 1.7, 3.2, 7.6], [z - 0.4, y, 3.0, h - 0.3], l.wood);
    b.taper([z + 7.6, y - 1.2, 3.7, 6.9], [z + 2.4, y - 0.4, 3.6, h + 0.9], l.metal);
    chapel_heel(b.cube([0.0, y - 1.7, z + 10.8], [3.7, 8.2, 1.2], l.dark), l, false);
    if k.whim[1] > 0.5 {
        b.gem(1.85, y - 1.0, z + 5.0, 2.4, 0.4, l.accent);
    }
    shoulder(b, [0.0, y - 1.3, z + 11.5]);
    apart(b, new);
}

/// One straight beam, and an arch flung out from under it to hold up the end: exactly as much as is needed, and it has stood for a while.
pub fn buttress_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = 10.2 + k.whim[1];
    b.cube([0.0, y, z + 0.6], [3.2, h + 0.4, 2.0], l.dark);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.6, z + 1.0], 2.6, 1.9), stop([0.0, y + 0.4, z + long], 2.6, 1.8)], l.metal, |_, c| { c.band(6, 1, l.trim); });
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 1.0, z + 1.0], 2.2, 1.5), stop([0.0, y - 1.4, z + 4.0], 2.1, 1.3), stop([0.0, y - 2.8, z + 7.0], 2.1, 1.3), stop([0.0, y - 5.4, z + long], 2.3, 1.6)], l.metal, |_, _| {});
    b.cube([0.0, y - 0.9, z + 6.4], [1.0, 2.6, 0.9], l.dark);
    b.cube([0.0, y - 2.2, z + long + 0.3], [3.0, 8.2, 1.2], l.dark);
    chapel_heel(b.cube([0.0, y - 2.2, z + long + 1.1], [2.7, 7.2, 0.8], l.wrap.weave(Weave::Plain)), l, true);
    for d in [1.9, -6.3] {
        b.cube_r([0.0, y + d, z + long + 0.3], [1.6, 1.4, 1.4], [45.0, 0.0, 0.0], l.trim);
    }
    shoulder(b, [0.0, y - 1.8, z + long + 1.5]);
    apart(b, new);
}

/// The blade of an oar. It floats, which is more than the rest of it does.
pub fn oar_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let paint = [l.accent, l.metal, l.trim][(k.whim[2] * 2.99) as usize];
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.4], 2.6, h - 0.3), stop([0.0, y - 0.5, z + 3.6], 2.1, 2.7), stop([0.0, y - 1.0, z + 6.4], 1.8, 5.8), stop([0.0, y - 1.3, z + 12.0], 1.6, 6.8)], l.wood, |i, c| if i == 2 { c.band(0, 2, paint); });
    b.cube([0.0, y - 1.3, z + 12.2], [2.0, 7.2, 0.8], l.trim);
    b.cube([0.0, y - 0.3, z + 3.4], [2.7, 3.4, 1.6], l.wrap);
    shoulder(b, [0.0, y - 1.0, z + 12.7]);
    apart(b, new);
}

/// Three staves off a barrel, hooped. It still smells of what was in it.
pub fn stave_butt(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    for (i, d) in [0.0f32, 1.0, 2.0].into_iter().enumerate() {
        let (a, w) = (y + h * 0.5 - 0.7 - d * (h / 3.0), 3.0 - d * 0.12);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, a, z - 0.4], w, h / 3.0), stop([0.0, a - 0.9 - d * 0.7, z + 5.4], w + 0.2, 1.9), stop([0.0, a - 0.3 - d * 1.2, z + 11.0], w, 2.1)], l.wood.toned(1.1 - 0.12 * i as f32, 1.0), |_, _| {});
    }
    b.cube_r([0.0, y - 1.5, z + 4.6], [3.7, h + 2.4, 1.2], [-6.0, 0.0, 0.0], l.metal);
    b.cube([0.0, y - 1.6, z + 9.6], [3.7, h + 4.0, 1.2], l.metal);
    b.cube([0.0, y - 1.6, z + 11.2], [2.8, h + 3.0, 0.7], l.wood).draw(F::Back, |t, _| { let (w, h) = (t.w, t.h); t.print(&l, 0, 0, &["hhh"]); t.print(&l, 0, h - 1, &["hhh"]); t.put(w / 2, h / 2, crate::paint::VOID); });
    shoulder(b, [0.0, y - 1.2, z + 11.7]);
    apart(b, new);
}

/// Curled under at the end like the neck of a violin, and gilt where the curl is.
pub fn violin_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.4], 2.5, h - 0.1), stop([0.0, y - 1.2, z + 3.6], 2.3, 2.5), stop([0.0, y - 1.7, z + 7.0], 2.4, 3.4), stop([0.0, y - 1.2, z + 10.0], 2.6, 4.8)], l.wood, |_, _| {});
    b.cube([0.0, y - 1.2, z + 10.2], [3.0, 5.2, 0.8], l.trim).print(F::Back, 1, 1, &["#", ".", "#"]);
    // the curl
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 3.4, z + 10.0], 1.9, 1.5), stop([0.0, y - 5.0, z + 8.8], 1.8, 1.4), stop([0.0, y - 4.9, z + 7.0], 1.7, 1.3), stop([0.0, y - 3.8, z + 6.8], 1.6, 1.1)], l.trim, |_, _| {});
    if k.whim[0] > 0.5 {
        b.gem(1.25, y - 1.4, z + 4.8, 1.4, 0.3, l.accent);
    }
    shoulder(b, [0.0, y - 0.8, z + 10.7]);
    apart(b, new);
}

/// Carved by somebody who had seen a shell once, and been told about the rest of the sea.
pub fn carved_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = 9.8 + k.whim[1];
    b.taper([z + long, y - 1.5, 2.9, 7.4], [z - 0.4, y, 2.5, h - 0.1], l.wood).draw(F::Sides, |t, _| for u in 0..t.w * 3 / 5 { for v in 0..t.h { t.own(u, v, if v % 2 == 1 { 1 } else if v < t.h / 2 { 4 } else { 3 }) } });
    b.cube([0.0, y - 0.6, z + long * 0.62], [3.0, 4.6, 0.9], l.trim);
    b.cube([0.0, y - 1.5, z + long + 0.3], [3.3, 7.9, 0.9], l.trim).print(F::Back, 1, 1, &["#", ".", ".", ".", ".", "#"]);
    shoulder(b, [0.0, y - 1.2, z + long + 0.8]);
    apart(b, new);
}

/// A cushion of buttoned silk on a gilt stem. The bruise will be the same.
pub fn cushioned_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, _] = s.tail;
    let silk = if k.whim[1] < 0.75 { crate::coats::verrier::silk(&l) } else { crate::coats::verrier::MV_VELVET };
    b.bar([0.0, y], 1.7, z + 1.0, z - 0.8, l.trim);
    b.bar([0.0, y - 0.2], 1.2, z + 8.6, z + 0.6, l.trim);
    b.rod([0.0, y - 0.8, z + 1.2], [0.0, y - 4.6, z + 8.4], 1.0, false, l.trim);
    b.cube([0.0, y - 2.2, z + 8.8], [2.8, 7.4, 1.0], l.wood);
    b.cube([0.0, y - 2.2, z + 10.0], [2.6, 6.8, 1.8], silk).print(F::Back, 1, 1, &["d", ".", ".", "d", ".", "."]).print(F::Sides, 0, 1, &["-", ".", "-", ".", "-"]);
    shoulder(b, [0.0, y - 1.8, z + 10.9]);
    apart(b, new);
}

// ---- what the hand closes on

/// A peg, whittled to somebody's hand.
pub fn peg_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 14.0 + k.whim[1] * 6.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.6, z], 2.7, 3.4), stop([0.0, y - 3.2, z + 0.2], 2.9, 3.7), stop([0.0, y - 7.4, z], 2.7, 3.2)], l.wood, |_, _| {});
        b.cube([0.0, y - 7.7, z], [3.1, 0.9, 3.7], l.dark);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// The handle of a spade, the whole of it, with room inside for a mitten.
pub fn spade_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 12.0 + k.whim[1] * 5.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [2.6, 7.4, 3.0], l.wood);
        b.cube([0.0, y - 7.2, z - 1.6], [2.3, 1.6, 6.4], l.wood);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 7.0, z - 4.4], 1.6, 1.4), stop([0.0, y - 4.6, z - 5.2], 1.4, 1.2), stop([0.0, y - 2.4, z - 4.6], 1.4, 1.2)], l.metal, |_, _| {});
        b.cube([0.0, y - 7.2, z + 1.4], [2.6, 1.0, 0.9], l.metal);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Hay rope, and what is under the hay rope is nobody's business.
pub fn hayrope_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 16.0 + k.whim[1] * 6.0);
    let rope = CORD.toned(0.95, 1.05);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [2.6, 8.4, 3.2], l.wood);
        for i in 0..5 {
            b.cube([0.0, y - 0.9 - i as f32 * 1.35, z], [3.1 + (i % 2) as f32 * 0.25, 1.3, 3.7 + (i % 2) as f32 * 0.2], rope.toned(1.0 - 0.1 * (i % 2) as f32, 1.0));
        }
        b.plate(1.7, y - 5.6, z + 1.0, &["2.", ".3", "2.", ".2"], rope);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Leather over steel, a strap up the back, and a spike at the foot that is not strictly necessary.
pub fn studded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-18.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [3.1, 8.0, 4.0], l.wrap.weave(Weave::Plain)).print(F::Sides, 0, 0, &["....", ".cc.", "....", ".cc.", "....", ".cc."]);
        b.cube([0.0, y - 7.8, z], [3.6, 1.3, 4.5], l.dark);
        if k.whim[0] > 0.5 {
            b.cube_r([0.0, y - 8.7, z], [1.7, 1.7, 1.7], [45.0, 0.0, 0.0], l.trim);
        }
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = 18.0;
    apart(b, new);
}

/// The hilt of a sword that lost its blade in the year of the long winter: leather, wire, a cross, and something heavy at the end.
pub fn hilted_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 14.0 + k.whim[2] * 5.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [2.6, 7.4, 3.2], l.wrap).draw(F::Round, |t, _| if t.h > 5 { for v in [2, t.h - 2] { for u in 0..t.w { t.put(u, v, l.trim.at(3)) } } });
        // the cross, one arm forward and one back
        b.cube([0.0, y - 0.1, z], [2.9, 1.2, 8.4], l.dark);
        for m in [4.2, -4.2] {
            b.cube_r([0.0, y - 0.1, z + m], [1.6, 1.6, 1.6], [45.0, 0.0, 0.0], l.trim);
        }
        b.cube_r([0.0, y - 8.0, z], [2.6, 2.7, 2.7], [45.0, 0.0, 0.0], l.metal).inlay(F::Sides, 1, l.accent);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Two slabs of black oak on an iron tang, stepped for the fingers, and three rivets.
pub fn slab_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 17.0 + k.whim[2] * 4.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.6, z], [1.6, 8.6, 4.4], l.dark);
        b.both(|b| { b.cube([1.1, y - 3.6, z + 0.2], [0.9, 8.0, 3.6], l.wood).print(F::R, 1, 1, &[".c", "..", "..", "c.", "..", "..", ".c"]); });
        for h in [-1.4, -3.4, -5.4] {
            b.cube([0.0, y + h, z - 2.2], [2.4, 0.9, 0.9], l.dark);
        }
        b.cube([0.0, y - 8.0, z], [3.3, 1.0, 4.8], l.trim);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Off the fife-rail: a belaying pin, turned round and with a hole bored through it for a string.
pub fn pin_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-15.0, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.8, z], 2.6, 2.9), stop([0.0, y - 1.4, z], 2.9, 3.3), stop([0.0, y - 5.0, z], 3.1, 3.6), stop([0.0, y - 7.6, z], 2.4, 2.6), stop([0.0, y - 8.8, z], 2.9, 3.2)], l.wood, |_, _| {});
        b.cube([0.0, y - 0.6, z], [3.4, 1.0, 3.8], l.trim);
        if k.whim[2] > 0.35 {
            b.cube([0.0, y - 3.9, z], [3.4, 3.2, 3.9], l.wrap.weave(Weave::Flute));
        }
        b.plate(0.0, y - 8.2, z + 2.4, &["22", ".3", "32"], l.wrap);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = 15.0;
    apart(b, new);
}

/// Shark, dried on the wood, and nailed. Nobody's hand slips on it twice.
pub fn shagreen_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 16.0 + k.whim[2] * 5.0);
    let skin = l.wrap.weave(Weave::Plain);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.8, z], 2.7, 3.4), stop([0.0, y - 3.4, z], 3.0, 3.8), stop([0.0, y - 7.2, z + 0.4], 2.7, 3.9)], skin, |_, c| {
            // the grains of it, in rows, two steps lighter than the skin
            c.draw(F::All, |t, _| for v in (1..t.h - 1).step_by(2) { for u in (1..t.w - 1).step_by(2) { t.lift(u, v, 2) } });
        });
        b.cube([0.0, y - 7.5, z + 0.4], [3.2, 1.3, 4.4], l.trim);
        b.plate(0.0, y - 8.1, z + 1.4, &["3..3", ".33."], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// With the shell of a cutlass in front of the knuckles, dented by at least two other cutlasses.
pub fn cutlass_grip(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-14.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.4, z], [2.7, 7.6, 3.3], l.wrap.weave(Weave::Flute));
        b.cube([0.0, y - 7.4, z], [3.2, 1.2, 3.9], l.trim);
        // the shell: three broad strips bent round the hand
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.2, z - 1.4], 3.4, 0.8), stop([0.0, y - 0.8, z - 4.6], 4.6, 0.8), stop([0.0, y - 4.2, z - 5.4], 4.4, 0.8), stop([0.0, y - 7.0, z - 4.0], 3.0, 0.8), stop([0.0, y - 7.6, z - 1.6], 2.0, 0.8)], l.metal, |i, c| if i == 1 { c.print(F::Top, 1, 1, &[".#."]).print(F::Under, 1, 1, &[".#."]); });
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = 14.0;
    apart(b, new);
}

/// Slender, with a waist, and a cap of gold like the heel of a dancing shoe.
pub fn slipper_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.hand;
    b.turned([0.0, y, z], [-20.0, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.8, z], 2.5, 3.5), stop([0.0, y - 2.2, z - 0.1], 2.4, 2.9), stop([0.0, y - 5.4, z + 0.3], 2.7, 3.6), stop([0.0, y - 7.4, z + 0.5], 2.6, 3.9)], l.wrap, |_, _| {});
        b.cube([0.0, y - 7.6, z + 0.5], [3.1, 1.0, 4.4], l.trim);
        b.cube([0.0, y - 3.0, z - 1.6], [1.0, 6.0, 0.5], l.trim);
        if k.whim[3] > 0.4 {
            b.gem(1.25, y - 5.0, z + 0.4, 1.3, 0.3, l.accent);
        }
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = 20.0;
    apart(b, new);
}

/// Mother-of-pearl in a gold frame, and in the middle of it somebody's initials, which were not the owner's.
pub fn pearl_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 19.0 + k.whim[2] * 4.0);
    let pearl = crate::coats::verrier::nacre(&l);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.2, 7.8, 3.9], l.metal);
        b.both(|b| { b.cube([1.15, y - 3.4, z], [0.7, 6.4, 2.9], pearl); });
        b.gem(1.4, y - 3.4, z, 1.5, 0.35, l.trim);
        b.cube([0.0, y - 7.3, z], [3.0, 1.1, 4.4], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// A stocking ribbon, wound from the wrist down and tied in a bow. It was a present. It was very nearly the last one.
pub fn garter_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 18.0 + k.whim[2] * 4.0);
    let silk = if k.whim[1] < 0.75 { crate::coats::verrier::silk(&l) } else { crate::coats::verrier::MV_CHINA };
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 0.8, z], 2.4, 3.4), stop([0.0, y - 3.0, z], 2.5, 3.1), stop([0.0, y - 7.0, z + 0.3], 2.6, 3.6)], l.wood, |_, _| {});
        for i in 0..4 {
            b.cube_r([0.0, y - 0.9 - i as f32 * 1.7, z], [2.9, 0.9, 3.8], [if i % 2 == 0 { 9.0 } else { -9.0 }, 0.0, 0.0], silk);
        }
        b.plate(1.6, y + 0.4, z + 2.2, &["44.44", ".333.", "3...3", "3...3"], silk);
        b.cube([0.0, y - 7.3, z + 0.3], [3.0, 0.9, 4.2], l.trim);
        b.at.grip = b.spot([0.0, y - 3.6, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

// ---- bolts

/// The shaft of a bolt lying in the groove, with two vanes, from the nut forward. Its head goes where it says.
fn quarrel(b: &mut Bench, s: &Seat, long: f32, thick: f32, wood: Mat, vane: &[&str], feather: Mat) -> f32 {
    let z = s.port[2] - 0.4;
    b.bar([0.0, 0.0], thick, z, z - long, wood);
    let h = vane.len() as f32;
    for r in [Vec3::new(1.0, 0.35, 0.0).normalize(), Vec3::new(-1.0, 0.35, 0.0).normalize()] {
        b.plate_at((Vec3::new(0.0, 0.0, z - 0.8) + r * (h + 0.35)).into(), [0.0, 0.0, -1.0], (-r).into(), vane, feather);
    }
    z - long
}
/// How long a bolt has to be to look out in front of whatever is there.
fn past(s: &Seat, more: f32) -> f32 {
    (s.port[2] - s.face + more).clamp(13.0, 26.0)
}
/// A bolt is laid in when the string is already back, and stays where it is until it goes. If there is something in it, it
/// shows in the groove, just ahead of the vanes.
fn laid(b: &mut Bench, s: &Seat, k: &Spec, point: f32) {
    b.at.muzzle = [0.0, 0.0, point].into();
    b.slides(Bone::Round, [0.0; 3]);
    if k.kind != Load::Plain {
        let (l, z) = (b.look, s.port[2] - 6.4);
        b.bar([0.0, 0.0], 1.9, z, z - 2.4, l.glow);
        for q in [z + 0.5, z - 2.2] {
            b.bar([0.0, 0.0], 2.2, q, q - 0.7, l.dark);
        }
        b.at.lamp = Some(([0.0, 0.6, z - 1.2].into(), 0.6));
    }
}

/// Short, thick, with vanes of wood and four corners to its head.
pub fn square_quarrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 0.6), 1.15, ASH, &["223..", "2232."], l.wood.toned(1.3, 0.9));
        b.bar([0.0, 0.0], 1.5, z + 0.8, z - 0.6, l.dark);
        b.taper([z - 0.6, 0.0, 1.8, 1.8], [z - 4.0, 0.0, 0.5, 0.5], l.blade);
        laid(b, s, k, z - 4.0);
    });
    apart(b, new);
}

/// Leather feathers, and a head as broad as three fingers.
pub fn broad_quarrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 0.8), 1.05, ASH.toned(0.9, 0.9), &["232..", "3232."], LEATHER);
        b.bar([0.0, 0.0], 1.4, z + 1.0, z - 0.4, l.dark);
        b.plate(0.0, 2.5, z - 0.2, &["33....", ".3444.", "2234455", ".1223.", "22...."], l.blade);
        b.plate_at([-1.5, 0.0, z - 0.8], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &["34..", "2345", "34.."], l.blade);
        laid(b, s, k, z - 6.8);
    });
    apart(b, new);
}

/// With a knob of lead on it, for rabbits. The rabbits are not reassured.
pub fn rabbit_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 0.4), 1.05, l.wood.toned(1.35, 0.9), &["33.", "333"], GOOSE);
        b.bar([0.0, 0.0], 1.4, z + 1.2, z + 0.2, l.wrap);
        b.oct([0.0, 0.0], 1.35, z + 0.2, z - 2.4, STEEL.toned(0.75, 0.5));
        laid(b, s, k, z - 2.4);
    });
    apart(b, new);
}

/// All of it steel, with four fins, and a point like a church. He numbers them.
pub fn steeple_quarrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 0.2), 1.1, l.metal, &["cd..", "bcdc"], l.trim);
        b.bar([0.0, 0.0], 1.7, z + 2.4, z + 1.2, l.accent);
        b.bar([0.0, 0.0], 1.7, z + 0.6, z - 0.8, l.trim);
        b.taper([z - 0.8, 0.0, 1.7, 1.7], [z - 6.4, 0.0, 0.3, 0.3], l.blade);
        b.plate(0.0, 1.5, z - 0.6, &["34..", "....", "34.."], l.blade);
        laid(b, s, k, z - 6.4);
    });
    apart(b, new);
}

/// Whoever is on the end of it is expected to come back with it.
pub fn harpoon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 3.0), 1.2, l.metal.toned(0.8, 0.7), &["2"], l.trim);
        b.bar([0.0, 0.0], 1.7, z + 3.2, z + 1.6, l.trim);
        b.plate(0.0, 2.5, z + 1.8, &["34.......", ".2344....", "112334555", ".....1234", ".......12"], l.blade);
        // where the line is made fast: an eye, and a hitch round the shaft
        let q = s.port[2] - 5.0;
        b.bar([0.0, 0.0], 1.8, q + 1.8, q, l.wrap);
        b.plate(0.0, 2.2, q + 1.2, &["22", "2."], l.wrap);
        laid(b, s, k, z - 7.2);
    });
    apart(b, new);
}

/// Three points, for eels, and for people who argue.
pub fn eel_fork(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 1.6), 1.1, l.wood.toned(1.1, 1.0), &["2.2", "323"], GOOSE);
        b.bar([0.0, 0.0], 1.6, z + 2.0, z + 0.4, l.wrap);
        b.plate(0.0, 3.5, z + 0.6, &["...3345", "...3..4", ".23....", "2234455", ".23....", "...3..4", "...3345"], l.blade);
        laid(b, s, k, z - 6.2);
    });
    apart(b, new);
}

/// Four hooks back to back. It is thrown over a wall, and then one finds out what is on the other side.
pub fn grapnel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 2.4), 1.15, l.wood.toned(1.0, 1.0), &["3"], l.trim);
        b.bar([0.0, 0.0], 1.7, z + 2.4, z + 0.4, l.wrap);
        let hooks = ["4.......", "33......", ".234..45", "...2334.", "...2334.", ".234..45", "33......", "4......."];
        b.plate(0.0, 4.0, z + 3.2, &hooks, l.blade);
        b.plate_at([-4.0, 0.0, z + 3.2], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], &hooks, l.blade);
        b.bar([0.0, 0.0], 1.5, z + 0.4, z - 3.4, l.metal);
        laid(b, s, k, z - 4.6);
    });
    apart(b, new);
}

/// A gilt dart with a tuft of silk where the feathers would be.
pub fn silk_dart(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let silk = if k.whim[2] < 0.75 { crate::coats::verrier::silk(&l) } else { crate::coats::verrier::MV_CHINA };
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 1.0), 0.9, l.trim, &["44.", "333", "222"], silk);
        b.bar([0.0, 0.0], 1.5, z + 1.4, z + 0.2, l.trim);
        b.taper([z + 0.2, 0.0, 1.0, 1.0], [z - 5.0, 0.0, 0.3, 0.3], l.blade);
        laid(b, s, k, z - 5.0);
    });
    apart(b, new);
}

/// The head is cut glass, off a chandelier. It rings a little when it arrives.
pub fn crystal_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let glass = SILVER.stained(0xBFE0EC, 0.45).weave(Weave::Glass).edge(1.2);
    b.on(Bone::Round, |b| {
        let z = quarrel(b, s, past(s, 0.8), 0.9, l.trim, &["dc.", "cdc"], l.accent);
        b.bar([0.0, 0.0], 1.6, z + 1.2, z, l.trim);
        b.bar([0.0, 0.0], 1.9, z, z - 1.8, glass);
        b.turned([0.0; 3], [0.0, 0.0, 45.0], |b| { b.taper([z - 1.8, 0.0, 1.9, 1.9], [z - 5.0, 0.0, 0.3, 0.3], glass); });
        laid(b, s, k, z - 5.0);
    });
    apart(b, new);
}

/// A letter, rolled round the shaft and tied with a ribbon. One of them is going to be delivered.
pub fn letter_bolt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (paper, tie) = (crate::coats::verrier::MV_CHINA, crate::coats::verrier::silk(&l));
    b.on(Bone::Round, |b| {
        let long = past(s, 1.0);
        let z = quarrel(b, s, long, 0.9, l.wood.toned(1.3, 1.0), &["32.", "232"], GOOSE);
        let m = z + long * 0.42;
        b.bar([0.0, 0.0], 1.9, m + 3.4, m - 3.4, paper).band(3, 1, tie);
        b.plate(0.0, 2.6, m + 1.0, &["2.2", ".3."], tie);
        b.bar([0.0, 0.0], 1.4, z + 1.0, z - 0.2, l.trim);
        b.plate(0.0, 1.5, z, &["33...", "44444", "22..."], l.blade);
        // (if there is something in it, it shines through the paper)
        b.at.muzzle = [0.0, 0.0, z - 5.0].into();
        b.slides(Bone::Round, [0.0; 3]);
        if k.kind != Load::Plain {
            b.bar([0.0, 0.0], 2.0, m + 2.4, m + 1.2, l.glow);
            b.bar([0.0, 0.0], 2.0, m - 1.0, m - 2.2, l.glow);
            b.at.lamp = Some(([0.0, 0.6, m].into(), 0.6));
        }
    });
    apart(b, new);
}

// ---- to look along

/// How high the eye is that looks along it: whatever stands in front must reach as high as this.
fn sighted(b: &mut Bench, s: &Seat, y: f32) {
    b.at.eye = [0.0, y, s.crown[0] + 0.5].into();
}

/// A lath stood on end with a row of holes: one for the pond, one for the gate, one for the far side of the hedge.
pub fn hole_lath(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.crown[2], s.crown[0] - 0.4);
    let up = 3.2 + (k.whim[0] * 2.0).floor();
    b.cube([0.0, y + 0.3, z], [2.2, 0.8, 1.8], l.metal);
    b.plate_at([-1.0, y + up + 1.4, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["44", "3#", "33", "2#", "22", "11"][..(up as usize + 1).min(6)], l.accent);
    b.cube([0.0, (y + up - 1.1) * 0.5, s.face + 0.9], [0.7, y + up + 0.7, 0.7], l.dark);
    b.cube([0.0, y + up, s.face + 0.9], [0.6, 0.6, 0.6], BONE);
    sighted(b, s, y + up);
    apart(b, new);
}

/// A horseshoe, the right way up so that the luck does not run out, and one looks through the middle of it.
pub fn horseshoe_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 0.8, s.crown[2] + 2.8);
    b.cube([0.0, y + 0.3, z], [2.2, 0.9, 1.4], l.dark);
    b.plate_at([-2.5, y + 5.6, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["3...3", "3...4", "4...3", "3g.g3", ".333."], l.metal);
    b.cube([0.0, eye * 0.5 - 0.5, s.face + 0.9], [0.6, eye + 0.8, 0.6], l.metal);
    b.cube([0.0, eye, s.face + 0.9], [1.1, 0.5, 1.1], l.metal);
    sighted(b, s, eye);
    apart(b, new);
}

/// A pointed arch no higher than a thumb, and a silver bead in front to put in the middle of it.
pub fn lancet_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.crown[2], s.crown[0] - 1.2);
    b.cube([0.0, y + 0.35, z], [3.0, 0.9, 2.2], l.dark);
    b.plate_at([-1.5, y + 4.6, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".b.", "bcb", "c.c", "b.b"], l.trim);
    let eye = y + 2.2;
    b.cube([0.0, (eye - 0.6) * 0.5, s.face + 1.0], [1.0, eye + 0.6, 0.9], l.dark);
    b.cube([0.0, eye, s.face + 1.0], [0.6, 0.7, 0.6], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// Out of a church door. There was a time when one looked through it for other reasons.
pub fn keyhole_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 1.0, s.crown[2] + 2.9);
    b.cube([0.0, y + 0.3, z], [2.6, 0.8, 1.6], l.dark);
    b.plate_at([-2.0, y + 4.9, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".bb.", "b__b", "b__b", "c_cb", ".cc."], l.trim);
    b.cube([0.0, eye * 0.5 - 0.5, s.face + 1.0], [0.8, eye + 0.6, 0.8], l.dark);
    b.plate_at([-1.5, eye + 1.0, s.face + 0.9], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".c.", "bcb", ".b."], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// A ladder of iron with four rungs, and a weather-vane on top of it no longer than a finger. It points at whoever is next.
pub fn weathercock_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 1.0, s.crown[2] + 1.9);
    b.cube([0.0, y + 0.3, z], [2.6, 0.8, 1.6], l.dark);
    b.plate_at([-1.5, y + 7.0, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["333", "2_2", "333", "2_2", "333", "2_2", "333"], l.metal);
    b.turned([0.0, y + 7.0, z], [0.0, -30.0 + k.whim[1] * 60.0, 0.0], |b| { b.plate(0.0, y + 10.0, z + 2.0, &["3..b", "33c.", ".23."], l.trim); });
    b.cube([0.0, eye * 0.5 - 0.5, s.face + 1.0], [0.8, eye + 0.6, 0.8], l.dark);
    b.cube([0.0, eye, s.face + 1.0], [0.6, 0.6, 0.6], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// A curtain ring and a nail. At sea nothing stands still long enough for more.
pub fn hawse_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.crown[2], s.crown[0] - 0.8);
    b.cube([0.0, y + 0.3, z], [1.8, 0.9, 1.4], l.metal);
    b.plate_at([-2.5, y + 5.2, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".343.", "4...3", "3...2", "2...3", ".232."], l.trim);
    let eye = y + 2.7;
    b.cube([0.0, eye * 0.5 - 0.1, s.face + 0.8], [0.7, eye + 0.6, 0.7], l.metal);
    b.cube([0.0, eye + 0.3, s.face + 0.8], [1.2, 0.5, 1.2], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// A ship's compass on the lid, and a pin. It is as well to know which way one is facing afterwards.
pub fn compass_sight(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 1.6, s.crown[2] + 2.0);
    b.cube([0.0, y + 0.2, z], [2.4, 0.8, 2.4], l.dark);
    let north = if k.whim[1] > 0.5 { [".....", ".x...", "..#..", "...h.", "....."] } else { [".....", "..x..", "..#..", "..h..", "....."] };
    b.post(&round8([0.0, z], 2.4), y + 0.5, y + 1.3, l.trim).draw(F::Top, |t, _| rings(t, &[(1.5, GANNET)])).print(F::Top, 0, 0, &north);
    b.both(|b| { b.cube([0.8, y + 2.0, z + 1.6], [0.5, 1.6, 0.6], l.trim); });
    b.cube([0.0, eye * 0.5 - 0.5, s.face + 0.8], [0.7, eye + 0.6, 0.7], l.metal);
    b.cube([0.0, eye, s.face + 0.8], [0.6, 0.6, 0.6], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// Three brass tubes one inside another, pulled out as far as they go. The last captain saw it coming.
pub fn spyglass(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.crown[2] + 2.7, s.crown[0] - 3.0);
    b.bar([0.0, y], 1.6, z + 4.6, z + 1.0, l.trim);
    b.bar([0.0, y], 2.0, z + 1.4, z - 2.0, l.wood);
    b.bar([0.0, y], 2.5, z - 1.8, z - 5.6, l.wood);
    for (q, w) in [(z + 4.8, 1.95), (z + 1.4, 2.35), (z - 1.6, 2.85), (z - 5.2, 2.9f32)] {
        b.bar([0.0, y], w, q + 0.3, q - 0.7, l.trim).draw(F::Front, |t, _| { let c = SEA_GLASS.at(4); if t.w > 2 { t.rect(1, 1, t.w - 2, t.h - 2, c) } });
    }
    for q in [z + 0.2, z - 3.6] {
        b.cube([0.0, y - 1.7, q], [1.0, 2.0, 1.0], l.metal);
    }
    sighted(b, s, y);
    b.at.eye.z = z + 5.2;
    apart(b, new);
}

/// A little gilt telescope, of the kind used at the opera to see who has come with whom.
pub fn opera_glass(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.crown[2] + 2.9, s.crown[0] - 1.6);
    b.bar([0.0, y], 1.8, z + 2.6, z - 1.4, l.trim);
    b.bar([0.0, y], 2.3, z - 1.4, z - 4.0, l.accent).draw(F::Front, |t, _| { let c = l.blade.at(4); t.rect(1, 1, (t.w - 2).max(1), (t.h - 2).max(1), c) });
    b.bar([0.0, y], 2.5, z - 3.8, z - 4.6, l.trim).draw(F::Front, |t, _| { let c = l.blade.at(4); t.rect(1, 1, (t.w - 2).max(1), (t.h - 2).max(1), c) });
    b.bar([0.0, y], 2.1, z + 3.2, z + 2.4, l.dark);
    b.cube([0.0, y - 1.9, z - 0.6], [0.9, 2.2, 1.4], l.trim);
    sighted(b, s, y);
    b.at.eye.z = z + 3.6;
    apart(b, new);
}

/// A hand mirror on a stalk, turned round. For those behind one.
pub fn hand_mirror(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 1.0, s.crown[2] + 1.8);
    b.cube([0.0, y + 0.3, z], [2.0, 0.8, 1.6], l.trim);
    b.both(|b| { b.cube([0.75, y + 1.3, z], [0.5, 1.5, 0.8], l.trim); });
    b.rod([-1.0, y + 0.4, z + 0.6], [-3.4, y + 2.8, z + 0.8], 0.6, false, l.trim);
    b.turned([-3.4, y + 2.8, z + 0.8], [0.0, 16.0, 0.0], |b| {
        b.cube([-4.4, y + 4.6, z + 0.8], [3.8, 4.8, 0.7], l.trim).inlay(F::Ends, 1, SILVER.toned(1.05, 0.7).weave(Weave::Glass));
        b.cube_r([-4.4, y + 7.2, z + 0.8], [1.3, 1.3, 0.8], [0.0, 0.0, 45.0], l.accent);
    });
    b.cube([0.0, eye * 0.5 - 0.5, s.face + 0.9], [0.6, eye + 0.6, 0.6], l.trim);
    b.cube([0.0, eye, s.face + 0.9], [0.6, 0.6, 0.6], l.accent);
    sighted(b, s, eye);
    apart(b, new);
}

/// A rosebud in red enamel at the front, and at the back two leaves to look at it between.
pub fn rosebud_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z, eye) = (s.crown[2], s.crown[0] - 1.0, s.crown[2] + 2.3);
    b.cube([0.0, y + 0.3, z], [2.0, 0.8, 1.6], l.trim);
    let leaf = l.trim;
    b.plate_at([-2.5, y + 3.4, z], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["44.44", "33.33", ".2.2."], leaf);
    b.rod([0.0, 0.0, s.face + 0.9], [0.0, eye - 0.4, s.face + 0.9], 0.6, false, leaf);
    b.cube_r([0.0, eye, s.face + 0.9], [1.1, 1.1, 1.1], [45.0, 0.0, 45.0], crate::coats::verrier::silk(&l));
    sighted(b, s, eye);
    apart(b, new);
}

// ---- what draws it, and what hangs below

/// A forked iron that hooks over two pins and does the work of three men, slowly. When it is not wanted it hangs below.
pub fn goats_foot(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    b.both(|b| {
        b.cube([s.wide * 0.5 + 0.3, y + 1.6, z + 0.2], [0.9, 1.2, 1.2], l.metal);
        chain(b, [1.0, 0.0, 0.0], &[stop([s.wide * 0.5 + 0.35, y + 1.8, z + 0.4], 0.7, 1.4), stop([s.wide * 0.5 + 0.2, y - 0.8, z - 1.6], 0.7, 1.3), stop([1.0, y - 1.6, z - 4.4], 0.7, 1.2)], l.metal, |_, _| {});
    });
    b.rod([0.0, y - 1.5, z - 3.6], [0.0, y - 1.0, z - 9.4], 1.3, true, l.metal);
    b.bar([0.0, y - 1.0], 1.8, z - 8.0, z - 9.8, l.dark);
    b.at.fore = Some(([0.0, s.chin[1], s.face + 5.2].into(), Palm::Under));
    apart(b, new);
}

/// Two cranks on a drum and a good many turns: the string comes back as slowly as a bill is paid, and as surely.
pub fn windlass(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], half) = (s.well, s.wide * 0.5);
    let dy = y - 2.0;
    b.both(|b| { b.cube([half - 0.1, y - 0.4, z], [0.7, 4.6, 2.4], l.dark).print(F::R, 1, 0, &["c"]); });
    b.on(Bone::Crank, |b| {
        // the drum, its rope, and a handle at each end, one up and one down
        b.rod([-half - 1.6, dy, z], [half + 1.6, dy, z], 1.2, false, l.metal);
        b.rod([-half + 0.4, dy, z], [half - 0.4, dy, z], 2.0, true, CORD.toned(0.7, 0.7));
        for m in [1.0f32, -1.0] {
            let x = m * (half + 1.7);
            b.rod([x, dy, z], [x, dy + m * 3.4, z + m * 1.4], 0.8, false, l.metal);
            b.rod([x - m * 0.2, dy + m * 3.4, z + m * 1.4], [x + m * 2.4, dy + m * 3.4, z + m * 1.4], 1.3, false, l.wood);
            b.cube([x, dy, z], [0.7, 1.9, 1.9], l.trim);
        }
    });
    b.swings(Bone::Crank, [0.0, dy, z], [1.0, 0.0, 0.0], 360.0);
    // the rope goes forward to a pulley under the bow
    let f = s.face + 3.0;
    let low = s.chin[1];
    b.cube([0.0, low - 0.7, f], [1.4, 1.8, 2.4], l.dark);
    b.rod([0.5, dy + 0.9, z - 0.6], [0.5, low - 0.9, f + 0.8], 0.4, false, CORD.toned(0.7, 0.7));
    b.rod([-0.5, dy + 0.9, z - 0.6], [-0.5, low - 0.9, f + 0.8], 0.4, false, CORD.toned(0.7, 0.7));
    b.at.fore = Some(([0.0, low, (f + z) * 0.5 - 0.4].into(), Palm::Under));
    apart(b, new);
}

/// A gearbox on the side of it, with a long toothed bar and one crank. The clicking can be heard two streets away.
pub fn cranequin(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], x) = (s.well, s.wide * 0.5 + 1.0);
    let gear = |r: f32| { let q = r * 0.4142; [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + z, p[1] + y + 1.6]) };
    b.slab(&gear(2.9), x - 1.1, x + 0.8, l.metal).print(F::R, 1, 1, &["c..c", ".gg.", ".gg.", "c..c"]);
    b.cube([x - 0.1, y + 3.0, z - 1.4], [0.9, 1.1, 13.0], l.trim).draw(F::Top, |t, _| { let c = t.mat.at(1); for u in 0..t.w { if u % 2 == 0 { for v in 0..t.h { t.put(u, v, c) } } } });
    b.cube([0.0, y - 0.1, z], [s.wide + 0.6, 1.4, 2.6], l.dark);
    b.on(Bone::Crank, |b| {
        b.rod([x + 0.6, y + 1.6, z], [x + 2.0, y + 1.6, z], 1.1, false, l.metal);
        b.rod([x + 1.7, y + 1.6, z], [x + 1.7, y - 2.4, z + 1.6], 0.8, false, l.metal);
        b.rod([x + 1.5, y - 2.4, z + 1.6], [x + 4.0, y - 2.4, z + 1.6], 1.4, false, l.wood);
    });
    b.swings(Bone::Crank, [x + 1.4, y + 1.6, z], [1.0, 0.0, 0.0], 360.0);
    apart(b, new);
}

/// Eighty fathoms of line on a bronze reel, and a brake that is mostly somebody's thumb.
pub fn rope_reel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], wide) = (s.well, s.wide * 0.5 + 0.7);
    let r = 3.0 + k.whim[1] * 0.6;
    let c = y - r + 0.2;
    let ring = |r: f32| { let q = r * 0.4142; [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + z, p[1] + c]) };
    let rope = l.wrap;
    b.slab(&ring(r - 0.8), -wide + 0.4, wide - 0.4, rope).draw(F::Round, |t, _| { for v in 0..t.h { for u in 0..t.w { if u % 2 == 0 { let c = t.mat.at(1); t.put(u, v, c) } } } });
    for m in [1.0, -1.0f32] {
        let (p, q) = (m * (wide - 0.5), m * wide);
        b.slab(&ring(r), p.min(q), p.max(q), l.metal).draw(F::Sides, |t, _| t.print(&l, (t.w - 4) / 2, (t.h - 4) / 2, &[".dd.", "d##d", "d##d", ".dd."]));
    }
    b.both(|b| { b.cube([wide + 0.1, y - r * 0.4, z], [0.6, r * 1.2 + 1.0, 1.6], l.dark); });
    // the handle
    b.on(Bone::Crank, |b| {
        b.rod([wide, c, z], [wide + 1.4, c, z], 1.0, false, l.trim);
        b.rod([wide + 1.1, c, z], [wide + 1.1, c - r * 0.8, z - 0.8], 0.7, false, l.trim);
        b.rod([wide + 1.0, c - r * 0.8, z - 0.8], [wide + 2.8, c - r * 0.8, z - 0.8], 1.1, false, l.wood);
    });
    b.swings(Bone::Crank, [wide, c, z], [1.0, 0.0, 0.0], 360.0);
    // and the line, up over the cheek to the iron
    let q = s.port[2] - 4.6;
    b.rod([0.9, c + r - 1.0, z + 1.0], [s.wide * 0.5 + 0.35, y + 1.2, z + 2.4], 0.6, false, rope);
    b.rod([s.wide * 0.5 + 0.35, y + 1.0, z + 2.4], [s.wide * 0.5 + 0.3, 0.2, q], 0.6, false, rope);
    b.rod([s.wide * 0.5 + 0.3, 0.1, q], [0.4, 0.8, q], 0.6, false, rope);
    b.at.fore = Some(([0.0, y, (z + s.port[2]) * 0.5 + 1.4].into(), Palm::Under));
    apart(b, new);
}

/// Seven feet of ash with a hook on it, lashed along the bottom: only the last of it shows. For boats, hats, and the drowned.
pub fn boat_hook(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let y = s.chin[1].min(-3.0) - 0.9;
    let (back, front) = (s.port[2] + 1.0, s.face - 7.0 - k.whim[0] * 3.0);
    b.bar([0.0, y], 1.4, back, front, l.wood);
    for z in [back - 2.6, s.face + 2.0] {
        b.cube([0.0, y + 0.5, z], [2.2, 2.4, 1.4], l.wrap);
    }
    b.bar([0.0, y], 1.9, front + 2.4, front + 0.4, l.metal);
    b.plate(0.0, y + 0.5, front + 0.8, &["12233445", "..1.....", ".12.....", ".22.....", "..233..."], l.metal);
    b.at.edge = Some([[0.0, y, front].into(), [0.0, y, front - 7.0].into()]);
    b.at.fore = Some(([0.0, y - 0.8, (s.port[2] + s.face) * 0.5 - 1.0].into(), Palm::Under));
    apart(b, new);
}

/// A key like the key of a clock. Eleven turns, and it is wound for the evening.
pub fn key_winder(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], x) = (s.well, s.wide * 0.5);
    b.cube([0.0, y - 0.5, z], [s.wide - 0.4, 2.0, 5.4], l.dark);
    b.gem(x - 0.1, y - 0.4, z + 0.4, 1.8, 0.5, l.trim);
    b.on(Bone::Crank, |b| {
        b.rod([x, y - 0.4, z + 0.4], [x + 2.2, y - 0.4, z + 0.4], 0.8, false, l.trim);
        b.plate(x + 2.0, y + 1.6, z + 2.6 - 0.2 * k.whim[0], &[".4..4.", "4.33.4", "4.33.4", ".4..4."], l.trim);
    });
    b.swings(Bone::Crank, [x, y - 0.4, z + 0.4], [1.0, 0.0, 0.0], 360.0);
    b.at.fore = Some(([0.0, s.chin[1], s.face + 4.6].into(), Palm::Under));
    apart(b, new);
}

/// Turned ivory, like the leg of a very small piano.
pub fn turned_foregrip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _], y) = (s.well, s.well[1].min(s.chin[1]));
    let z = z - 1.8;
    b.cube([0.0, y - 0.2, z], [2.4, 1.2, 3.6], l.trim);
    let m = if k.whim[1] > 0.4 { l.accent } else { l.wood };
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 0.6, z], 2.2, 2.2), stop([0.0, y - 1.8, z], 1.7, 1.7), stop([0.0, y - 3.6, z], 2.8, 2.9), stop([0.0, y - 5.4, z], 2.0, 2.0), stop([0.0, y - 6.8, z], 2.5, 2.6)], m, |_, _| {});
    b.cube([0.0, y - 1.8, z], [2.3, 0.6, 2.3], l.trim);
    b.cube([0.0, y - 7.0, z], [2.8, 0.8, 2.9], l.trim);
    b.at.fore = Some(([0.0, y - 3.6, z].into(), Palm::Upright));
    apart(b, new);
}

/// A little drawer, half open, with cards in it. One of them is the ace of spades; there is a hole in it.
pub fn card_drawer(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    b.cube([0.0, y - 1.1, z], [s.wide + 0.3, 2.8, 6.0], l.wood).print(F::Sides, 0, 0, &["dddddd", "d....d", "dddddd"]);
    let out = 1.4 + k.whim[0] * 1.6;
    b.cube([0.0, y - 1.1, z - 3.0 - out * 0.5], [s.wide - 0.4, 2.0, out], l.wood.toned(0.8, 1.0));
    b.cube([0.0, y - 1.1, z - 3.2 - out], [s.wide - 0.1, 2.3, 0.6], l.wood);
    b.cube_r([0.0, y - 1.1, z - 3.7 - out], [0.9, 0.9, 0.6], [0.0, 0.0, 45.0], l.trim);
    let card = SNOW_LACQUER.weave(Weave::Plain);
    b.plate(0.5, y + 0.4, z - 2.4, &["4s4", "444"], card);
    b.plate(-0.3, y + 0.7, z - 2.2, &["4#4", "444"], card);
    b.at.fore = Some(([0.0, s.chin[1], s.face + 3.4].into(), Palm::Under));
    apart(b, new);
}

/// Another grip in front, off a plane or a saw, for the hand that would otherwise be in the way of the string.
pub fn saw_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _], y) = (s.well, s.well[1].min(s.chin[1]));
    let z = z - 1.6;
    b.cube([0.0, y - 0.2, z], [2.8, 1.4, 4.4], l.dark);
    b.turned([0.0, y, z], [6.0, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 0.4, z], 2.6, 3.0), stop([0.0, y - 3.4, z], 2.9, 3.4), stop([0.0, y - 6.6, z], 2.6, 3.0)], if k.whim[1] > 0.5 { l.wrap } else { l.wood }, |_, _| {});
        b.cube([0.0, y - 6.8, z], [3.0, 0.8, 3.4], l.dark);
        b.at.fore = Some((b.spot([0.0, y - 3.6, z]), Palm::Upright));
    });
    apart(b, new);
}

/// Four more in a rack on the left cheek, points forward, feathers where the thumb finds them.
pub fn bolt_rack(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.wide * 0.5 - 0.9, s.flank[1] - 0.2, s.flank[2] + 1.0);
    for q in [3.4, -3.0] {
        b.cube([x + 0.2, y - 0.6, z + q], [1.8, 4.8, 0.9], l.dark);
    }
    let n = 3 + (k.whim[3] * 1.99) as i32;
    for i in 0..n {
        let h = y + 1.3 - i as f32 * 1.25;
        b.bar([x - 0.1, h], 0.75, z + 5.2, z - 6.0, l.wood);
        b.bar([x - 0.1, h], 0.9, z - 5.8, z - 7.0, l.blade);
        b.plate(x - 0.45, h + 0.5, z + 5.0, &["323"], if i == 0 { l.accent } else { GOOSE });
    }
    apart(b, new);
}

/// A black ribbon, for somebody. There is always somebody.
pub fn black_ribbon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    ribbon(b, s, if k.whim[2] > 0.7 { l.accent.weave(Weave::Plain) } else { PITCH.toned(0.9, 0.5) });
    apart(b, new);
}
fn ribbon(b: &mut Bench, s: &Seat, silk: Mat) {
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    dangle(b, [x, y, z], |b| {
        b.cube([x, y, z], [0.9, 1.1, 1.3], silk.toned(1.4, 1.0));
        b.plate(x, y + 0.9, z + 2.4, &["23...32", "32...23"], silk);
        b.plate(x + 0.2, y - 0.4, z + 1.6, &[".23", ".2.", "23.", "2.."], silk);
        b.plate(x + 0.1, y - 0.4, z - 0.2, &["32.", ".3.", ".23", "..2", "..3"], silk);
    });
}

/// The same in a colour, from the hatbox. It comes undone at one pull. It took her an hour to tie.
pub fn silk_bow(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let silk = if k.whim[1] < 0.75 { crate::coats::verrier::silk(&b.look) } else { crate::coats::verrier::MV_CHINA };
    ribbon(b, s, silk);
    apart(b, new);
}

/// A card with a gilt edge, one corner turned down: he called, and they were not at home.
pub fn calling_card(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    let name = if k.whim[2] > 0.5 { ["4444444", "4t444t4", "44ttt44", "3333333"] } else { ["4444444", "44ttt44", "4444444", "333333."] };
    dangle(b, [x, y, z], |b| {
        b.plate(x, y + 0.2, z + 0.5, &["2", "3"], crate::coats::verrier::silk(&l));
        b.turned([x, y - 1.6, z], [-8.0, 0.0, 0.0], |b| { b.plate(x, y - 1.6, z + 3.5, &name, SNOW_LACQUER.weave(Weave::Plain)); });
        b.cube([x + 0.1, y - 1.7, z], [0.6, 0.8, 0.8], l.trim);
    });
    apart(b, new);
}

/// Lead, with somebody's arms pressed into it, on a cord through a sheet of paper that has been read and folded up again.
pub fn lead_seal(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.4;
    dangle(b, [x, y, z], |b| {
        if k.whim[1] > 0.4 {
            b.plate(x, y + 0.2, z + 2.4, &["44444", "44444", "44444", "4gg3.", "444.."], ALTAR_LINEN.weave(Weave::Plain));
        }
        b.plate(x + 0.2, y + 0.2, z + 0.5, &["3", "2", "3", "2"], l.accent.weave(Weave::Plain));
        b.cube_r([x + 0.3, y - 5.0, z], [0.8, 2.4, 2.4], [45.0, 0.0, 0.0], STEEL.toned(0.72, 0.4)).print(F::Sides, 0, 0, &["1.", ".1"]);
    });
    apart(b, new);
}

/// A cork, so that they find it again.
pub fn cork_float(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.9;
    let cork = CORKWOOD;
    dangle(b, [x, y, z], |b| {
        b.plate(x - 0.3, y + 0.3, z + 0.5, &["2", "1", "2"], l.wrap);
        b.cube([x, y - 3.6, z], [1.7, 2.6, 1.9], cork);
        b.cube([x, y - 3.4, z], [1.9, 0.8, 2.1], if k.whim[1] > 0.6 { l.accent } else { GANNET });
    });
    apart(b, new);
}

/// Three shells on a string. One of them has never been empty.
pub fn three_shells(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [x, y, z] = s.flank;
    let x = x + 0.6;
    let shell = [WHALE_IVORY, l.accent, GANNET];
    let first = (k.whim[1] * 2.99) as usize;
    dangle(b, [x, y, z], |b| {
        b.plate(x - 0.1, y + 0.2, z + 1.0, &["2.2", "1.1", "2.2", "..1", "..2"], l.wrap);
        for (i, (dy, dz)) in [(-2.6f32, 0.6f32), (-5.0, -1.6), (-3.4, -1.0)].into_iter().enumerate().take(2 + (k.whim[2] > 0.4) as usize) {
            b.cube_r([x, y + dy, z + dz], [0.9, 1.7, 1.7], [45.0, 0.0, 0.0], shell[(first + i) % 3]).print(F::Sides, 0, 0, &["4.", ".3"]);
            b.cube([x + 0.1, y + dy + 0.9, z + dz], [0.7, 0.6, 0.7], l.dark);
        }
    });
    apart(b, new);
}

// ------------------------------------------------------------- the matchlocks of Shirakawa
//
// A long square or eight-sided barrel bedded in lacquer, a brass arm with a burning cord in its beak, and no butt to speak of:
// the end of the stock is laid against the cheek.

/// How high the middle of the ramrod lies: just clear of the barrel, whatever sort it is.
fn rod_y(s: &Seat) -> f32 {
    -(s.bore * 0.7 + 0.9)
}
/// The rod that everything is pushed home with. It comes out forward by its own length.
fn ramrod(b: &mut Bench, s: &Seat, back: f32, front: f32, mat: Mat, tip: Mat) {
    let y = rod_y(s);
    b.on(Bone::Ram, |b| {
        b.bar([0.0, y], 0.8, back, front, mat);
        b.bar([0.0, y], 1.2, front + 1.8, front - 0.1, tip);
    });
    b.slides(Bone::Ram, [0.0, 0.0, front - back]);
    b.at.ram = Some([0.0, y, front].into());
    // with no wood there, a hand goes under the rod
    b.at.fore.get_or_insert(([0.0, y - 0.7, back - 4.6].into(), Palm::Under));
}
/// Loops on the barrel for the rod to hang in, should there be no wood under it.
fn thimbles(b: &mut Bench, s: &Seat, at: &[f32], mat: Mat) {
    let y = rod_y(s);
    for z in at {
        b.cube([0.0, y * 0.5 - 0.7, *z], [1.7, -y + 0.6, 1.2], mat);
    }
}

/// The lock itself: an arm like an S lying on its back, a cord with its end alight held in the beak of it, and the pan that it
/// dips into, with a lid. `x` is the flank it sits on, `y` how high the pan is and `z` where.
fn match_lock(b: &mut Bench, x: f32, y: f32, z: f32, arm: Mat, k: &Spec) {
    let l = b.look;
    let px = x + 1.0;
    let cord = l.wrap.weave(Weave::Plain);
    b.cube([px - 0.2, y, z], [2.1, 1.0, 2.7], arm);
    b.on(Bone::Cover, |b| {
        b.cube([px, y + 0.72, z + 0.05], [1.9, 0.44, 2.9], arm.toned(1.1, 1.0));
        b.cube([px + 0.5, y + 1.2, z - 1.0], [0.8, 0.7, 0.8], arm);
    });
    b.swings(Bone::Cover, [px, y + 0.6, z - 1.4], [1.0, 0.0, 0.0], -62.0);
    let tall = 4.0 + k.whim[1] * 0.8;
    b.on(Bone::Hammer, |b| {
        let p = |z1: f32, y1: f32, d: f32| stop([px, y + y1, z + z1], 0.9, d);
        chain(b, [1.0, 0.0, 0.0], &[p(4.6, -1.9, 1.7), p(6.1, 0.4, 1.2), p(5.2, tall - 1.2, 1.1), p(2.8, tall, 1.2), p(0.6, tall - 0.8, 1.6)], arm, |_, _| {});
        b.cube_r([px, y + tall - 1.7, z + 0.1], [1.3, 1.5, 1.6], [-24.0, 0.0, 0.0], arm.toned(0.85, 1.0));
        // the match: its coal just over the pan, and the rest of it hanging out behind
        b.rod([px, y + tall - 0.6, z + 0.5], [px, y + 2.2, z - 0.35], 0.75, false, cord);
        b.cube([px, y + 1.75, z - 0.45], [1.05, 1.0, 1.05], l.glow);
        b.plate(px, y + tall + 1.8, z + 4.2, &["33443", "3...3", "2....", "2....", "1...."], cord);
    });
    b.swings(Bone::Hammer, [px, y - 1.6, z + 4.4], [1.0, 0.0, 0.0], 50.0);
    b.at.hammer = Some([px, y + tall + 0.6, z + 2.8].into());
    b.at.lamp = Some(([px, y + 1.7, z - 0.4].into(), 0.5));
}

/// How thick a barrel this frame is made for.
fn bore_of(k: &Spec) -> f32 {
    if k.class == Class::Scatter { 4.4 } else { 3.0 }
}
/// What the frames of the matchlocks leave behind them.
fn matchlock_seat(s: &mut Seat, bore: f32, nose: f32, wide: f32, under: f32) {
    *s = Seat {
        nose, face: nose, chin: [nose, -bore * 0.3], tail: [9.0, -2.9, 3.6], hand: [6.4, under + 0.6], well: [-1.6, under], crown: [5.4, -4.0, bore * 0.7 + 0.3],
        flank: [wide * 0.5, -2.8, -4.4], wide, port: [wide * 0.5 + 1.0, 0.4, -3.4], bore,
    };
}

/// Lacquered wood, a brass plate, a brass arm, and nothing that need not be there.
pub fn plain_matchlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, bore) = (b.look, bore_of(k));
    let w = 3.6 + (bore - 3.0) * 0.5;
    let under = -4.8 - (bore - 3.0) * 0.5;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.9, 9.2], 2.9, 3.6), stop([0.0, -2.9, 5.0], 3.4, 4.2), stop([0.0, (under - 0.6) * 0.5, -0.4], w, -under - 0.6), stop([0.0, (under + 0.4) * 0.5, -7.4], w, -under - 0.4)], l.wood, |_, _| {});
    b.bar([0.0, 0.0], bore + 0.45, 5.4, -7.8, l.metal);
    breech(b.bar([0.0, 0.0], bore - 0.8, 6.4, 5.3, l.dark));
    // the plate that the lock is pinned to
    let x = w * 0.5;
    b.cube([x + 0.15, -2.5, 0.6], [0.7, 2.5, 9.2], l.trim).print(F::R, 0, 0, &[".........", "g.......g", "........."]);
    match_lock(b, x + 0.2, 0.2, -3.4, l.trim, k);
    trigger(b, under + 0.1, 3.4, l.trim, &["2..2", "1..1", "1222"], l.trim);
    b.gem(x - 0.3, -2.9, 6.4, 1.9, 0.4, l.trim).print(F::Sides, 0, 0, &["ed", "dc"]);
    matchlock_seat(s, bore, -7.6, w, under);
    apart(b, new);
}

/// The back of a barrel, screwed shut: a dark plug with a bright slot in it, for that is what one has before one's eye.
fn breech(c: Cut) -> Cut {
    c.draw(F::Back, |t, _| {
        let m = t.w / 2;
        for v in 0..t.h { for u in 0..t.w { t.own(u, v, if u == m { 5 } else if v * 2 < t.h { 3 } else { 2 }) } }
    })
}

/// The arm is a dragon, and the match is what it breathes. It has been doing it for two hundred years.
pub fn dragon_matchlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, bore) = (b.look, bore_of(k));
    let w = 3.8 + (bore - 3.0) * 0.5;
    let under = -5.0 - (bore - 3.0) * 0.5;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.9, 9.2], 3.0, 3.6), stop([0.0, -3.0, 5.4], 3.6, 4.6), stop([0.0, (under - 0.7) * 0.5, 0.4], w, -under - 0.7), stop([0.0, (under + 0.2) * 0.5, -8.0], w - 0.1, -under - 0.2)], l.wood, |i, c| if i == 0 { c.band(1, 1, l.trim); });
    b.bar([0.0, 0.0], bore + 0.5, 5.2, -8.2, l.metal);
    breech(b.bar([0.0, 0.0], bore + 0.9, 5.8, 4.4, l.trim));
    b.bar([0.0, 0.0], bore + 0.9, -6.4, -7.6, l.trim);
    let x = w * 0.5;
    // the lock plate has scales, and ends in a tail
    b.cube([x + 0.15, -2.4, 0.2], [0.7, 2.4, 8.0], l.trim).print(F::R, 0, 0, &["4242424242", "2323232323", "1212121212"]);
    b.plate(x + 0.58, -0.6, 7.6, &["34..", ".343", "..33"], l.trim);
    match_lock(b, x + 0.35, 0.3, -3.4, l.trim, k);
    b.on(Bone::Hammer, |b| {
        // horns, brow, an eye and an upper jaw; the pan does for a lower one
        b.plate(x + 1.9, 7.6, 0.6, &["33..33...", ".33..34..", "..344445.", "..3444#44", "...344.43"], l.trim);
    });
    trigger(b, under + 0.1, 3.2, l.trim, &[".....2", "2...13", "3...2.", ".1222."], l.trim);
    matchlock_seat(s, bore, -8.0, w, under);
    apart(b, new);
}

/// A little roof over the lock, like the roof of a well, and through the slats one sees the coal. It shoots in the rain.
pub fn roofed_matchlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, bore) = (b.look, bore_of(k));
    let w = 3.6 + (bore - 3.0) * 0.5;
    let under = -4.8 - (bore - 3.0) * 0.5;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.9, 9.2], 2.9, 3.6), stop([0.0, -2.9, 5.0], 3.5, 4.4), stop([0.0, (under - 0.6) * 0.5, -0.4], w, -under - 0.6), stop([0.0, (under + 0.4) * 0.5, -7.4], w, -under - 0.4)], l.wood, |_, _| {});
    breech(b.bar([0.0, 0.0], bore + 0.45, 5.4, -7.8, l.metal));
    let x = w * 0.5;
    b.cube([x + 0.2, -2.6, -0.4], [0.8, 2.2, 9.0], l.trim).print(F::R, 0, 0, &["g.......g"]);
    match_lock(b, x + 0.3, -0.2, -3.0, l.trim, k);
    // the house it lives in: two slatted walls and a roof with its corners turned up
    let y = bore * 0.7 + 4.2;
    for z in [-5.6, 2.4] {
        b.cube([x + 1.4, (y - 1.4) * 0.5, z], [2.6, y + 1.4, 0.6], l.wood.weave(Weave::Plain)).print(F::Ends, 1, 1, &["B", "C", ".", "B", "C"]);
    }
    b.cube([0.4, y + 0.1, -1.6], [w + 3.6, 0.7, 9.4], l.wood.weave(Weave::Plain));
    b.cube([0.4, y + 0.8, -1.6], [w + 1.6, 0.8, 8.2], l.dark).draw(F::Top, |t, _| for v in 0..t.h { for u in 0..t.w { if u % 2 == 0 { t.lift(u, v, -2) } } });
    b.cube([0.4, y + 1.4, -1.6], [w - 0.8, 0.6, 9.8], l.trim);
    for z in [3.4, -6.6] {
        b.cube_r([x + 2.6, y + 0.4, z], [1.2, 0.8, 1.2], [0.0, 45.0, 0.0], l.trim);
    }
    trigger(b, under + 0.1, 3.4, l.trim, &["2..2", "1..1", "1222"], l.trim);
    matchlock_seat(s, bore, -7.6, w, under);
    apart(b, new);
}

/// The arm is on the outside and so is the spring, a flat coil like a watch's, so that whoever owns it can see that it is tired.
pub fn coiled_matchlock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let (l, bore) = (b.look, bore_of(k));
    let w = 3.6 + (bore - 3.0) * 0.5;
    let under = -4.8 - (bore - 3.0) * 0.5;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.9, 9.2], 2.8, 3.4), stop([0.0, -2.9, 4.6], 3.3, 4.2), stop([0.0, (under - 0.6) * 0.5, -0.4], w, -under - 0.6), stop([0.0, (under + 0.4) * 0.5, -7.4], w, -under - 0.4)], l.wood, |_, _| {});
    breech(b.bar([0.0, 0.0], bore + 0.45, 5.0, -7.8, l.metal));
    for z in [-6.8, 5.8] {
        b.cube([0.0, -2.6, z], [w + 0.35, -under + 0.1, 1.4], l.wrap.weave(Weave::Plain));
    }
    let (x, c) = (w * 0.5, [2.4, -2.4f32]);
    let ring = |r: f32| { let q = r * 0.4142; [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + c[0], p[1] + c[1]]) };
    b.slab(&ring(2.5), x - 0.2, x + 0.5, l.trim).print(F::R, 0, 0, &["34443", "4ggg3", "3g2g3", "3g333", "2gggg"]);
    b.cube([x + 0.2, -2.4, -2.8], [0.6, 1.4, 6.0], l.trim);
    match_lock(b, x + 0.1, 0.2, -3.4, l.trim, k);
    trigger(b, under + 0.1, 3.0, l.trim, &["2..2", "1..1", "1..2", "1222"], l.trim);
    matchlock_seat(s, bore, -7.6, w, under);
    apart(b, new);
}

// ---- barrels

/// Eight sides, blue-black, with a line of gold let into the top of them.
pub fn eight_sided_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.12).max(15.0));
    let r = s.bore * 0.56;
    let line = if k.grade > 1 { "edddddd.eddd.eddd.edddddd.eddd.eddd" } else { "" };
    b.oct([0.0, 0.0], r, from, end, l.metal).print(F::Top, 4, 0, &[line]);
    b.oct([0.0, 0.0], r + 0.4, from - 2.6, from - 4.0, l.trim);
    let rear = end + (from - end) * 0.42;
    thimbles(b, s, &[from - 6.0, rear, end + 4.4], l.dark);
    ramrod(b, s, from - 1.0, end + 2.0, l.wood, l.trim);
    s.nose = end;
    apart(b, new);
}

/// A square bar set on its corner, as long as the room it hangs in, with rings that say how many times it was proved.
pub fn proved_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.2).max(16.0));
    b.bar([0.0, 0.0], s.bore, from, end, l.metal);
    let n = 2 + (k.whim[0] * 3.99) as i32;
    for i in 0..n {
        let z = from - 3.0 - i as f32 * 1.7;
        b.bar([0.0, 0.0], s.bore + 0.6, z, z - 0.8, l.trim);
    }
    thimbles(b, s, &[from - 11.0, end + 3.6], l.dark);
    ramrod(b, s, from - 1.0, end + 1.4, l.wood, l.trim);
    s.nose = end;
    apart(b, new);
}

/// Cast to look like a length of bamboo, knuckles and all. It fools nobody, and is not meant to.
pub fn bamboo_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.12).max(15.0));
    let n = 4 + (k.whim[0] * 1.99) as i32;
    let step = (from - end - 2.0) / n as f32;
    b.bar([0.0, 0.0], s.bore * 0.96, from, end, l.metal);
    for i in 0..n {
        let z = from - 2.0 - i as f32 * step;
        // the first knuckle and the last are gilt, on one that somebody paid for
        b.bar([0.0, 0.0], s.bore + 0.7, z, z - 0.8, if k.grade > 0 && (i == 0 || i == n - 1) { l.trim } else { l.metal.toned(1.3, 1.0) });
        b.bar([0.0, 0.0], s.bore + 0.3, z - 0.75, z - 1.6, l.metal.toned(0.75, 1.0));
    }
    thimbles(b, s, &[from - 2.0 - step * 1.5, from - 2.0 - step * (n as f32 - 0.8)], l.trim);
    ramrod(b, s, from - 1.0, end + 1.0, l.wood, l.trim);
    s.nose = end;
    apart(b, new);
}

/// Three barrels round one middle: turn them by hand, and there is another, and another.
pub fn three_mouthed_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 0.92).max(14.0));
    let q = s.bore * 0.68;
    let at = [[0.0, q * 1.0], [q * 0.98, -q * 0.62], [-q * 0.98, -q * 0.62]];
    for c in at {
        b.bar(c, s.bore * 0.72, from, end, l.metal).bore(1);
        b.at.bores.push([c[0], c[1], end].into());
    }
    let y = -0.1;
    for z in [from - 1.6, (from + end) * 0.5, end + 2.2] {
        b.oct([0.0, y], s.bore * 1.16, z + 0.7, z - 0.7, l.trim);
    }
    // the rod lies in the hollow underneath
    let was = s.bore;
    s.bore *= 1.2;
    ramrod(b, s, from - 1.0, end + 1.2, l.wood, l.trim);
    thimbles(b, s, &[from - 5.0, end + 4.8], l.dark);
    s.bore = was * 1.3;
    s.nose = end;
    b.at.muzzle = [0.0, q, end].into();
    apart(b, new);
}

/// As thick as a temple post and hardly longer than the arm that holds it. It was made to be let off from a wall.
pub fn temple_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.4, s.nose - (k.long * 0.86).clamp(12.0, 18.0));
    let r = s.bore * 0.72;
    b.oct([0.0, 0.0], r, from, end, l.metal).print(F::Sides, 4, 0, &[".e.", "dwd", ".c."]);
    for z in [from - 1.6, (from + end) * 0.5, end + 1.6] {
        b.oct([0.0, 0.0], r + 0.6, z + 0.9, z - 0.9, l.trim);
    }
    let was = s.bore;
    s.bore = r * 1.42;
    ramrod(b, s, from - 1.0, end + 1.4, l.wood, l.trim);
    thimbles(b, s, &[from - 4.6, end + 4.4], l.dark);
    s.bore = was * 1.3;
    s.nose = end;
    apart(b, new);
}

/// Seven strips wound round a rod and hammered into one: it shows, if one breathes on it.
pub fn wound_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.28).max(17.0));
    let mid = from - (from - end) * 0.36;
    let iron = l.metal.toned(1.2, 1.0).weave(Weave::Plain).grain(0.3);
    // where one turn of the strip ends and the next begins: a dark seam, always as far along for every square down
    let seams = |t: &mut Tile, _: &mut crate::dice::Dice| for v in 0..t.h { for u in 0..t.w {
        let (light, down) = if t.way == Facing::Upper { (3, v) } else { (2, v + t.h) };
        // (one face takes it over from the other, so that it runs round; and every other strip came out of a darker fire)
        let turn = (u + down).rem_euclid(14);
        t.own(u, v, light - (turn >= 7) as i32 - (turn == 6 || turn == 13) as i32);
    } };
    b.bar([0.0, 0.0], s.bore * 1.04, from, mid, iron).draw(F::Flanks, seams);
    b.bar([0.0, 0.0], s.bore * 0.9, mid, end, iron).draw(F::Flanks, seams);
    b.bar([0.0, 0.0], s.bore * 1.04 + 0.5, mid + 0.6, mid - 0.6, l.trim);
    if k.action == Action::Muzzle {
        thimbles(b, s, &[from - 5.0, mid - 6.0, end + 3.0], l.trim);
        ramrod(b, s, from - 1.0, end + 1.4, l.wood, l.trim);
    }
    s.nose = end;
    apart(b, new);
}

// ---- mouths

/// Where a barrel ends, for whatever goes round the end of it: and where it all ends then.
fn mouth(b: &mut Bench, s: &mut Seat, end: f32) {
    s.nose = end;
    if b.at.bores.is_empty() {
        b.at.muzzle = [0.0, 0.0, end].into();
    } else {
        let y = b.at.bores[0].y;
        b.at.bores.iter_mut().for_each(|p| p.z = end);
        b.at.muzzle = [0.0, y, end].into();
    }
}

/// A swelling at the end like the head of a poppy, so that it does not split there.
pub fn poppy_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.6;
    b.bar([0.0, 0.0], s.bore + 0.5, z + 0.8, z - 0.2, l.trim);
    b.bar([0.0, 0.0], s.bore + 1.4, z, z - 2.4, l.metal);
    b.bar([0.0, 0.0], s.bore + 0.7, z - 2.4, z - 3.4, l.trim).bore(1 + (s.bore > 4.0) as i32);
    mouth(b, s, z - 3.4);
    apart(b, new);
}

/// The last thing they see is its teeth.
pub fn dragon_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, r) = (s.nose + 2.0, s.bore * 0.7);
    let hide = l.accent.weave(Weave::Plain).grain(0.4);
    let teeth = if hide.light() > 0.78 { l.trim } else { SNOW_LACQUER.weave(Weave::Plain) };
    b.bar([0.0, 0.0], s.bore + 0.8, z + 0.6, z - 1.0, l.trim);
    // skull, snout and jaw, with the barrel in between
    b.cube([0.0, r + 0.7, z - 1.8], [s.bore + 0.9, 2.0, 5.2], hide).print(F::Sides, 1, 0, &[".#..."]);
    b.cube([0.0, r + 0.9, z - 5.2], [s.bore - 0.2, 1.3, 2.0], hide).print(F::Front, 0, 0, &["#..#"]);
    b.cube([0.0, -r - 0.5, z - 2.8], [s.bore + 0.1, 1.2, 5.0], hide.toned(0.85, 1.0));
    b.both(|b| {
        b.plate(s.bore * 0.5 - 0.1, r + 0.3, z - 2.4, &["4444", "4.4."], teeth);
        b.plate(s.bore * 0.5 - 0.2, -r + 0.9, z - 3.2, &["4.4", "444"], teeth);
        // horns, laid back, and whiskers
        b.plate(s.bore * 0.5 + 0.1, r + 4.4, z + 4.8, &["344.....", "..334...", "...3333.", "......22"], l.trim);
        b.plate(s.bore * 0.5 + 0.55, r - 0.4, z + 0.2, &["....3", "..33.", "33..."], l.trim);
    });
    b.bar([0.0, 0.0], s.bore * 0.96, z - 0.8, z - 5.4, l.metal).bore(1 + (s.bore > 4.0) as i32);
    mouth(b, s, z - 6.0);
    apart(b, new);
}

/// A ring of petals round the mouth of it. Whoever looks into the flower has other things to think of.
pub fn chrysanthemum_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.4;
    b.bar([0.0, 0.0], s.bore + 0.5, z + 1.4, z - 0.4, l.trim);
    let r = s.bore * 0.7 + 1.7;
    b.oct([0.0, 0.0], r, z - 0.4, z - 1.5, l.trim).draw(F::Ends, |t, _| {
        let (cx, cy) = ((t.w - 1) as f32 * 0.5, (t.h - 1) as f32 * 0.5);
        for v in 0..t.h {
            for u in 0..t.w {
                let (x, y) = (u as f32 - cx, cy - v as f32);
                // eight petals, and a dark line between one and the next
                let turn = (y.atan2(x) / std::f32::consts::TAU * 8.0 + 8.5).fract();
                let far = x.abs().max(y.abs());
                t.own(u, v, if far < r * 0.55 { 0 } else if (turn - 0.5).abs() > 0.27 { 1 } else if y > 0.0 { 4 } else { 3 });
            }
        }
    });
    b.bar([0.0, 0.0], s.bore * 0.86, z - 1.4, z - 2.6, l.metal).bore(1 + (s.bore > 4.0) as i32);
    mouth(b, s, z - 2.6);
    apart(b, new);
}

/// Opened out like a bell, with a row of studs round the rim, for whatever one can find to put in it.
pub fn bell_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let far = 5.0 + k.whim[1];
    let (a, c) = (s.bore * 0.5, s.bore * 0.5 + 1.3);
    b.bar([0.0, 0.0], s.bore + 0.6, z + 1.0, z - 0.4, l.trim);
    b.taper([z - 0.2, 0.0, a * 2.0 + 0.6, a * 2.0 + 0.6], [z - far, 0.0, c * 2.0, c * 2.0], l.metal);
    b.cube([0.0, 0.0, z - far - 0.4], [c * 2.0 + 0.7, c * 2.0 + 0.7, 1.4], l.trim).draw(F::Round, |t, _| { let c = t.mat.at(5); for v in 0..t.h { if v % 2 == 1 { t.put(0, v, c) } } }).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID) });
    mouth(b, s, z - far - 1.1);
    apart(b, new);
}

// ---- stocks

/// The plate on the end of a stock, as whoever carries it sees it: a pale rim above, two screws, and in the middle of it something
/// let in.
fn butt(c: Cut, look: Look) -> Cut {
    c.draw(F::Back, |t, _| {
        let (w, h) = (t.w, t.h);
        for v in 0..h {
            for u in 0..w {
                let rim = u == 0 || u == w - 1 || v == 0 || v == h - 1;
                t.own(u, v, if v == 0 { 5 } else if rim { 1 + (v * 2 < h) as i32 * 2 } else if v * 2 < h { 3 } else { 2 });
            }
        }
        if w > 2 && h > 4 {
            let m = w / 2 - (w % 2 == 0) as i32;
            for u in m..m + 1 + (w % 2 == 0) as i32 {
                t.put(u, h / 2, look.wood.at(2));
                t.put(u, h / 2 - 1, look.wood.at(3));
            }
            if h > 6 {
                t.own(m, 1, 0);
                t.own(m + (w % 2 == 0) as i32, h - 2, 0);
            }
        }
    })
}

/// Short, and cut to lie along the jaw. The brass at the end is worn to somebody's cheekbone.
pub fn cheek_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = 7.4 + k.whim[0] * 2.0;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.5], 2.9, h - 0.1), stop([0.0, y - 0.7, z + long * 0.5], 2.9, h - 0.2), stop([0.0, y - 1.9, z + long], 3.2, h + 1.0)], l.wood, |_, _| {});
    butt(b.cube_r([0.0, y - 2.0, z + long + 0.3], [3.6, h + 1.5, 1.2], [12.0, 0.0, 0.0], l.trim), l);
    if k.grade > 0 {
        b.gem(1.45, y - 1.0, z + long * 0.6, 2.0, 0.35, l.trim).print(F::Sides, 0, 0, &["ed", "dc"]);
    }
    shoulder(b, [0.0, y - 1.8, z + long + 1.0]);
    apart(b, new);
}

/// It goes down and turns under, like a wave that has thought better of it.
pub fn wave_stock(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.5], 2.9, h - 0.1), stop([0.0, y - 0.6, z + 4.0], 2.8, h - 0.2), stop([0.0, y - 2.8, z + 8.2], 2.9, 3.7), stop([0.0, y - 6.2, z + 9.6], 2.8, 3.2), stop([0.0, y - 8.2, z + 7.8], 2.6, 2.4)], l.wood, |i, c| if i == 0 { c.band(2, 1, l.trim); } else if i == 3 { c.band(1, 1, l.trim); });
    b.cube([0.0, y - 8.7, z + 6.9], [2.9, 2.0, 1.6], l.trim);
    shoulder(b, [0.0, y - 3.6, z + 10.4]);
    apart(b, new);
}

/// A drawer in it for flints, needles, a folded letter. The crest is on the lid.
pub fn box_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    b.taper([z + 9.4, y - 1.3, 3.2, h + 2.4], [z - 0.5, y, 2.9, h - 0.1], l.wood);
    b.cube([0.0, y - 1.1, z + 5.2], [3.8, 3.6, 4.6], l.dark).print(F::Sides, 0, 0, &["eddde", "d...d", "c...c", "cbbbc"]);
    b.gem(1.75, y - 1.1, z + 5.2, 1.9, 0.5, l.accent.weave(Weave::Plain));
    butt(b.cube([0.0, y - 1.3, z + 9.6], [3.6, h + 3.0, 1.0], l.trim), l);
    if k.whim[2] > 0.5 {
        b.cube([0.0, y - 0.2, z + 1.4], [3.4, h + 0.6, 1.2], l.wrap.weave(Weave::Plain));
    }
    shoulder(b, [0.0, y - 1.0, z + 10.2]);
    apart(b, new);
}

/// Sawn to length, and cord round the end where it began to open.
pub fn cedar_stock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let long = 8.0 + k.whim[1] * 1.6;
    b.taper([z + long, y - 1.5, 2.9, h + 1.0], [z - 0.5, y, 2.8, h - 0.2], l.wood).draw(F::Back, |t, _| {
        // one can count how old it was
        let (cx, cy) = ((t.w - 1) / 2, t.h / 2);
        for v in 0..t.h { for u in 0..t.w { let far = (u - cx).abs().max((v - cy).abs()); t.own(u, v, [1, 4, 2, 4][far.min(3) as usize]) } }
    });
    for q in [0.25, 0.8] {
        b.cube([0.0, y - 1.5 * q, z + long * q], [3.3, h + 0.5 + q, 1.5], l.wrap.weave(Weave::Plain));
    }
    if k.whim[3] > 0.5 {
        butt(b.cube([0.0, y - 1.5, z + long + 0.2], [3.1, h + 1.4, 0.6], l.trim), l);
    }
    shoulder(b, [0.0, y - 1.2, z + long + 0.4]);
    apart(b, new);
}

// ---- grips

/// The handle of a sword, more or less: ray skin, crossed cord, and a cap.
pub fn sword_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 24.0 + k.whim[2] * 6.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.9, 7.6, 3.6], l.wrap.weave(Weave::Plain)).draw(F::Sides, |t, _| laced_up(t, l.accent)).draw(F::Ends, |t, _| laced_up(t, l.accent));
        b.cube([0.0, y + 0.5, z], [3.4, 1.0, 4.2], l.trim);
        b.cube([0.0, y - 7.4, z], [3.4, 1.4, 4.2], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// The neck of the stock itself, swept down like a gull's wing, and lacquered to the end.
pub fn gull_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 30.0 + k.whim[2] * 6.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y + 1.2, z], 3.0, 4.2), stop([0.0, y - 2.4, z - 0.2], 2.8, 3.4), stop([0.0, y - 5.8, z + 0.5], 2.9, 3.6), stop([0.0, y - 7.6, z + 1.4], 2.9, 4.2)], l.wood, |_, _| {});
        b.cube_r([0.0, y - 8.0, z + 1.5], [3.3, 1.1, 4.7], [-20.0, 0.0, 0.0], l.trim);
        if k.grade > 1 {
            b.gem(1.3, y - 4.6, z + 0.2, 1.5, 0.35, l.trim);
        }
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Three knuckles of bamboo. It is hollow, and there is something in it.
pub fn knuckle_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 20.0 + k.whim[2] * 6.0);
    let cane = l.wrap.weave(Weave::Plain).grain(0.4);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.9, 8.0, 3.3], cane);
        for h in [-0.6, -3.4, -6.2] {
            b.cube([0.0, y + h, z], [3.4, 0.9, 3.8], cane.toned(1.25, 1.0));
            b.cube([0.0, y + h - 0.8, z], [3.1, 0.7, 3.5], cane.toned(0.65, 1.0));
        }
        b.cube([0.0, y - 7.6, z], [3.2, 0.9, 3.6], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Bound in hemp from top to bottom, and the end tucked in.
pub fn hemp_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 22.0 + k.whim[2] * 6.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        // turn upon turn, each with the light on its upper side
        b.cube([0.0, y - 3.4, z], [2.9, 8.2, 3.7], l.wrap.weave(Weave::Plain)).draw(F::Round, |t, _| for v in 0..t.h { for u in 0..t.w { t.own(u, v, if (v * 2 + u / 2) % 4 < 2 { 4 } else { 2 } - (v * 2 > t.h) as i32) } });
        b.cube([0.0, y - 5.6, z], [3.2, 1.0, 4.0], l.accent.weave(Weave::Plain));
        b.cube([0.0, y - 7.6, z], [3.2, 0.9, 4.0], l.trim);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

// ---- match, powder and shot

/// Two yards of slow match in a coil on the left cheek. It smells of vinegar and saltpetre.
pub fn match_coil(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.flank[0] - 0.35, s.flank[1] + 0.8, s.flank[2] + 2.4);
    let cord = if k.whim[2] < 0.6 { l.wrap } else { l.accent }.weave(Weave::Plain);
    b.plate(x, y + 2.0, z + 3.6, &["..4443..", ".4....3.", "4.4333.2", "4.3..2.2", "3.3..2.2", "3.2221.2", ".2....1.", "..2211.."], cord);
    b.cube([x + 0.1, y - 0.2, z + 0.4], [0.9, 1.2, 1.2], l.trim);
    b.plate(x - 0.1, y - 5.8, z + 1.0, &["3.", "3.", ".2", ".2"], cord);
    apart(b, new);
}

/// A gourd, lacquered, with a gold stopper. The other one, with the drink in it, is on his belt; he has only once been wrong.
pub fn powder_gourd(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], x) = (s.well, s.wide * 0.5 + 0.7);
    let skin = l.wood.weave(Weave::Plain).toned(1.05, 1.0);
    let (z, y) = (z - 1.0, y + 0.8);
    b.cube([x - 0.5, y + 0.3, z], [1.4, 0.7, 0.9], l.trim);
    b.on(Bone::Charm, |b| {
        b.plate(x - 0.2, y + 0.3, z + 0.5, &["3", "2", "3"], l.wrap.weave(Weave::Plain));
        b.cube([x, y - 2.9, z], [0.9, 0.9, 0.9], l.trim);
        b.cube([x, y - 4.2, z], [2.0, 2.0, 2.0], skin);
        b.cube([x, y - 5.4, z], [1.6, 0.7, 1.6], l.trim);
        b.cube([x, y - 7.1, z], [3.0, 2.9, 3.0], skin).draw(F::Round, |t, _| { t.lift(0, 0, 1); t.own(1, 1, 5); });
        b.cube([x, y - 8.7, z], [2.0, 0.6, 2.0], skin.toned(0.8, 1.0));
    });
    b.swings(Bone::Charm, [x, y, z], [1.0, 0.0, 0.0], 30.0);
    apart(b, new);
}

/// Five little tubes of bamboo, each with its powder and its ball: a morning's work, done the evening before.
pub fn shot_tubes(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.flank[0] - 0.7, s.flank[1] - 0.2, s.flank[2] + 2.6);
    let n = 4 + (k.whim[0] * 1.99) as i32;
    let wide = n as f32 * 1.7;
    b.cube([x + 0.3, y - 0.6, z], [1.2, 1.4, wide + 0.8], l.dark);
    for i in 0..n {
        let q = z + wide * 0.5 - 0.85 - i as f32 * 1.7;
        b.cube([x - 0.2, y - 0.4, q], [1.3, 4.2, 1.3], l.accent.weave(Weave::Plain).grain(0.3));
        b.cube([x - 0.2, y + 2.0, q], [1.5, 0.8, 1.5], if i % 2 == 0 { l.trim } else { l.dark });
    }
    apart(b, new);
}

// ---- to look along

/// The front sight: a post on the barrel near its end, with a bead on it exactly as high as the back sight is.
fn front_post(b: &mut Bench, s: &Seat, eye: f32, mat: Mat, bead: Mat) {
    let top = s.bore * 0.56;
    let z = s.nose + 3.6;
    b.cube([0.0, (top + eye - 0.6) * 0.5, z], [0.8, (eye - top + 0.6).max(0.6), 1.3], mat);
    b.cube([0.0, eye - 0.05, z], [0.55, 0.7, 0.6], bead);
}

/// Three blocks of brass, each with a hole or a groove for a different distance. The third was only ever used once.
pub fn block_sights(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 1.5);
    b.both(|b| { b.cube([0.7, y + 0.8, z - 0.8], [0.6, 1.9, 1.5], l.trim); });
    b.cube([0.0, y + 0.4, z - 0.8], [1.0, 1.0, 1.5], l.trim);
    front_post(b, s, eye, l.trim, l.accent);
    sighted(b, s, eye);
    apart(b, new);
}

/// A fan, half open, in gilt. One looks over the third rib.
pub fn fan_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 2.7);
    b.cube([0.0, y + 0.2, z - 0.8], [1.6, 0.9, 1.3], l.trim);
    b.plate_at([-3.5, y + 4.4, z - 0.8], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[".44...44.", "4324.4234", ".3234323.", "..32323..", "...222..."], l.trim);
    b.plate_at([-1.5, y + 2.6, z - 0.7], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["x.x", ".x."], l.trim);
    front_post(b, s, eye, l.trim, l.accent);
    sighted(b, s, eye);
    apart(b, new);
}

/// A tower of three storeys, each with a window: fifty paces, a hundred, and a hope.
pub fn pagoda_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 2.0);
    for (h, w) in [(0.0, 3.0), (2.0, 2.4), (4.0, 1.8)] {
        b.cube([0.0, y + h + 0.6, z - 1.0], [w - 0.8, 1.6, 1.2], l.accent).print(F::Ends, ((w - 1.0) * 0.5) as i32, 0, &["#"]);
        b.cube([0.0, y + h + 1.5, z - 1.0], [w + 0.5, 0.5, 2.0], l.trim);
    }
    b.cube([0.0, y + 6.3, z - 1.0], [0.5, 1.2, 0.5], l.trim);
    front_post(b, s, eye, l.trim, l.accent);
    sighted(b, s, eye);
    apart(b, new);
}

// ---- what lies under the barrel

/// Where wood goes under a barrel: from the frame to where, and how high its top and its foot are.
fn bed(s: &Seat) -> (f32, f32, f32, f32) {
    let top = -s.bore * 0.16;
    (s.face + 0.2, s.nose, top, rod_y(s) - 1.0)
}

/// Wood all the way, lacquered, with bands of gold where the pins go through.
pub fn full_stocking(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let end = (nose + 5.0).min(from - 8.0);
    let (w, mid) = (s.wide - 0.2, (from + end) * 0.5);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, (top + foot) * 0.5, from], w, top - foot), stop([0.0, (top + foot) * 0.5, mid], w - 0.4, top - foot - 0.2), stop([0.0, (top + foot + 0.3) * 0.5, end], w - 0.7, top - foot - 0.7)], l.wood, |_, _| {});
    let n = 3 + (k.whim[1] * 1.99) as i32;
    for i in 0..n {
        let z = from - 2.6 - (from - end - 3.6) * i as f32 / (n - 1) as f32;
        b.cube([0.0, (top + foot) * 0.5, z], [w + 0.25, top - foot + 0.3, 1.0], l.trim);
    }
    if k.grade > 0 {
        b.gem(w * 0.5 - 0.1, (top + foot) * 0.5, from - (from - end) * 0.42, 1.8, 0.4, l.trim).print(F::Sides, 0, 0, &["ed", "dc"]);
    }
    b.at.fore = Some(([0.0, foot, from - 6.0].into(), Palm::Under));
    b.at.sling = Some([[0.0, foot, end + 2.0].into(), [0.0, s.tail[1] - 2.0, s.tail[0] + 4.0].into()]);
    apart(b, new);
}

/// Half as much, wound with cord where the hand goes.
pub fn half_stocking(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let end = (from - 9.5 - k.whim[1] * 2.0).max(nose + 3.0);
    let w = s.wide - 0.3;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, (top + foot) * 0.5, from], w, top - foot), stop([0.0, (top + foot) * 0.5, end + 2.0], w - 0.2, top - foot - 0.1), stop([0.0, (top + foot) * 0.5 + 0.5, end], w - 0.8, top - foot - 1.2)], l.wood, |_, _| {});
    b.cube([0.0, (top + foot) * 0.5, from - 4.4], [w + 0.4, top - foot + 0.5, 5.0], l.wrap.weave(Weave::Plain)).draw(F::Round, |t, _| for u in 0..t.w { for v in 0..t.h { t.lift(u, v, [1, -1][(u & 1) as usize]) } });
    for z in [from - 1.6, from - 7.2] {
        b.cube([0.0, (top + foot) * 0.5, z], [w + 0.6, top - foot + 0.7, 0.8], l.trim);
    }
    b.at.fore = Some(([0.0, foot - 0.2, from - 4.4].into(), Palm::Under));
    apart(b, new);
}

/// The head of a spear with two arms, folded out from under the muzzle.
pub fn cross_spear(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let (end, w) = ((from - 8.0).max(nose + 6.0), s.wide - 0.3);
    b.cube([0.0, (top + foot) * 0.5, (from + end) * 0.5], [w, top - foot, from - end], l.wood);
    b.cube([0.0, (top + foot) * 0.5, end], [w + 0.4, top - foot + 0.5, 1.2], l.trim);
    let (z, y) = (nose + 6.0, foot - 0.9);
    b.cube([0.0, y + 0.4, z - 0.6], [1.9, 2.2, 2.6], l.trim);
    b.bar([0.0, y], 1.2, z + 1.0, z - 4.0, l.dark);
    let long = if k.whim[0] > 0.5 { 3 } else { 0 };
    let row = |r: &str| r.chars().skip(long).collect::<String>();
    let v: Vec<String> = ["....35............", "...235............", "44445555555555555.", "222222233333222235", "...234............", "....24............"].iter().map(|r| row(r)).collect();
    let v: Vec<&str> = v.iter().map(|r| r.as_str()).collect();
    b.plate(0.0, y + 3.0, z - 3.0, &v, l.blade);
    b.at.edge = Some([[0.0, y, z - 3.0].into(), [0.0, y, z - 3.0 - v[3].len() as f32].into()]);
    b.at.fore = Some(([0.0, foot, (from + end) * 0.5].into(), Palm::Under));
    apart(b, new);
}

/// Two sticks tied at the top. One leans it on them, and on nothing else.
pub fn bamboo_rest(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let (end, w) = ((from - 8.6).max(nose + 6.0), s.wide - 0.4);
    let cane = l.wood.weave(Weave::Plain);
    b.cube([0.0, (top + foot) * 0.5, (from + end) * 0.5], [w, top - foot, from - end], l.wood);
    let z = (nose + 6.6).min(end - 0.6);
    b.cube([0.0, foot + 0.4, z], [2.6, 2.4, 2.2], l.wrap);
    let (out, down) = (4.0 + k.whim[0] * 1.4, 12.0);
    b.both(|b| {
        b.rod([0.4, foot + 0.6, z], [out, foot - down, z - 2.4], 1.3, false, cane);
        for q in [0.4f32, 0.75] {
            let p = Vec3::new(0.4, foot + 0.6, z).lerp(Vec3::new(out, foot - down, z - 2.4), q);
            b.cube([p.x, p.y, p.z], [1.8, 0.7, 1.8], l.trim);
        }
        b.cube([out, foot - down, z - 2.4], [1.7, 1.2, 1.7], l.dark);
    });
    b.at.fore = Some(([0.0, foot, (from + end) * 0.5].into(), Palm::Under));
    apart(b, new);
}

// ------------------------------------------------------------- the House of Sethar: guns
//
// Slender things for the desert, with somebody's whole dowry let into the wood; and at hip height the sun itself, thinned
// with naphtha or put through a lens.

/// Rings of different stuff one inside another on a painting, from the middle outward: up to how far from it, and of what.
fn rings(t: &mut Tile, v: &[(f32, Mat)]) {
    let (cx, cy) = ((t.w - 1) as f32 * 0.5, (t.h - 1) as f32 * 0.5);
    for y in 0..t.h {
        for x in 0..t.w {
            let (a, b) = ((x as f32 - cx).abs(), (y as f32 - cy).abs());
            // eight-sided, like the thing it is painted on
            let far = a.max(b).max((a + b) * 0.72);
            if let Some((_, m)) = v.iter().find(|q| far <= q.0) {
                let step = 3 + ((x * 7 + y * 13 + (x * y) % 5) % 3) - 1 + if y as f32 + 1.0 < cy { 1 } else { 0 } - if y as f32 - 2.0 > cy { 1 } else { 0 };
                t.put(x, y, m.at(step));
            }
        }
    }
}
/// The same, drawn with a steady hand: every ring as light as the light makes it there, and no square of it otherwise.
fn discs(t: &mut Tile, v: &[(f32, Mat)]) {
    let (cx, cy) = ((t.w - 1) as f32 * 0.5, (t.h - 1) as f32 * 0.5);
    for y in 0..t.h {
        for x in 0..t.w {
            let (a, b) = ((x as f32 - cx).abs(), (y as f32 - cy).abs());
            let far = a.max(b).max((a + b) * 0.72);
            if let Some((_, m)) = v.iter().find(|q| far <= q.0) {
                let down = (y as f32 - cy) / (cy + 0.5);
                t.put(x, y, m.at(if down < -0.35 { 4 } else if down < 0.35 { 3 } else { 2 }));
            }
        }
    }
}
/// Drawn on already: whatever else is laid over the thing leaves this face alone.
fn sealed(t: &mut Tile, _: &mut crate::dice::Dice) {
    for v in 0..t.h {
        for u in 0..t.w {
            let c = t.get(u, v);
            t.put(u, v, c);
        }
    }
}
/// What whoever carries it looks at all day: a plate let into the end of the butt, with a stone in it.
const BOSS: [&str; 6] = ["...", "ccc", "cvc", "cvc", "ccc", "..."];
/// Horn, black and polished, as dark as whatever else is dark on the thing it goes on.
fn horn(b: &Bench) -> Mat {
    b.look.dark.toned(1.45, 1.0).weave(Weave::Grain).sheen(0.4)
}
/// Eight corners about a point, `r` to the flats: across and up, or along and up.
fn round8(c: [f32; 2], r: f32) -> [[f32; 2]; 8] {
    let q = r * 0.4142;
    [[-q, r], [q, r], [r, q], [r, -q], [q, -r], [-q, -r], [-r, -q], [-r, q]].map(|p| [p[0] + c[0], p[1] + c[1]])
}
/// Rays round something that looks forward: `n` of them, from `r` outward, each so many squares long, leaving out those that
/// `skip` says are in the way.
fn rays(b: &mut Bench, z: f32, r: f32, n: i32, row: &[&str], mat: Mat, skip: impl Fn(f32) -> bool) {
    for i in 0..n {
        let deg = 360.0 * i as f32 / n as f32;
        if skip(deg) {
            continue;
        }
        let (s, c) = deg.to_radians().sin_cos();
        let (out, side) = (Vec3::new(s, c, 0.0), Vec3::new(c, -s, 0.0));
        let h = row.len() as f32;
        b.plate_at((out * r - side * h * 0.5 + Vec3::Z * z).into(), out.into(), side.into(), row, mat);
    }
}

/// What the frames of the slender ones leave behind.
fn slender_seat(s: &mut Seat, nose: f32, bore: f32, wide: f32, under: f32) {
    *s = Seat {
        nose, face: nose, chin: [nose, -bore * 0.3], tail: [9.0, -2.5, 3.2], hand: [6.2, under + 0.5], well: [-1.6, under], crown: [5.2, -4.0, bore * 0.7 + 0.3],
        flank: [wide * 0.5, -2.4, -4.6], wide, port: [wide * 0.5, 0.6, -1.0], bore,
    };
}

/// A flint in the jaws of a ram, and all of the works on the outside where the sand can be blown off them.
pub fn ram_lock(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (w, bore, under) = (3.2, 2.6, -4.3);
    let inlay = [[".ccc.", "ccvcc", ".ccc."], ["ccccc", ".....", "....."]][(k.whim[1] * 1.99) as usize];
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.5, 9.2], 2.6, 3.2), stop([0.0, -2.5, 4.6], 3.0, 3.9), stop([0.0, -2.35, -1.0], w, 3.9), stop([0.0, -2.0, -7.4], 3.1, 3.5)], l.wood, |i, c| if i == 0 { c.print(F::Sides, 0, 1, &inlay); });
    b.bar([0.0, 0.0], bore + 0.5, 5.2, -7.8, l.metal);
    b.bar([0.0, 0.0], bore + 0.9, 5.6, 4.4, l.trim);
    let x = w * 0.5;
    b.cube([x + 0.15, -2.3, -0.4], [0.7, 2.4, 8.6], l.metal).print(F::R, 0, 0, &["g.......g"]);
    let px = x + 1.0;
    // pan, spring, and the steel that the flint strikes
    b.cube([px - 0.2, 0.1, -3.2], [2.1, 0.9, 2.6], l.trim);
    b.plate(px, -0.6, -1.0, &["12223", "....2", "1122."], l.metal.toned(0.7, 0.9));
    b.on(Bone::Cover, |b| { b.cube_r([px, 1.9, -4.0], [1.5, 3.2, 0.7], [-8.0, 0.0, 0.0], l.blade); });
    b.swings(Bone::Cover, [px, 0.5, -4.3], [1.0, 0.0, 0.0], -60.0);
    b.on(Bone::Hammer, |b| {
        let p = |z: f32, y: f32, d: f32| stop([px, y, z], 1.0, d);
        chain(b, [1.0, 0.0, 0.0], &[p(1.4, -2.2, 1.9), p(2.8, 0.0, 1.5), p(2.4, 2.2, 1.6), p(0.6, 3.3, 2.0)], l.metal, |_, _| {});
        // the head: two jaws with a stone between them, and a horn curled over the ear
        b.cube([px, 3.3, -0.9], [1.5, 0.8, 2.6], l.metal);
        b.cube([px, 1.6, -0.9], [1.5, 0.7, 2.2], l.metal);
        b.cube([px, 2.45, -1.6], [1.1, 0.9, 2.6], l.dark.toned(1.7, 0.6));
        b.plate(px + 0.6, 5.6, 3.4, &["344.", "4.44", "4..4", ".34."], l.accent);
    });
    b.swings(Bone::Hammer, [px, -1.8, 1.6], [1.0, 0.0, 0.0], 50.0);
    b.at.hammer = Some([px, 4.2, 1.6].into());
    trigger(b, under + 0.2, 3.2, l.trim, &["....2", "2...1", ".21.2", "...1."], l.trim);
    b.at.sling = Some([[0.0, under, -5.0].into(), [0.0, -5.0, 16.0].into()]);
    slender_seat(s, -7.6, bore, w, under);
    apart(b, new);
}

/// The sun in its boat goes round once, and there is fire where it meets the stone.
pub fn sun_wheel_lock(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (w, bore, under) = (3.2, 2.6, -4.4);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.5, 9.2], 2.6, 3.2), stop([0.0, -2.5, 4.6], 3.0, 4.0), stop([0.0, -2.4, -1.0], w, 4.0), stop([0.0, -2.0, -7.4], 3.1, 3.5)], l.wood, |i, c| if i == 0 { c.band(1, 1, l.metal).band(3, 1, l.trim); });
    b.bar([0.0, 0.0], bore + 0.5, 5.2, -7.8, l.metal);
    b.bar([0.0, 0.0], bore + 0.9, 5.6, 4.4, l.trim);
    let x = w * 0.5;
    b.cube([x + 0.1, -2.0, -1.2], [0.6, 2.0, 9.0], l.metal);
    let c = [0.6f32, -1.9f32];
    b.slab(&round8(c, 2.9), x + 0.1, x + 1.1, l.metal).draw(F::R, |t, _| discs(t, &[(1.6, l.trim)]));
    b.gem(x + 0.7, c[1], c[0], 1.5, 0.6, l.accent);
    // its rays, on the outer face
    let n = 8;
    for i in 0..n {
        let a = (360.0 / n as f32 * i as f32 + 22.5).to_radians();
        let d = Vec3::new(0.0, a.sin(), -a.cos());
        if d.y > 0.8 {
            continue;
        }
        b.plate_at((Vec3::new(x + 0.75, c[1], c[0]) + d * 2.7 + Vec3::new(0.0, d.z, -d.y) * -0.5).into(), d.into(), Vec3::new(0.0, d.z, -d.y).into(), &["34"], l.metal);
    }
    let px = x + 0.9;
    b.cube([px - 0.1, 1.2, 0.2], [1.9, 0.9, 2.6], l.trim);
    b.on(Bone::Cover, |b| { b.cube([px, 1.85, 0.3], [1.7, 0.4, 2.2], l.metal); });
    b.slides(Bone::Cover, [0.0, 0.0, -2.0]);
    b.on(Bone::Hammer, |b| {
        let p = |z: f32, y: f32, d: f32| stop([px, y, z], 1.0, d);
        chain(b, [1.0, 0.0, 0.0], &[p(-5.0, -2.2, 1.5), p(-5.6, 0.6, 1.2), p(-4.6, 3.2, 1.2), p(-2.2, 4.0, 1.3), p(-0.4, 3.2, 1.4)], l.metal, |_, _| {});
        b.cube_r([px, 2.6, 0.0], [1.2, 1.4, 1.1], [30.0, 0.0, 0.0], l.accent);
        b.plate(px, 6.6, -2.6, &["3.3", ".4.", "3.3"], l.trim);
    });
    b.swings(Bone::Hammer, [px, -2.2, -5.0], [1.0, 0.0, 0.0], -50.0);
    b.at.hammer = Some([px, 4.6, -2.4].into());
    trigger(b, under + 0.2, 3.4, l.trim, &["....2", "2...1", ".21.2", "...1."], l.trim);
    b.at.sling = Some([[0.0, under, -5.0].into(), [0.0, -5.0, 16.0].into()]);
    slender_seat(s, -7.6, bore, w, under);
    apart(b, new);
}

/// Somebody has seen a rifle with a bolt, and thought: yes, but not in that colour.
pub fn desert_bolt(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (w, bore, under) = (3.2, 2.6, -4.4);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.6, 9.4], 2.6, 3.0), stop([0.0, -2.6, 5.0], 3.0, 3.6), stop([0.0, -2.6, -7.0], w, 3.6)], l.wood, |_, _| {});
    b.cube([0.0, -0.1, -1.4], [w - 0.3, 2.9, 12.4], l.metal).print(F::R, 4, 0, &["####", "#gg#"]).print(F::L, 1, 1, &["cccccccccc"]);
    b.cube([0.0, 1.5, -5.0], [2.2, 0.6, 5.0], l.trim);
    b.cube([0.0, 1.5, 3.4], [2.2, 0.6, 2.4], l.trim);
    b.on(Bone::Bolt, |b| {
        b.bar([0.0, 0.5], 1.7, 8.6, -1.4, l.blade);
        b.bar([0.0, 0.5], 2.1, 9.2, 8.0, l.trim);
        b.rod([1.0, 0.6, 5.4], [3.6, -0.6, 5.6], 0.9, false, l.blade);
        b.cube_r([4.0, -0.9, 5.6], [1.6, 1.6, 1.6], [45.0, 0.0, 0.0], l.accent);
        b.at.bolt = Some([4.0, -0.9, 5.6].into());
    });
    b.join(Joint { bone: Bone::Bolt, pivot: Vec3::new(0.0, 0.5, 5.6), axis: Vec3::NEG_Z, turn: -60.0, slide: Vec3::new(0.0, 0.0, 5.0), on: Bone::Body });
    b.cube([0.0, -4.6, -1.8], [2.4, 0.7, 5.6], l.metal);
    b.gem(w * 0.5 - 0.1, -2.7, 4.4, 1.7, 0.4, l.trim);
    trigger(b, under + 0.1, 3.2, l.trim, &["....2", "2...1", ".21.2", "...1."], l.trim);
    b.at.gate = Some([0.0, 2.0, -0.6].into());
    b.at.sling = Some([[0.0, under, -5.4].into(), [0.0, -5.0, 16.0].into()]);
    slender_seat(s, -7.2, bore, w, under);
    s.crown = [4.4, 2.4, 1.8];
    s.port = [1.6, 0.8, -1.4];
    apart(b, new);
}

// ---- barrels

/// A rod under it only if it is loaded from the front.
fn rod_if(b: &mut Bench, s: &Seat, k: &Spec, from: f32, end: f32, at: &[f32]) {
    if k.action == Action::Muzzle {
        let l = b.look;
        thimbles(b, s, at, l.trim);
        ramrod(b, s, from - 1.0, end, l.wood, l.metal);
    }
}

/// As long as a camel's neck, in bands of gold, one for each time it has crossed.
pub fn caravan_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.4).clamp(18.0, 34.5));
    b.bar([0.0, 0.0], s.bore * 0.92, from, end, l.dark.toned(1.35, 0.9));
    let n = 5 + (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        let z = from - 2.4 - (from - end - 5.0) * i as f32 / (n - 1) as f32;
        b.bar([0.0, 0.0], s.bore * 0.92 + 0.8, z, z - 1.4, l.metal);
        if i % 2 == 0 {
            b.bar([0.0, 0.0], s.bore * 0.92 + 0.5, z - 1.5, z - 2.2, l.trim);
        }
    }
    let span = from - end;
    rod_if(b, s, k, from, end + 2.0, &[from - span * 0.3, from - span * 0.62, end + 4.6]);
    s.nose = end;
    apart(b, new);
}

/// A bundle of papyrus in metal: one great stalk, four small, tied in three places.
pub fn papyrus_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.2).clamp(15.0, 36.0));
    b.bar([0.0, 0.0], s.bore * 0.86, from, end, l.metal);
    let q = s.bore * 0.52;
    for (i, c) in [[q, q], [-q, q], [q, -q], [-q, -q]].into_iter().enumerate() {
        b.bar(c, 1.0, from - 0.2, end + 2.6 - (i % 2) as f32 * 0.8, if i < 2 { l.trim } else { l.trim.toned(0.85, 1.0) });
    }
    let span = from - end;
    let n = 3 + (k.whim[0] * 1.99) as i32;
    for i in 0..n {
        let z = from - 1.8 - (span - 7.0) * i as f32 / (n - 1) as f32;
        b.bar([0.0, 0.0], s.bore + 1.6, z, z - 1.5, l.metal);
        b.bar([0.0, 0.0], s.bore + 1.3, z - 1.4, z - 2.1, l.accent);
    }
    let was = s.bore;
    s.bore += 0.7;
    rod_if(b, s, k, from, end + 1.6, &[from - span * 0.4, end + 5.0]);
    s.bore = was + 0.5;
    s.nose = end;
    apart(b, new);
}

/// Four flat sides that draw together toward the end, written on from top to bottom. It says who will be sorry.
pub fn obelisk_barrel(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.3, s.nose - (k.long * 1.16).clamp(15.0, 34.0));
    let thick = s.bore + 1.3;
    // signs cut into it, five wide and three high, every stroke a square thick, and few enough of them to be looked at:
    // reeds, a name in its ring, a hill, a bead, a pair of horns, a road
    let signs = [["#.#.#", "#.#.#", "#.#.#"], ["#####", "#...#", "#####"], ["..#..", ".#.#.", "#####"], ["..#..", ".#.#.", "..#.."], ["#...#", ".#.#.", "..#.."], ["#####", ".....", "#####"]];
    let ink = if l.metal.apart(&l.dark) > 0.14 { "h" } else { "d" };
    let many = ((from - end) as usize).saturating_sub(5) / 8;
    let first = (k.whim[2] * 6.0) as usize;
    let cut = [0, 1, 2].map(|r| (0..many).map(|i| signs[(first + i * 5) % 6][r]).collect::<Vec<_>>().join("...").replace('#', ink));
    let cut = [cut[0].as_str(), cut[1].as_str(), cut[2].as_str()];
    b.taper([from, 0.0, thick, thick], [end, 0.0, thick - 1.4, thick - 1.4], l.metal).write(F::Sides, 4, (thick > 5.4) as i32, &cut).draw(F::Sides, sealed);
    b.cube([0.0, 0.0, from - 1.2], [thick + 0.9, thick + 0.9, 1.5], l.trim);
    b.cube([0.0, 0.0, from - 2.6], [thick + 0.4, thick + 0.4, 0.9], l.metal);
    b.cube([0.0, 0.0, end + 0.9], [thick - 0.7, thick - 0.7, 1.4], l.trim);
    let was = s.bore;
    s.bore += 0.2;
    let span = from - end;
    rod_if(b, s, k, from, end + 1.4, &[from - span * 0.36, end + 4.4]);
    s.bore = was - 0.2;
    s.nose = end;
    apart(b, new);
}

// ---- mouths

/// Two plain rings. Whoever ordered it had already spent it all.
pub fn ringed_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.8;
    b.bar([0.0, 0.0], s.bore + 1.0, z, z - 1.3, l.metal);
    b.bar([0.0, 0.0], s.bore + 0.4, z - 1.2, z - 2.2, l.trim);
    b.bar([0.0, 0.0], s.bore + 1.3, z - 2.1, z - 3.6, l.metal).bore(1);
    mouth(b, s, z - 3.6);
    apart(b, new);
}

/// The head of a papyrus, open: striped outside, and night within.
pub fn papyrus_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, a) = (s.nose + 1.6, s.bore + 0.4);
    let far = 4.4 + k.whim[1] * 1.4;
    for (i, m) in [l.trim, l.metal, l.accent].into_iter().enumerate() {
        b.bar([0.0, 0.0], a + 0.3, z - i as f32 * 0.7, z - 0.7 - i as f32 * 0.7, m);
    }
    let wide = a + 2.8;
    b.taper([z - 2.0, 0.0, a, a], [z - 2.0 - far, 0.0, wide, wide], l.metal).draw(F::Flanks, |t, _| { for v in 0..t.h { if v % 2 == 1 { for u in 0..t.w { if let Some(k) = t.step(u, v) { t.put(u, v, l.trim.at(k)) } } } } }).draw(F::Top, |t, _| { for v in 0..t.h { if v % 2 == 1 { for u in 0..t.w { if let Some(k) = t.step(u, v) { t.put(u, v, l.trim.at(k)) } } } } });
    b.cube([0.0, 0.0, z - 2.4 - far], [wide + 0.6, wide + 0.6, 0.9], l.metal).draw(F::Front, |t, _| { t.rect(1, 1, t.w - 2, t.h - 2, crate::paint::VOID) });
    mouth(b, s, z - 2.8 - far);
    apart(b, new);
}

/// She rears up over the end of it with her hood spread. The other end of her is in the wood somewhere.
pub fn cobra_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, r) = (s.nose + 2.2, s.bore * 0.7);
    b.bar([0.0, 0.0], s.bore + 0.9, z, z - 2.0, l.metal);
    // the hood, seen best by whoever is in front of it
    b.plate_at([-4.5, r + 5.2, z - 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["..34443..", ".3ddddd3.", "3dcvcvcd3", "3dcvcvcd3", "3dcccccd3", ".3dcccd3.", "..33333.."], l.metal);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, r - 0.2, z + 3.4], 1.6, 1.4), stop([0.0, r + 1.0, z + 0.6], 1.9, 1.6), stop([0.0, r + 3.6, z - 0.4], 2.0, 1.8), stop([0.0, r + 4.8, z - 2.2], 2.4, 1.8), stop([0.0, r + 4.4, z - 4.6], 1.9, 1.3)], l.metal, |i, c| if i % 2 == 0 { c.band(1, 1, l.trim); });
    b.gem(1.05, r + 5.2, z - 2.8, 0.9, 0.3, l.accent);
    b.plate(0.0, r + 5.5, z - 4.3, &["..v", "vv.", "..v"], l.accent);
    b.bar([0.0, 0.0], s.bore + 0.4, z - 1.9, z - 4.4, l.trim).bore(1);
    mouth(b, s, z - 4.4);
    apart(b, new);
}

/// It comes out where the face of the sun has its mouth.
pub fn sun_mouth(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 1.2;
    let r = s.bore * 0.7 + 1.8;
    b.bar([0.0, 0.0], s.bore + 0.6, z + 1.6, z - 0.2, l.trim);
    b.oct([0.0, 0.0], r, z - 0.2, z - 1.4, l.metal).draw(F::Ends, |t, _| discs(t, &[(1.2, l.accent), (2.2, l.metal), (3.2, l.trim)]));
    let n = if k.whim[2] > 0.5 { 12 } else { 8 };
    rays(b, z - 0.8, r - 0.3, n, &["443"], l.metal, |_| false);
    b.bar([0.0, 0.0], s.bore + 0.2, z - 1.3, z - 2.8, l.metal).bore(1);
    mouth(b, s, z - 2.8);
    apart(b, new);
}

/// A lion with his mouth open. People used to drink from him.
pub fn lion_mouth(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, w) = (s.nose + 2.6, s.bore + 2.0);
    // mane, face, muzzle, one in front of another
    b.cube_r([0.0, 0.2, z - 0.9], [w + 0.9, w + 0.9, 1.6], [0.0, 0.0, 45.0], l.accent);
    b.cube([0.0, 0.2, z - 0.8], [w + 2.0, w + 2.0, 1.9], l.metal.toned(0.8, 1.0).weave(Weave::Ribs));
    b.cube([0.0, 0.5, z - 2.4], [w + 0.2, w + 0.2, 1.8], l.metal).print(F::Front, 0, 1, &["#...#"]);
    b.both(|b| { b.cube([w * 0.5 + 0.2, w * 0.5 + 0.8, z - 1.8], [1.2, 1.3, 1.0], l.metal); });
    b.cube([0.0, 0.6, z - 4.0], [w - 1.4, 1.4, 2.0], l.metal);
    b.cube([0.0, -1.7, z - 3.4], [w - 1.6, 0.8, 2.6], l.metal);
    b.both(|b| { b.cube([w * 0.5 - 1.1, -0.3, z - 4.7], [0.6, 1.0, 0.5], ALABASTER); });
    b.bar([0.0, -0.5], s.bore * 0.8, z - 2.0, z - 3.9, l.dark).bore(1);
    mouth(b, s, z - 5.0);
    apart(b, new);
}

// ---- butts

/// Broad and hollow at the end, like the tail of a fish, with an eye of glaze on either side.
pub fn fishtail_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let (long, wide) = (9.6 + k.whim[1] * 1.6, 8.0);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.5], 2.5, h - 0.1), stop([0.0, y - 1.5, z + long * 0.42], 2.4, 2.8), stop([0.0, y - 3.0, z + long], 2.8, wide)], l.wood, |i, c| if i == 1 { c.band(0, 1, l.metal); });
    // the two points of the tail
    b.hull([[-1.3, y + 0.0, z + long + 2.6], [1.3, y + 0.0, z + long + 2.6], [1.3, y + 1.5, z + long + 2.8], [-1.3, y + 1.5, z + long + 2.8], [-1.45, y - 2.6, z + long - 0.1], [1.45, y - 2.6, z + long - 0.1], [1.45, y + 1.1, z + long - 0.1], [-1.45, y + 1.1, z + long - 0.1]], l.metal);
    b.hull([[-1.3, y - 7.7, z + long + 2.4], [1.3, y - 7.7, z + long + 2.4], [1.3, y - 6.2, z + long + 2.2], [-1.3, y - 6.2, z + long + 2.2], [-1.45, y - 7.1, z + long - 0.1], [1.45, y - 7.1, z + long - 0.1], [1.45, y - 3.4, z + long - 0.1], [-1.45, y - 3.4, z + long - 0.1]], l.metal);
    b.gem(1.2, y - 2.6, z + long * 0.74, 2.2, 0.4, l.accent).inlay(F::Sides, 1, l.trim);
    shoulder(b, [0.0, y - 2.6, z + long + 1.4]);
    apart(b, new);
}

/// Bent down and up again, so that it goes under the arm of somebody sitting a camel.
pub fn camel_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    let dip = 3.0 + k.whim[0] * 1.0;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y, z - 0.5], 2.5, h - 0.1), stop([0.0, y - dip * 0.7, z + 3.6], 2.3, 2.6), stop([0.0, y - dip, z + 7.4], 2.4, 2.8), stop([0.0, y - dip * 0.55, z + 11.0], 2.7, 4.6), stop([0.0, y - dip * 0.3, z + 13.0], 2.9, 6.2)], l.wood, |i, c| if i == 2 { c.print(F::Sides, -2, 1, &["ccc", "cvc", "ccc"]); });
    b.cube([0.0, y - dip * 0.3, z + 13.2], [3.3, 6.8, 1.0], l.metal).print(F::Back, 0, 1, &BOSS);
    b.cube_r([0.0, y - dip * 0.86, z + 5.4], [2.9, 3.4, 1.1], [-6.0, 0.0, 0.0], l.trim);
    shoulder(b, [0.0, y - dip * 0.3 + 0.4, z + 13.8]);
    apart(b, new);
}

/// Reeds, tied at both ends and stopped with clay. It creaks.
pub fn reed_butt(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, _] = s.tail;
    let reed = l.wood.weave(Weave::Flute);
    let long = 10.0 + k.whim[1] * 1.5;
    for (i, (x, up, m)) in [(-0.7, 0.9, 1.0f32), (0.7, 0.8, 0.9), (0.0, -0.6, 1.1), (0.0, -2.0, 0.95)].into_iter().enumerate() {
        b.rod([x, y + up, z - 0.6], [x * 1.3, y + up * 1.4 - 1.2, z + long - (i % 2) as f32 * 0.5], 1.5, false, reed.toned(m, 1.0));
    }
    for q in [0.14, 0.52, 0.88] {
        b.cube([0.0, y - 0.4 - 1.2 * q, z + long * q], [3.0 + q * 0.6, 4.4 + q * 0.6, 1.2], if q > 0.5 && q < 0.6 { l.trim } else { l.wrap });
    }
    b.cube([0.0, y - 1.6, z + long + 0.2], [3.0, 5.6, 1.2], l.metal).print(F::Back, 0, 0, &BOSS);
    shoulder(b, [0.0, y - 1.2, z + long + 0.9]);
    apart(b, new);
}

/// Two gold serpents, and a cushion between their tails.
pub fn serpent_butt(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, h] = s.tail;
    b.cube([0.0, y, z + 0.4], [2.7, h + 0.4, 1.6], l.trim);
    for (m, x) in [(1.0f32, 0.0f32), (-1.0, 0.0)] {
        let p = |a: f32, u: f32, d: f32| stop([x, y - 1.2 + (u * m) + if m > 0.0 { 1.2 } else { 0.0 }, z + a], 1.5, d);
        chain(b, [1.0, 0.0, 0.0], &[p(0.6, 0.3, 1.5), p(3.4, 1.3, 1.4), p(6.4, 0.6, 1.3), p(9.0, 1.4, 1.3), p(11.2, 2.2, 1.5)], l.metal, |i, c| if i % 2 == 0 { c.band(1, 1, l.trim); });
    }
    b.cube([0.0, y - 0.9, z + 11.6], [2.6, 7.6, 1.2], l.wood);
    b.cube([0.0, y - 0.9, z + 12.6], [2.4, 6.8, 1.1], l.dark).print(F::Back, 0, 1, &BOSS[..5]);
    b.gem(0.7, y - 0.6, z + 6.2, 2.0, 0.4, l.accent);
    b.cube([0.0, y - 0.6, z + 6.2], [1.2, 2.2, 1.6], l.metal);
    shoulder(b, [0.0, y - 0.5, z + 13.2]);
    apart(b, new);
}

// ---- grips

/// Rings of glaze, one under another from the thumb to the heel, and gold above and below.
pub fn beaded_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 17.0 + k.whim[2] * 5.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.8, 8.0, 3.4], l.wrap);
        b.cube([0.0, y + 0.3, z], [3.3, 1.0, 3.9], l.metal);
        for i in 0..3 {
            b.cube([0.0, y - 1.7 - i as f32 * 1.8, z], [3.2, 0.8, 3.8], l.trim);
        }
        b.cube([0.0, y - 7.4, z], [3.4, 1.3, 4.0], l.metal);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// Leather, plaited, with a cap of metal like the toe of a sandal.
pub fn plaited_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 18.0 + k.whim[2] * 6.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.2, z], [2.9, 8.0, 3.7], l.wrap.weave(Weave::Wrap)).print(F::Back, 1, 0, &["g", "g", "h", "g", "g", "h", "g", "g"]);
        b.cube([0.0, y + 0.4, z], [3.2, 0.9, 4.0], l.metal);
        b.cube([0.0, y - 7.4, z], [3.3, 1.2, 4.2], l.metal);
        b.at.grip = b.spot([0.0, y - 3.4, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

/// A column out of some very small temple, with a lotus for its foot.
pub fn column_grip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], lean) = (s.hand, 15.0 + k.whim[2] * 4.0);
    b.turned([0.0, y, z], [-lean, 0.0, 0.0], |b| {
        b.cube([0.0, y - 2.8, z], [2.8, 7.4, 3.3], l.wood.weave(Weave::Ribs));
        b.cube([0.0, y + 0.5, z], [3.3, 0.9, 3.9], l.trim);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 5.8, z], 2.9, 3.4), stop([0.0, y - 7.0, z], 3.1, 3.7), stop([0.0, y - 8.4, z], 3.9, 4.9)], l.metal, |i, c| if i == 1 { c.draw(F::Round, |t, _| for u in (0..t.w).step_by(2) { for v in 0..t.h { if let Some(k) = t.step(u, v) { t.put(u, v, l.trim.at(k)) } } }); });
        b.at.grip = b.spot([0.0, y - 3.2, z]);
    });
    b.at.rake = lean;
    apart(b, new);
}

// ---- powder, and other things carried on it

/// The horn of a gazelle, stopped with gold, on a thong.
pub fn gazelle_horn(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], x) = (s.well, s.wide * 0.5 + 0.8);
    let y = y + 0.9;
    let horn = horn(b).toned(1.0 + k.whim[1] * 0.3, 1.0);
    b.cube([x - 0.6, y + 0.3, z - 2.0], [1.4, 0.8, 0.9], l.metal);
    b.cube([x - 0.6, y + 0.3, z + 4.0], [1.4, 0.8, 0.9], l.metal);
    b.plate(x, y + 0.4, z + 4.4, &["2", "1", "2", "2"], l.wrap);
    b.plate(x, y + 0.4, z - 1.6, &["2", "1", "2"], l.wrap);
    chain(b, [1.0, 0.0, 0.0], &[stop([x, y - 2.8, z + 5.4], 2.2, 2.4), stop([x, y - 3.9, z + 2.6], 2.0, 2.2), stop([x, y - 3.8, z - 0.4], 1.7, 1.8), stop([x, y - 2.6, z - 3.0], 1.3, 1.3), stop([x, y - 0.8, z - 4.6], 0.9, 0.9)], horn, |i, c| if i == 0 { c.band(0, 1, l.metal); });
    b.cube_r([x, y - 2.5, z + 6.0], [2.5, 2.7, 0.9], [-20.0, 0.0, 0.0], l.metal);
    b.cube([x, y - 0.4, z - 4.9], [1.1, 1.1, 1.1], l.trim);
    apart(b, new);
}

/// A pouch worked in beads: patches, flints, dates.
pub fn beaded_pouch(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.flank[0] - 0.9, s.flank[1] - 1.0, s.flank[2] + 3.4);
    let v = [[".ccc.", "ccvcc", ".ccc."], ["c...c", ".c.c.", "..c.."], ["ccccc", "vvvvv", "ccccc"]][(k.whim[3] * 2.99) as usize];
    b.cube([x, y, z], [1.8, 4.2, 5.4], l.wrap.weave(Weave::Plain)).print(F::L, 0, 1, &v);
    b.cube([x - 0.1, y + 1.7, z], [2.2, 1.6, 5.7], l.wrap.weave(Weave::Plain).toned(0.8, 1.0));
    b.cube([x - 1.0, y + 1.2, z], [0.7, 1.0, 1.0], l.metal);
    for q in [-2.0f32, 0.0, 2.0] {
        b.plate(x, y - 2.0, z + q + 0.5, &["3", "c", "c"], l.metal);
    }
    apart(b, new);
}

/// A roll of linen with brass showing out of the end of each pocket.
pub fn linen_roll(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.flank[0] - 0.7, s.flank[1] - 0.4, s.flank[2] + 3.2);
    let linen = l.wrap.weave(Weave::Plain);
    let n = 4 + (k.whim[0] * 1.99) as i32;
    let wide = n as f32 * 1.35 + 0.6;
    b.cube([x, y - 0.5, z], [1.4, 2.8, wide], linen);
    b.cube([x, y - 1.6, z], [1.7, 0.7, wide + 0.3], l.trim);
    for i in 0..n {
        let q = z + wide * 0.5 - 0.95 - i as f32 * 1.35;
        b.cube([x - 0.1, y + 1.4, q], [0.95, 1.5, 0.95], GOLD.toned(0.9, 0.9));
        b.cube([x - 0.1, y + 2.4, q], [0.6, 0.8, 0.6], COPPER);
    }
    apart(b, new);
}

// ---- to look along

/// A pair of horns at the back and a small gold disc at the front. Put the sun between the horns, and then it is evening for somebody.
pub fn horned_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 2.9);
    b.cube([0.0, y + 0.4, z - 0.8], [1.8, 1.2, 1.5], l.trim);
    b.plate_at([-3.5, y + 5.6, z - 0.8], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], &["4.....4", "3.....3", "33...33", ".32.23.", "..222.."], l.metal);
    front_post(b, s, eye - 0.5, l.metal, l.metal);
    b.cube_r([0.0, eye, s.nose + 3.6], [1.2, 1.2, 0.8], [0.0, 0.0, 45.0], l.accent);
    sighted(b, s, eye);
    apart(b, new);
}

/// A feather in front and a notch behind. It weighs nothing, and everything is weighed against it.
pub fn feather_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 1.9);
    b.cube([0.0, y + 0.4, z - 0.8], [2.4, 1.0, 1.6], l.metal);
    b.both(|b| { b.cube([0.8, y + 1.5, z - 0.8], [0.6, 1.6, 1.0], l.trim); });
    front_post(b, s, eye, l.metal, l.accent);
    b.plate(0.0, eye + 0.4, s.nose + 5.2, &[".34", "234", "234", "234", "23."], l.trim);
    sighted(b, s, eye);
    apart(b, new);
}

/// A hawk at the front with its wings half open. One aims with the space between its feet, and it does the rest.
pub fn hawk_sight(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, _, y], eye) = (s.crown, s.crown[2] + 1.6);
    b.cube([0.0, y + 0.4, z - 0.8], [2.6, 0.9, 1.6], l.metal);
    b.both(|b| { b.cube([0.85, y + 1.4, z - 0.8], [0.6, 1.5, 1.0], l.trim); });
    front_post(b, s, eye - 0.4, l.metal, l.trim);
    hawk(b, [0.0, eye - 0.6, s.nose + 4.2]);
    sighted(b, s, eye);
    apart(b, new);
}

// ---- under the barrel

/// Wood to within a hand of the end, let in with lozenges, and there is not one of them missing.
pub fn inlaid_stocking(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let end = (nose + 6.0).min(from - 8.0);
    let (w, long) = (s.wide - 0.2, (from - end) as usize);
    let v = [["..c........c........c........c.......", ".cvc......cvc......cvc......cvc......", "..c........c........c........c......."], ["cccccccccccccccccccccccccccccccccccc", "....................................", "cccccccccccccccccccccccccccccccccccc"]][(k.whim[2] * 1.99) as usize].map(|r| &r[..long.min(36)]);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, (top + foot) * 0.5, from], w, top - foot), stop([0.0, (top + foot) * 0.5, end], w - 0.8, top - foot - 0.4)], l.wood, |_, c| { c.print(F::Sides, 1, 0, &v).draw(F::Sides, sealed); });
    for z in [from - 3.4, end + 0.8] {
        b.cube([0.0, (top + foot) * 0.5, z], [w + 0.3, top - foot + 0.3, 1.2], l.metal);
    }
    b.at.fore = Some(([0.0, foot, from - 6.4].into(), Palm::Under));
    apart(b, new);
}

/// Two horns on a hinge: put down, they stand in the sand; put up, they go before it like the horns of whoever had them first.
pub fn horned_rest(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let (end, w) = ((from - 10.0).max(nose + 7.0), s.wide - 0.4);
    b.cube([0.0, (top + foot) * 0.5, (from + end) * 0.5], [w, top - foot, from - end], l.wood);
    b.cube([0.0, (top + foot) * 0.5, end], [w + 0.4, top - foot + 0.4, 1.2], l.metal);
    let z = nose + 6.4;
    b.cube([0.0, (foot - 0.6) * 0.5, z], [1.8, 0.8 - foot, 1.8], l.metal);
    b.cube([0.0, foot + 0.4, z], [2.8, 1.8, 2.0], l.metal);
    b.rod([-2.0, foot, z], [2.0, foot, z], 1.0, false, l.trim);
    let far = 11.0 + k.whim[0] * 3.0;
    let horn = horn(b);
    b.both(|b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([1.5, foot - 0.2, z + 0.6], 1.1, 1.5), stop([1.7, foot - 1.0, z - far * 0.4], 1.0, 1.3), stop([1.9, foot - 0.6, z - far * 0.75], 0.9, 1.1), stop([2.0, foot + 1.0, z - far], 0.7, 0.8)], horn, |i, c| if i == 0 { c.band(1, 1, l.metal); });
    });
    b.at.fore = Some(([0.0, foot, (from + end) * 0.5].into(), Palm::Under));
    apart(b, new);
}

/// A sickle of a blade on a short stalk, edge downward and forward, like the new moon.
pub fn moon_blade(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, nose, top, foot) = bed(s);
    let (end, w) = ((from - 9.0).max(nose + 7.0), s.wide - 0.3);
    b.cube([0.0, (top + foot) * 0.5, (from + end) * 0.5], [w, top - foot, from - end], l.wood);
    b.cube([0.0, (top + foot) * 0.5, end], [w + 0.4, top - foot + 0.4, 1.2], l.metal);
    let (z, y) = (nose + 6.4, foot - 0.4);
    b.cube([0.0, (y - 0.5) * 0.5, z], [1.8, 0.7 - y, 2.6], l.metal);
    b.bar([0.0, y], 1.1, z + 0.6, z - 5.0, l.trim);
    let v: &[&str] = if k.whim[1] > 0.5 { &["233.......345", "2344....34455", ".233444344455", "..1223333344.", "....111222..."] } else { &["233.........", "23344.....45", ".22344444455", "...122333345", "......1122.."] };
    b.plate(0.0, y + 1.0, z - 4.0, v, l.blade);
    b.at.edge = Some([[0.0, y, z - 4.0].into(), [0.0, y - 0.6, z - 16.0].into()]);
    b.at.fore = Some(([0.0, foot, (from + end) * 0.5].into(), Palm::Under));
    apart(b, new);
}

// ------------------------------------------------------------- naphtha

/// Where everything goes on something that is carried at the hip.
#[allow(clippy::too_many_arguments)]
fn hip_seat(b: &mut Bench, s: &mut Seat, nose: f32, tail: [f32; 3], hand: [f32; 2], well: [f32; 2], top: [f32; 3], wide: f32, bore: f32) {
    *s = Seat { nose, face: nose, chin: [nose + 2.6, well[1]], tail, hand, well, crown: top, flank: [wide * 0.5, -0.6, 1.0], wide, port: [wide * 0.5, 0.0, 0.0], bore };
    b.at.eye = [0.0, top[2] + 2.0, tail[0]].into();
    b.at.fore = Some(([0.0, well[1], nose + 2.0].into(), Palm::Under));
}

/// A barrel of gold with a piston in it. Push, and the desert goes on fire; pull, and it draws breath.
pub fn naphtha_pump(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.oct([0.0, 0.0], 3.2, 7.6, -5.6, l.metal);
    for z in [7.4, 1.4, -5.0] {
        b.oct([0.0, 0.0], 3.7, z + 0.6, z - 0.6, l.trim);
    }
    b.taper([-5.6, 0.0, 4.4, 4.4], [-8.4, 0.0, 2.6, 2.6], l.metal);
    // the piston, and the bar across it that both hands could take
    b.on(Bone::Pump, |b| {
        b.bar([0.0, 0.0], 1.1, 12.6, 7.0, l.dark);
        b.rod([-3.0, 0.0, 12.8], [3.0, 0.0, 12.8], 1.6, false, l.wood);
        b.both(|b| { b.cube([3.0, 0.0, 12.8], [0.8, 2.0, 2.0], l.metal); });
    });
    b.slides(Bone::Pump, [0.0, 0.0, -4.4]);
    // through a pane in each flank one sees what is in it
    b.on(Bone::Coil, |b| b.both(|b| { b.cube([3.1, 0.0, -1.8], [0.7, 1.7, 3.6], l.glow); }));
    b.both(|b| { b.cube([3.2, 1.2, -1.8], [0.8, 0.7, 4.6], l.metal); b.cube([3.2, -1.2, -1.8], [0.8, 0.7, 4.6], l.metal); });
    b.at.lamp = Some(([3.6, 0.0, -1.8].into(), 0.7));
    // a pipe over the top with a tap on it
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, 3.0, 5.2], 1.1, 1.1), stop([0.0, 5.0, 4.4], 1.1, 1.1), stop([0.0, 5.2, -4.6], 1.1, 1.1), stop([0.0, 1.8, -7.4], 1.1, 1.1)], l.dark, |_, _| {});
    b.cube([0.0, 5.4, 0.6 - k.whim[0] * 3.0], [1.8, 1.8, 1.8], l.trim);
    b.plate(0.0, 8.2, 1.9 - k.whim[0] * 3.0, &["3.3", ".4.", ".2."], l.accent);
    b.cube([0.0, -3.9, 4.6], [2.8, 1.8, 7.4], l.dark);
    trigger(b, -4.7, 3.4, l.trim, &["....2", "2...1", ".21.2", "...1."], l.metal);
    hip_seat(b, s, -8.4, [8.2, 0.0, 4.0], [6.4, -4.6], [-3.0, -3.4], [3.4, -3.0, 5.6], 6.4, 2.4);
    apart(b, new);
}

/// A lens as big as a plate, a jar of fire behind it, and the arm of a balance to hold them apart.
pub fn lens_yoke(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    // the spine goes over the top
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.0, 9.4], 2.8, 3.6), stop([0.0, 0.4, 7.4], 2.8, 3.2), stop([0.0, 3.6, 4.6], 2.6, 2.2), stop([0.0, 4.4, -1.0], 2.4, 1.8), stop([0.0, 4.0, -5.8], 2.4, 2.0)], l.metal, |i, c| if i == 2 { c.band(1, 1, l.trim).band(3, 1, l.trim); });
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, -2.8, 9.0], 2.6, 2.2), stop([0.0, -4.0, 4.0], 2.6, 1.8), stop([0.0, -4.2, -5.6], 2.4, 1.6)], l.metal, |_, _| {});
    // what burns, in its cage
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, 0.2], [4.2, 5.4, 5.0], l.glow); });
    for (x, z) in [(1.9, 2.5), (1.9, -2.1), (-1.9, 2.5), (-1.9, -2.1)] {
        b.cube([x, 0.0, z], [0.9, 7.2, 0.9], l.trim);
    }
    b.cube([0.0, 3.1, 0.2], [4.9, 0.9, 5.7], l.dark);
    b.cube([0.0, -3.1, 0.2], [4.9, 0.9, 5.7], l.dark);
    b.at.lamp = Some(([0.0, 0.0, 0.2].into(), 0.9));
    let glass = l.glow.toned(0.8, 0.8).glow(0.4);
    b.oct([0.0, 0.0], 4.8, -5.0, -6.6, l.metal).draw(F::Ends, |t, _| discs(t, &[(2.4, glass), (3.2, l.dark), (4.2, l.trim)]));
    let n = 8;
    rays(b, -5.8, 4.6, n, &["J443"], l.metal, |d| (d - 180.0).abs() < 20.0);
    b.bar([0.0, 0.0], 2.6, -6.4, -8.6, l.trim);
    trigger(b, -4.7, 4.4, l.trim, &["....2", "2...1", ".21.2", "...1."], l.metal);
    hip_seat(b, s, -8.4, [9.6, -2.0, 3.6], [7.4, -4.2], [-0.4, -4.8], [4.0, -4.0, 5.2], 4.6, 2.4);
    apart(b, new);
}

/// A fire-basket off a palace wall, coals and all, and somebody has put a handle on it.
pub fn wall_brazier(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.on(Bone::Coil, |b| { b.cube([0.0, 0.0, -1.4], [4.6, 4.6, 8.4], if k.kind == Load::Plain { LAVA } else { l.glow }); });
    b.at.lamp = Some(([0.0, 0.0, -1.4].into(), 0.8));
    // bars, with the fire showing between them
    for z in [3.0, 0.2, -2.6, -5.6] {
        b.cube([0.0, 0.0, z], [5.6, 5.6, 1.1], l.dark);
    }
    for (x, y) in [(2.6, 2.6), (-2.6, 2.6), (2.6, -2.6), (-2.6, -2.6)] {
        b.cube([x, y, -1.4], [1.0, 1.0, 9.8], l.metal);
    }
    b.taper([-5.8, 0.0, 5.0, 5.0], [-8.6, 0.0, 2.8, 2.8], l.metal);
    b.taper([7.4, -1.0, 3.0, 4.2], [3.4, 0.0, 5.0, 5.4], l.metal);
    // a chimney, bent
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, 2.6, 1.6], 2.0, 2.0), stop([0.0, 5.0, 1.8], 1.8, 1.8), stop([0.0, 6.6, 3.4], 2.0, 2.0)], l.dark, |_, _| {});
    b.cube([0.0, -3.4, 4.6], [2.8, 1.6, 6.8], l.dark);
    trigger(b, -4.1, 3.6, l.metal, &["...2", "...1", "1212"], l.dark);
    hip_seat(b, s, -8.6, [7.6, -1.0, 4.0], [6.6, -3.8], [-2.4, -3.2], [-0.6, -5.0, 3.0], 5.4, 2.4);
    apart(b, new);
}

/// One long pipe with rings to keep it cool, and a thin one under it for the little flame that lights the large one.
pub fn long_spout(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.4, s.nose - k.long.clamp(12.0, 18.0));
    b.bar([0.0, 0.0], 1.9, from, end, l.metal);
    let n = 3 + (k.whim[0] * 2.99) as i32;
    for i in 0..n {
        let z = from - 2.0 - i as f32 * 1.8;
        b.bar([0.0, 0.0], 3.0, z, z - 0.8, l.trim);
    }
    b.bar([0.0, 0.0], 2.4, end + 3.6, end + 2.2, l.trim);
    // a thinner one beneath it, for the flame that lights the flame
    b.bar([0.0, -2.0], 0.8, from - 0.6, end + 1.4, l.dark);
    b.cube([0.0, -1.2, end + 2.8], [1.0, 2.2, 1.0], l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, -2.0, end + 0.9], [1.1, 1.1, 1.2], l.glow); });
    s.nose = end;
    s.bore = 2.2;
    apart(b, new);
}

/// Two pipes side by side, from when it was thought that one would not be noticed.
pub fn twin_spouts(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (from, end) = (s.nose + 0.4, s.nose - (k.long * 0.86).clamp(10.0, 16.0));
    b.both(|b| {
        b.bar([1.5, 0.0], 1.9, from + 0.4, end, l.metal).bore(1);
        b.bar([1.5, 0.0], 2.6, end + 2.4, end + 0.8, l.trim);
    });
    for z in [from - 1.4, (from + end) * 0.5] {
        b.cube([0.0, 0.0, z], [6.2, 3.2, 1.4], l.metal);
    }
    b.bar([0.0, 1.7], 0.9, from, end + 3.0, l.dark);
    b.on(Bone::Coil, |b| { b.cube([0.0, 1.7, end + 2.4], [1.2, 1.2, 1.3], l.glow); });
    b.at.bores = vec![[1.5, 0.0, end].into(), [-1.5, 0.0, end].into()];
    s.nose = end;
    s.bore = 2.4;
    apart(b, new);
}

/// The spout of a lamp, much larger. One need not rub it.
pub fn lamp_spout(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, long) = (s.nose + 0.6, (k.long * 0.94).clamp(11.0, 16.0));
    let end = z - long;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, 0.0, z], 3.4, 3.4), stop([0.0, -0.8, z - long * 0.28], 3.0, 2.8), stop([0.0, -0.2, z - long * 0.55], 2.4, 2.2), stop([0.0, 0.7, z - long * 0.78], 2.2, 2.0), stop([0.0, 0.0, end], 2.8, 2.6)], l.metal, |i, c| if i == 1 { c.band(1, 1, l.trim); });
    b.cube([0.0, 0.0, z - 0.6], [4.2, 4.2, 1.1], l.trim);
    b.cube([0.0, 0.0, end + 0.4], [3.4, 3.2, 1.0], l.trim);
    // a finger-ring, for nobody's finger
    b.plate(0.0, -1.8, z - 1.6, &["2..2", "2..2", ".33."], l.metal);
    s.nose = end;
    s.bore = 2.2;
    apart(b, new);
}

/// A pot of the sort that wine comes in, sealed with wax. It is not wine.
pub fn naphtha_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let ([z, y], clay) = (s.well, l.trim);
    let tall = 7.6 + k.load as f32 * 0.008 + k.whim[1];
    b.cube([0.0, y + 0.2, z], [3.6, 1.6, 3.6], l.metal);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 0.9, z], [2.2, 1.4, 2.2], clay);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 1.4, z], 2.4, 2.4), stop([0.0, y - 3.0, z], 4.8, 4.8), stop([0.0, y - tall * 0.62, z], 4.4, 4.4), stop([0.0, y - tall, z], 1.8, 1.8)], clay, |i, c| if i == 1 { c.draw(F::All, |t, _| if t.way != Facing::Top && t.way != Facing::Under { for u in 0..t.w { t.put(u, 1, l.metal.at(3)) } }); });
        b.cube([0.0, y - tall - 0.2, z], [2.4, 0.9, 2.4], l.metal);
        for m in [1.0, -1.0f32] {
            b.plate_at([0.0, y - 0.4, z + m * 1.2], [0.0, 0.0, m], [0.0, -1.0, 0.0], &["33.", "..3", "..3"], clay);
        }
        b.at.mag = Some(b.spot([0.0, y - 4.4, z]));
    });
    b.slides(Bone::Mag, [0.0, -tall - 5.0, 0.0]);
    apart(b, new);
}

/// Bronze, eight-sided, with a slit down the side by which one sees how much is left: not enough, always.
pub fn bronze_flask(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    let tall = 7.4 + k.whim[1];
    b.cube([0.0, y + 0.2, z], [3.8, 1.6, 3.8], l.dark);
    b.on(Bone::Mag, |b| {
        b.post(&round8([0.0, z], 2.5), y - 0.8 - tall, y - 0.8, l.metal);
        b.post(&round8([0.0, z], 2.8), y - 2.0, y - 1.0, l.trim);
        b.post(&round8([0.0, z], 2.8), y - 0.6 - tall, y + 0.6 - tall, l.trim);
        b.both(|b| { b.cube([2.4, y - 1.0 - tall * 0.5, z], [0.6, tall - 4.0, 1.0], l.glow); });
        b.cube([0.0, y - 1.4 - tall, z], [1.6, 1.0, 1.6], l.dark);
        b.plate(0.0, y - 1.4 - tall, z + 2.0, &["2..2", ".33."], l.trim);
        b.at.mag = Some(b.spot([0.0, y - 0.8 - tall * 0.5, z]));
    });
    b.slides(Bone::Mag, [0.0, -tall - 5.0, 0.0]);
    apart(b, new);
}

/// A goat, more or less, with its legs tied. It sloshes.
pub fn goatskin(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    let hide = l.wrap.weave(Weave::Plain);
    b.cube([0.0, y + 0.2, z], [3.2, 1.6, 3.4], l.dark);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 0.9, z], [2.0, 1.4, 2.2], hide.toned(0.8, 1.0));
        b.cube([0.0, y - 1.0, z], [2.5, 0.6, 2.7], l.trim);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 1.4, z], 2.4, 2.8), stop([0.0, y - 3.4, z + 0.3], 4.6, 6.4), stop([0.0, y - 6.0, z + 0.6], 4.8, 7.2), stop([0.0, y - 7.8, z + 0.4], 3.2, 4.6)], hide, |_, _| {});
        for (q, m) in [(-3.4f32, -1.0f32), (4.6, 1.0)] {
            b.rod([0.0, y - 5.6, z + q], [0.0, y - 5.0 + k.whim[3], z + q + m * 2.0], 1.2, false, hide.toned(0.85, 1.0));
            b.cube([0.0, y - 5.3, z + q + m * 1.0], [1.6, 1.6, 0.6], l.trim);
        }
        b.at.mag = Some(b.spot([0.0, y - 5.0, z]));
    });
    b.slides(Bone::Mag, [0.0, -12.0, 0.0]);
    apart(b, new);
}

// ---- behind, above and below, on whatever is carried at the hip

/// A fan of gold feathers behind it, as behind the head of a king.
pub fn feathered_tail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, _] = s.tail;
    b.cube([0.0, y, z + 0.4], [2.4, 2.8, 1.8], l.trim);
    let n = 5 + (k.whim[1] * 1.99) as i32 * 2;
    for i in 0..n {
        let deg = -62.0 + 124.0 * i as f32 / (n - 1) as f32;
        let a = deg.to_radians();
        let (out, side) = (Vec3::new(0.0, a.sin(), a.cos()), Vec3::new(0.0, a.cos(), -a.sin()));
        let f: &[&str] = if i % 2 == 0 { &["23333..", "2333cc4", "23333.."] } else { &["2333.", "233c4", "2333."] };
        b.plate_at((Vec3::new(0.0, y, z + 1.0) + side * 1.5).into(), out.into(), (-side).into(), f, l.metal);
    }
    apart(b, new);
}

/// A piece of an older statue, for balance.
pub fn broken_ankh(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, _] = s.tail;
    b.bar([0.0, y], 1.5, z + 3.2, z - 0.6, l.metal);
    b.cube([0.0, y, z + 3.4], [1.8, 5.6, 1.4], l.metal).print(F::Sides, 0, 0, &["c", ".", ".", ".", ".", "c"]);
    b.plate(0.0, y + 2.5, z + 8.8, &[".333.", "3...3", "3...2", "2...2", ".222."], l.metal);
    b.plate(0.35, y + 2.5, z + 8.8, &[".333.", "3...3", "3...2", "2...2", ".222."], l.metal.toned(0.85, 1.0));
    apart(b, new);
}

/// The other end of the lion.
pub fn lions_tail(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y, _] = s.tail;
    let up = 3.0 + k.whim[1] * 2.0;
    b.cube([0.0, y - 0.2, z + 0.5], [3.0, 3.6, 2.2], l.metal);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 0.4, z + 1.0], 1.4, 1.5), stop([0.0, y - 1.6, z + 4.0], 1.3, 1.3), stop([0.0, y - 0.6, z + 6.6], 1.2, 1.2), stop([0.0, y + up * 0.6, z + 7.2], 1.2, 1.2), stop([0.0, y + up, z + 5.4], 1.1, 1.1)], l.metal, |_, _| {});
    b.cube_r([0.0, y + up + 0.6, z + 4.0], [2.0, 2.2, 3.0], [-24.0, 0.0, 0.0], l.accent);
    b.plate(0.0, y + up + 2.2, z + 4.0, &["23.", ".34", "343", "..3"], l.accent);
    apart(b, new);
}

/// A handle over the top, on two lotus stalks.
pub fn arched_handle(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [a, z, y] = s.crown;
    let (mid, half, up) = ((a + z) * 0.5, ((a - z) * 0.5).clamp(2.6, 3.6), 4.4);
    for m in [1.0, -1.0f32] {
        let q = mid + m * half;
        b.cube([0.0, y + 0.1, q], [1.8, 0.9, 1.8], l.metal);
        b.cube([0.0, y + up * 0.5, q], [1.0, up, 1.0], l.trim);
        b.cube([0.0, y + up - 0.2, q], [2.0, 1.2, 1.6], l.metal);
    }
    b.cube([0.0, y + up + 0.6, mid], [2.2, 1.9, half * 2.0 + 0.8], if k.whim[0] > 0.5 { l.wood } else { l.wrap });
    b.at.fore = Some(([0.0, y + up + 0.6, mid].into(), Palm::Top));
    b.at.eye = [0.0, y + up + 3.0, a + 2.0].into();
    apart(b, new);
}

/// A sundial on top. It says, when asked, how long is left.
pub fn sundial(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [a, z, y] = s.crown;
    let mid = (a + z) * 0.5;
    b.cube([0.0, y + 0.3, mid], [1.8, 1.2, 1.8], l.dark);
    b.post(&round8([0.0, mid], 2.6), y + 0.8, y + 1.5, l.metal).draw(F::Top, |t, _| discs(t, &[(0.6, l.accent), (1.5, l.metal), (2.6, l.trim)]));
    b.plate(0.0, y + 4.5, mid + 1.6, &["4...", "34..", "J34."], l.metal);
    b.at.eye = [0.0, y + 4.8, a + 1.0].into();
    apart(b, new);
}

/// An eye on either side of it, on a stalk. There is somebody one would rather not be seen by, and it is this.
pub fn stalked_eyes(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [a, z, y] = s.crown;
    let mid = (a + z) * 0.5;
    b.cube([0.0, y + 0.6, mid], [2.0, 1.8, 2.4], l.metal);
    b.both(|b| {
        b.plate(0.9, y + 6.4, mid + 4.5, &["...3444..", ".34ddd43.", "34dg#gd44", ".34ddd43.", "...343...", "..3..3..."], l.metal);
    });
    b.cube([0.0, y + 4.0, mid], [1.6, 1.4, 1.4], l.accent);
    b.at.eye = [0.0, y + 7.0, a + 1.0].into();
    apart(b, new);
}

/// Something to hold on to in front, shaped like a bound bundle of reeds.
pub fn reed_foregrip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.well[1].max(-3.6), s.face - 2.2);
    // it hangs from the barrel, clear of the jar
    b.cube([0.0, y * 0.5 - 0.6, z], [1.8, -y + 1.0, 2.8], l.metal);
    b.turned([0.0, y, z], [8.0, 0.0, 0.0], |b| {
        b.cube([0.0, y - 3.6, z], [2.7, 6.8, 3.1], if k.whim[0] > 0.5 { l.wood.weave(Weave::Ribs) } else { l.wrap });
        b.cube([0.0, y - 0.6, z], [3.2, 1.0, 3.6], l.trim);
        b.cube([0.0, y - 7.0, z], [3.2, 1.2, 3.6], l.metal);
        b.at.fore = Some((b.spot([0.0, y - 3.8, z]), Palm::Upright));
    });
    apart(b, new);
}

/// A little lamp that is never let go out, on a bracket where the big one can see it.
pub fn pilot_lamp(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (-3.4, (s.nose + s.face) * 0.5);
    b.cube([0.0, -1.6, z], [1.1, 3.2, 1.1], l.dark);
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 0.4, z + 2.4], 1.6, 1.4), stop([0.0, y - 0.9, z + 0.6], 2.6, 2.6), stop([0.0, y - 0.9, z - 1.2], 2.4, 2.4), stop([0.0, y + 0.1, z - 3.6], 1.2, 1.2)], l.metal, |_, _| {});
    b.plate(0.0, y + 0.6, z + 4.2, &[".3.", "3.2", ".2."], l.metal);
    b.on(Bone::Coil, |b| {
        b.cube([0.0, y + 0.9, z - 4.2], [1.0, 1.2, 1.0], l.glow);
        b.plate(0.0, y + 3.2, z - 3.6, &[".4", "45"], l.glow);
    });
    apart(b, new);
}

/// A fringe of beads along the bottom of it, that sways and clicks. It keeps off flies.
pub fn bead_fringe(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    let (y, from) = (y + 1.6, z - 2.6);
    let end = s.face + 0.6;
    let n = ((from - end) as usize).clamp(3, 9);
    b.cube([0.0, y - 0.2, from - n as f32 * 0.5], [s.wide.min(4.0) + 0.5, 0.9, n as f32], l.metal);
    let rows = ["ccccccccc", "c.c.c.c.c", "v.v.v.v.v", "c...c...c"].map(|r| &r[..n]);
    let drop = 3 + (k.whim[2] > 0.5) as usize;
    b.both(|b| { b.plate(s.wide.min(4.0) * 0.5 + 0.1, y - 0.6, from, &rows[..drop], l.trim); });
    apart(b, new);
}

/// Another one, in a net, for when that one is empty.
pub fn spare_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (x, y, z) = (-s.flank[0] - 1.6, s.flank[1] - 1.8, s.flank[2] + 2.0);
    let jar = if k.whim[0] > 0.5 { l.trim } else { l.accent };
    b.cube([x + 1.0, y + 2.4, z], [1.8, 0.8, 1.0], l.metal);
    b.cube([x, y - 0.2, z], [2.4, 3.4, 2.4], jar);
    b.cube([x, y + 1.9, z], [1.4, 1.2, 1.4], jar);
    b.cube([x, y + 2.8, z], [1.8, 0.8, 1.8], l.dark);
    // the net
    for m in [1.0, -1.0f32] {
        b.plate(x + m * 1.3, y + 2.0, z + 1.5, &["3.3", ".3.", "3.3", ".3.", "3.3"], l.wrap);
    }
    b.cube([x, y - 2.2, z], [1.6, 0.8, 1.6], l.wrap);
    apart(b, new);
}

/// Palm wood, tied on with leather in front of the jar. One gets used to the warmth.
pub fn palm_foregrip(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (y, z) = (s.well[1].max(-4.0), s.face + 1.5);
    b.cube([0.0, y * 0.5 - 0.7, z], [2.2, -y + 0.8, 3.0], l.metal);
    b.turned([0.0, y, z], [6.0, 0.0, 0.0], |b| {
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 0.2, z], 2.7, 3.0), stop([0.0, y - 3.4, z], 3.0, 3.3), stop([0.0, y - 6.4, z], 2.6, 2.9)], if k.whim[0] > 0.5 { l.wood } else { l.wrap }, |_, _| {});
        b.cube([0.0, y - 0.9, z], [3.1, 1.0, 3.5], l.wrap.weave(Weave::Wrap));
        b.cube([0.0, y - 6.8, z], [3.0, 1.0, 3.4], l.metal);
        b.at.fore = Some((b.spot([0.0, y - 3.6, z]), Palm::Upright));
    });
    apart(b, new);
}

// ------------------------------------------------------------- the sun, taken indoors

/// The boat that it crosses the sky in: high at the stern, and where the prow should be there is the passenger.
pub fn sun_barge(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, 6.4, 13.4], 1.4, 1.6), stop([0.0, 3.6, 13.0], 1.9, 2.2), stop([0.0, 0.2, 10.6], 2.8, 3.2), stop([0.0, -1.9, 6.4], 4.0, 3.6), stop([0.0, -2.4, 0.0], 4.6, 3.6), stop([0.0, -1.6, -5.4], 4.0, 3.8), stop([0.0, -0.4, -8.0], 3.2, 4.2)], l.wood, |i, c| { c.draw(F::Sides, |t, d| { rows(t, d, 0, 1, l.metal); if i > 1 { rows(t, d, 1, 1, l.trim) } }); });
    b.cube([0.0, 7.2, 13.0], [2.2, 1.6, 2.8], l.metal);
    // the cabin amidships, and something bright in it
    b.on(Bone::Coil, |b| { b.cube([0.0, 1.4, 0.4], [3.0, 3.4, 4.6], l.glow); });
    for z in [2.6, 0.4, -1.8] {
        b.cube([0.0, 1.3, z], [3.6, 3.8, 0.8], l.metal);
    }
    b.cube([0.0, 3.4, 0.4], [4.6, 0.8, 6.6], l.trim);
    b.cube([0.0, 4.0, 0.4], [3.6, 0.6, 5.4], l.metal);
    b.at.lamp = Some(([0.0, 1.4, 0.4].into(), 0.8));
    // two steering oars
    b.both(|b| { b.plate(2.4, 1.6, 11.6, &["33......", ".233....", "...233..", ".....344", "......34"], l.metal); });
    b.cube([0.0, -4.4, 5.0], [2.6, 1.4, 6.4], l.dark);
    trigger(b, -5.0, 3.6, l.trim, &["....2", "2...1", ".21.2", "...1."], l.metal);
    hip_seat(b, s, -8.2, [11.0, 0.2, 3.0], [6.6, -4.8], [-1.6, -4.0], [3.0, -2.4, 4.2], 4.6, 3.0);
    s.flank = [2.4, -2.2, 1.0];
    apart(b, new);
}

/// A chest with a cornice and two carrying poles, painted with who may open it. It is a short list.
pub fn carried_ark(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.cube([0.0, -0.2, 0.0], [5.2, 6.0, 12.4], l.metal).print(F::Sides, 0, 0, &["cccccccccccc", "c...c..c...c", "c.v.c..c.v.c", "c.v.c..c.v.c", "c...c..c...c", "cccccccccccc"]).draw(F::Sides, sealed);
    b.cube([0.0, 3.2, 0.0], [6.4, 1.0, 13.6], l.trim);
    b.cube([0.0, 4.1, 0.0], [5.0, 0.8, 11.6], l.metal);
    // two of them on the lid, wings toward each other
    for m in [1.0, -1.0f32] {
        b.cube([0.0, 5.2, m * 4.6], [1.4, 1.6, 1.4], l.metal);
        for x in [0.8, -0.8] {
            b.plate_at([x, 8.2, m * 5.4], [0.0, 0.0, -m], [0.0, -1.0, 0.0], &["34...", "cc4..", "3334.", ".ccc4"], l.metal);
        }
    }
    b.both(|b| {
        b.bar([3.7, -1.6], 1.1, 8.6, -7.6, l.wood);
        for z in [3.8, -3.8] {
            b.cube([3.1, -1.6, z], [2.2, 2.0, 1.2], l.trim);
        }
        b.bar([3.7, -1.6], 1.6, 9.0, 8.0, l.metal);
    });
    b.on(Bone::Coil, |b| b.both(|b| { b.cube([2.6, 0.2, 0.1], [0.5, 2.6, 0.9], l.glow); }));
    b.at.lamp = Some(([2.9, 0.2, 0.0].into(), 0.5));
    b.taper([-6.0, 0.0, 4.6, 4.6], [-8.2, 0.0, 3.2, 3.2], l.trim);
    b.cube([0.0, -1.4, 7.0], [3.0, 3.4, 2.2], l.metal);
    b.cube([0.0, -3.7, 5.4], [2.6, 1.4, 6.0], l.dark);
    trigger(b, -4.3, 3.6, l.trim, &["....2", "2...1", ".21.2", "...1."], l.metal);
    hip_seat(b, s, -8.0, [8.0, -1.0, 3.0], [6.8, -4.1], [-1.8, -3.4], [2.6, -2.6, 4.4], 5.2, 3.0);
    s.flank = [2.6, -1.0, 5.4];
    apart(b, new);
}

/// A staff cut short, with a crook at one end and noon at the other.
pub fn short_sceptre(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    b.bar([0.0, 0.0], 2.6, 8.4, -8.2, l.wood);
    for (i, z) in [6.6, 3.4, 0.2, -3.0, -6.2].into_iter().enumerate() {
        b.bar([0.0, 0.0], 3.2, z, z - 1.2, if i % 2 == 0 { l.metal } else { l.trim });
    }
    // the crook goes up and over
    chain(b, [1.0, 0.0, 0.0], &[stop([0.0, 0.0, 8.0], 2.0, 2.2), stop([0.0, 0.8, 11.0], 1.8, 1.9), stop([0.0, 3.4, 12.6], 1.7, 1.7), stop([0.0, 5.8, 11.0], 1.6, 1.6), stop([0.0, 5.4, 8.8], 1.4, 1.4)], l.metal, |i, c| if i % 2 == 1 { c.band(1, 1, l.trim); });
    b.cube([0.0, -2.6, 2.4], [2.8, 2.4, 10.4], l.metal);
    b.on(Bone::Coil, |b| b.both(|b| { b.cube([1.5, -2.6, -1.4], [0.5, 1.0, 1.8], l.glow); }));
    b.at.lamp = Some(([1.8, -2.6, -1.4].into(), 0.5));
    trigger(b, -3.7, 3.8, l.trim, &["....2", "2...1", ".21.2", "...1."], l.metal);
    hip_seat(b, s, -8.2, [8.4, 0.0, 2.6], [6.6, -3.6], [-1.0, -3.6], [4.4, -5.0, 2.4], 3.0, 2.6);
    s.flank = [1.6, -2.6, 1.0];
    apart(b, new);
}

/// The disc itself. It is polished every morning by somebody who does not look at it.
pub fn sun_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 0.4;
    let r = 6.0 + k.whim[0] * 0.8;
    b.bar([0.0, 0.0], 3.0, z, z - 2.6, l.trim);
    b.oct([0.0, 0.0], r, z - 2.4, z - 3.8, l.metal).draw(F::Ends, |t, _| discs(t, &[(2.4, l.dark), (3.4, l.metal), (4.6, l.trim), (5.4, l.metal)]));
    let n = if k.whim[1] > 0.5 { 16 } else { 12 };
    rays(b, z - 3.1, r - 0.2, n, &["4433"], l.metal, |_| false);
    b.oct([0.0, 0.0], r * 0.62, z - 3.7, z - 4.5, l.metal).draw(F::Front, |t, _| discs(t, &[(2.0, l.dark), (2.8, l.accent), (4.0, l.metal)]));
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 3.2, z - 4.4, z - 6.0, l.glow); });
    b.bar([0.0, 0.0], 1.4, z - 5.8, z - 8.4, l.trim);
    b.at.lamp = Some(([0.0, 0.0, z - 6.4].into(), 1.0));
    s.nose = z - 8.4;
    s.bore = 1.6;
    apart(b, new);
}

/// Squares standing on their corners, one inside another, each a step further in: a stair for the light to come down.
pub fn stepped_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 0.4;
    let side = 9.0 + k.whim[0] * 1.4;
    b.bar([0.0, 0.0], 3.2, z, z - 2.0, l.dark);
    b.bar([0.0, 0.0], 5.6, z - 1.6, z - 2.8, l.trim);
    // three frames, the largest in front
    for (i, (w, m)) in [(side * 0.72, l.metal), (side * 0.88, l.trim), (side, l.metal)].into_iter().enumerate() {
        let q = z - 2.6 - i as f32 * 1.0;
        b.bar([0.0, 0.0], w, q, q - 1.1, m).draw(F::Front, |t, _| { let rim = 1; let c = l.dark.at(0); for v in rim..t.h - rim { for u in rim..t.w - rim { t.put(u, v, if i == 2 && (u < 2 || v < 2 || u > t.w - 3 || v > t.h - 3) { l.trim.at(if v < t.h / 2 { 3 } else { 2 }) } else { c }) } } });
    }
    let f = z - 5.6;
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 3.6, f + 0.3, f - 1.0, l.glow); });
    b.bar([0.0, 0.0], 1.6, f - 0.8, f - 3.4, l.trim);
    for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
        // a flame at each corner
        let (o, d) = (Vec3::new(x, y, 0.0), Vec3::new(y, -x, 0.0));
        b.plate_at((o * (side * 0.707 - 0.3) - d * 1.5 + Vec3::Z * (f + 0.6)).into(), o.into(), d.into(), &["3..", "443", "3.."], l.metal);
    }
    b.at.lamp = Some(([0.0, 0.0, f - 1.0].into(), 1.0));
    s.nose = f - 3.4;
    s.bore = 1.6;
    apart(b, new);
}

/// The sun with wings. In stone it is over every door; this one was over a door.
pub fn winged_disc(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 3.0, z, z - 2.8, l.trim);
    b.oct([0.0, 0.0], 4.4, z - 2.6, z - 4.2, l.metal).draw(F::Ends, |t, _| discs(t, &[(1.8, l.dark), (2.8, l.accent), (3.8, l.metal)]));
    let long = 11 + (k.whim[0] * 2.99) as usize;
    let v = ["44444444444444", "cccccccccccccc", "333333333333..", "cccccccccc....", "33333333......", "cccccc........"].map(|r| &r[..long.min(r.len())]);
    for m in [1.0, -1.0f32] {
        b.plate_at([m * 3.8, 3.0, z - 3.2], [m, 0.12, 0.0], [0.0, -1.0, 0.0], &v, l.metal);
        b.plate_at([m * 3.8, 2.6, z - 3.7], [m, 0.12, 0.0], [0.0, -1.0, 0.0], &v[..4], l.metal.toned(1.08, 1.0));
        // a serpent on either side of it, looking out
        chain(b, [1.0, 0.0, 0.0], &[stop([m * 1.6, -3.8, z - 3.4], 1.0, 1.0), stop([m * 1.9, -6.0, z - 3.8], 1.0, 1.0), stop([m * 2.4, -5.6, z - 5.8], 1.2, 1.0)], l.metal, |_, _| {});
    }
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 2.8, z - 4.0, z - 5.6, l.glow); });
    b.bar([0.0, 0.0], 1.4, z - 5.4, z - 8.0, l.trim);
    b.at.lamp = Some(([0.0, 0.0, z - 6.0].into(), 1.0));
    s.nose = z - 8.0;
    s.bore = 1.6;
    apart(b, new);
}

/// Eight mirrors, all of them looking at one small jar.
pub fn mirror_petals(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose + 0.4;
    b.bar([0.0, 0.0], 3.0, z, z - 2.4, l.trim);
    b.oct([0.0, 0.0], 3.0, z - 2.2, z - 3.2, l.metal);
    for i in 0..8 {
        b.turned([0.0, 0.0, 0.0], [0.0, 0.0, i as f32 * 45.0], |b| {
            b.cube_r([0.0, 4.8, z - 4.0], [3.6, 4.6, 0.6], [-24.0, 0.0, 0.0], SILVER.toned(1.05, 0.7).weave(Weave::Glass)).draw(F::Back, |t, d| { let h = t.h; rows(t, d, 0, h, l.metal) });
        });
    }
    // three arms, and the jar
    for i in 0..3 {
        b.turned([0.0, 0.0, 0.0], [0.0, 0.0, 60.0 + i as f32 * 120.0], |b| { b.rod([0.0, 2.6, z - 3.0], [0.0, 1.0, z - 8.6], 0.6, false, l.metal); });
    }
    b.on(Bone::Coil, |b| { b.bar([0.0, 0.0], 2.2, z - 7.4, z - 9.6, l.glow); });
    b.bar([0.0, 0.0], 2.5, z - 9.4, z - 10.2, l.trim).bore(1);
    b.at.lamp = Some(([0.0, 0.0, z - 8.4].into(), 1.0));
    s.nose = z - 10.2;
    s.bore = 1.8;
    apart(b, new);
}

/// A burning glass out in front on three arms. Ants know about it.
pub fn burning_glass(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose - 2.6 - k.whim[1];
    for i in 0..4 {
        let (x, y) = [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0f32)][i];
        b.rod([x * 0.6, y * 0.6, s.nose + 1.2], [x * 1.5, y * 1.5, z + 0.2], 0.7, false, l.metal);
    }
    b.oct([0.0, 0.0], 3.2, z + 0.5, z - 0.5, l.metal).draw(F::Ends, |t, _| discs(t, &[(1.8, STARGLASS.toned(1.3, 0.8).glow(0.25)), (2.4, l.trim)]));
    b.at.muzzle = [0.0, 0.0, z - 0.6].into();
    s.nose = z - 0.6;
    apart(b, new);
}

/// A needle on the end of it. It throws no shadow, whatever the hour.
pub fn gnomon(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let (z, long) = (s.nose + 0.6, 5.0 + k.whim[1] * 3.0);
    b.bar([0.0, 0.0], s.bore + 0.8, z + 0.6, z - 0.8, l.metal);
    b.taper([z - 0.7, 0.0, 1.7, 1.7], [z - 0.7 - long, 0.0, 0.4, 0.4], l.metal).band(1, 1, l.trim);
    b.at.muzzle = [0.0, 0.0, z - 0.7 - long].into();
    s.nose = z - 0.7 - long;
    apart(b, new);
}

/// Every ray of it ends in a small open flower, held out as one holds out a hand. They are giving something. It is not clear
/// that one may refuse.
pub fn giving_hands(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let z = s.nose;
    b.bar([0.0, 0.0], s.bore + 0.9, z + 0.8, z - 0.6, l.metal);
    let n = 5 + (k.whim[1] * 1.99) as i32;
    for i in 0..n {
        let a = (360.0 * i as f32 / n as f32).to_radians();
        let (out, side) = (Vec3::new(a.sin(), a.cos(), 0.0), Vec3::new(a.cos(), -a.sin(), 0.0));
        let from = out * 0.9 + Vec3::Z * z;
        let to = out * 3.4 + Vec3::Z * (z - 5.0);
        b.rod(from.into(), to.into(), 0.55, false, l.metal);
        // three petals and a cup, seen from in front of it
        b.plate_at((to - side * 1.5 + out * 2.4 + Vec3::Z * -0.2).into(), side.into(), (-out).into(), &["c.c", "c4c", ".3."], l.metal);
    }
    b.at.muzzle = [0.0, 0.0, z - 0.6].into();
    s.nose = z - 5.4;
    apart(b, new);
}

/// Noon, in a jar, in a cage. Do not put it down in straw.
pub fn noon_jar(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    let tall = 6.0 + k.whim[1];
    b.cube([0.0, y + 0.2, z], [4.4, 1.6, 4.4], l.dark);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 0.8 - tall * 0.5, z], [3.8, tall, 3.8], l.glow);
        b.cube([0.0, y - 0.9, z], [4.4, 1.0, 4.4], l.metal);
        b.cube([0.0, y - 0.9 - tall, z], [4.4, 1.2, 4.4], l.metal);
        for (p, q) in [(1.9, 1.9), (1.9, -1.9), (-1.9, 1.9), (-1.9, -1.9)] {
            b.cube([p, y - 0.8 - tall * 0.5, z + q], [0.8, tall, 0.8], l.trim);
        }
        b.cube([0.0, y - 1.8 - tall, z], [2.4, 0.9, 2.4], l.trim);
        b.at.mag = Some(b.spot([0.0, y - 1.0 - tall, z]));
    });
    b.slides(Bone::Mag, [0.0, -tall - 5.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 4.0, z].into(), 0.8));
    apart(b, new);
}

/// A lump of amber with something in it. The something has its eyes open.
pub fn amber_block(b: &mut Bench, s: &mut Seat, k: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    b.cube([0.0, y + 0.2, z], [4.0, 1.6, 4.8], l.dark);
    b.on(Bone::Mag, |b| {
        // a beetle, seen from above; or only its eyes, if it has come up close
        let bug: &[&str] = if k.whim[0] > 0.5 { &[".h.h.", ".ggg.", ".gig.", ".gig.", ".ggg."] } else { &[".....", "gg.gg", "gg.gg", ".....", "....."] };
        b.cube([0.0, y - 3.6, z], [3.6, 5.0, 5.2], l.glow).print(F::Sides, 0, 0, bug);
        b.cube([0.0, y - 0.9, z], [3.9, 0.9, 4.7], l.metal);
        // claws of gold that hold it, like a stone in a ring
        for m in [1.0, -1.0f32] {
            b.cube([0.0, y - 3.2, z + m * 2.8], [1.4, 5.0, 0.7], l.metal);
            b.cube([0.0, y - 5.9, z + m * 2.0], [1.4, 0.7, 2.0], l.metal);
        }
        b.at.mag = Some(b.spot([0.0, y - 4.4, z]));
    });
    b.slides(Bone::Mag, [0.0, -11.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 3.6, z].into(), 0.7));
    apart(b, new);
}

/// A beetle as long as a hand, in blue glaze. Its belly is warm.
pub fn beetle_cell(b: &mut Bench, s: &mut Seat, _: &Spec) {
    let new = b.faces.len();
    let l = b.look;
    let [z, y] = s.well;
    let shell = l.trim;
    b.cube([0.0, y + 0.2, z], [3.8, 1.6, 5.4], l.dark);
    b.on(Bone::Mag, |b| {
        b.cube([0.0, y - 1.0, z], [3.2, 1.4, 5.0], l.glow);
        chain(b, [1.0, 0.0, 0.0], &[stop([0.0, y - 2.6, z + 4.2], 3.4, 2.4), stop([0.0, y - 3.2, z + 1.6], 5.0, 3.6), stop([0.0, y - 3.2, z - 1.4], 5.0, 3.6), stop([0.0, y - 2.8, z - 3.4], 3.8, 2.8)], shell, |i, c| if i < 2 { c.print(F::Under, 0, 2, &["gggg"]); });
        b.cube([0.0, y - 2.7, z - 4.2], [2.6, 2.0, 1.8], l.metal).print(F::Front, 0, 0, &["#.#"]);
        b.both(|b| { b.plate(2.7, y - 2.2, z + 3.4, &["2..3..2", "3..2..3"], l.dark); });
        b.at.mag = Some(b.spot([0.0, y - 3.4, z]));
    });
    b.slides(Bone::Mag, [0.0, -10.0, 0.0]);
    b.at.lamp.get_or_insert(([0.0, y - 1.0, z].into(), 0.6));
    apart(b, new);
}
