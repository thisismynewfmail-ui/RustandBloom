//! Does it hold together? What a gunsmith's master would say, turning it over.

use crate::class::{Action, Hold};
use crate::kit::{Bone, TEXEL};
use crate::piece::Piece;
use glam::{Vec2, Vec3};

/// Everything that is wrong with one, in words. Nothing is what it ought to say.
pub fn faults(p: &Piece) -> Vec<String> {
    let mut out = vec![];
    let b = p.build();
    let mut say = |s: String| out.push(s);
    // ---- what hands, eyes and smoke want to know
    let at = b.at.clone();
    let (action, hold) = (p.action(), p.class.hold());
    if at.grip == Vec3::ZERO {
        say("nobody has said where the hand goes (at.grip)".into());
    }
    if matches!(hold, Hold::Shoulder) && at.butt.is_none() {
        say("nothing to put against the shoulder (at.butt)".into());
    }
    if p.class.two() && !matches!(hold, Hold::Bow) && at.fore.is_none() {
        say("no place for the other hand (at.fore)".into());
    }
    if p.class.flies() && at.muzzle == Vec3::ZERO && hold != Hold::Bow {
        say("nobody has said where it comes out (at.muzzle)".into());
    }
    if p.class.flies() && at.eye == Vec3::ZERO && matches!(hold, Hold::Shoulder | Hold::Pistol) {
        say("nothing to aim by (at.eye)".into());
    }
    if !p.class.flies() && at.edge.is_none() {
        say("nobody has said which part does the harm (at.edge)".into());
    }
    // ---- what has to move for it to work
    let need: &[Bone] = match action {
        Action::Slide => &[Bone::Bolt, Bone::Mag, Bone::Trigger],
        Action::Wheel => &[Bone::Cylinder, Bone::Crane, Bone::Hammer, Bone::Trigger],
        Action::TopBreak => &[Bone::Cylinder, Bone::Hinge, Bone::Hammer, Bone::Trigger],
        Action::Auto | Action::Open => &[Bone::Bolt, Bone::Mag, Bone::Trigger],
        Action::Bolt => &[Bone::Bolt, Bone::Trigger],
        Action::Pump => &[Bone::Pump, Bone::Trigger],
        Action::Lever => &[Bone::Lever, Bone::Trigger],
        Action::Break => &[Bone::Hinge, Bone::Trigger],
        Action::Muzzle => &[Bone::Hammer, Bone::Ram, Bone::Trigger],
        Action::Spin => &[Bone::Spin, Bone::Mag, Bone::Trigger],
        Action::Cell | Action::Jars | Action::Tank => &[Bone::Mag, Bone::Trigger],
        Action::Crank => &[Bone::Crank, Bone::Trigger],
        Action::Draw => &[Bone::LimbU, Bone::LimbD, Bone::StringU, Bone::StringD],
        Action::Windlass => &[Bone::StringU, Bone::StringD, Bone::Trigger],
        Action::Hand => &[],
    };
    for n in need {
        if !b.faces.iter().any(|f| f.bone == *n) {
            say(format!("it works by {action:?} and has no {n:?}"));
        } else if !b.joints.iter().any(|j| j.bone == *n) {
            say(format!("its {n:?} cannot move: no joint"));
        }
    }
    for (what, there, want) in [("where to take hold of the magazine (at.mag)", at.mag.is_some(), need.contains(&Bone::Mag)), ("a handle to draw it back by (at.bolt)", at.bolt.is_some(), need.contains(&Bone::Bolt)), ("where single rounds go in (at.gate)", at.gate.is_some(), matches!(action, Action::Pump | Action::Lever | Action::Bolt | Action::Break | Action::Wheel | Action::TopBreak)), ("the end of the ramrod (at.ram)", at.ram.is_some(), action == Action::Muzzle), ("where cases come out (at.eject)", at.eject.is_some(), matches!(action, Action::Slide | Action::Auto | Action::Open | Action::Bolt | Action::Pump | Action::Lever | Action::Spin))] {
        if want && !there {
            say(format!("it lacks {what}"));
        }
    }
    // ---- a fist has to fit round it
    let g = at.grip;
    let (mut lo, mut hi) = (Vec3::splat(99.0), Vec3::splat(-99.0));
    for l in b.lumps.iter().filter(|l| l.bone != Bone::Trigger && l.lo.x <= g.x + 0.1 && l.hi.x >= g.x - 0.1 && l.lo.y - 0.6 <= g.y && l.hi.y + 0.6 >= g.y && l.lo.z - 0.6 <= g.z && l.hi.z + 0.6 >= g.z) {
        let w = l.hi.x - l.lo.x;
        if w < 9.0 {
            lo = lo.min(l.lo);
            hi = hi.max(l.hi);
        }
    }
    if hi.x < lo.x {
        say(format!("the hand closes on nothing at {g:.1}"));
    } else if hi.x - lo.x > 5.4 {
        say(format!("the grip is {:.1} squares thick; a fist goes round five", hi.x - lo.x));
    }
    // ---- one piece
    let n = b.lumps.len();
    let mut of: Vec<usize> = (0..n).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for i in 0..n {
        for j in i + 1..n {
            let (p, q) = (&b.lumps[i], &b.lumps[j]);
            if (p.lo - 0.3).cmple(q.hi).all() && (q.lo - 0.3).cmple(p.hi).all() {
                let (x, y) = (root(&mut of, i), root(&mut of, j));
                of[x] = y;
            }
        }
    }
    let mut roots: Vec<usize> = (0..n).map(|i| root(&mut of, i)).collect();
    let whole = roots.clone();
    roots.sort_unstable();
    roots.dedup();
    if roots.len() > 1 {
        let big = *roots.iter().max_by_key(|r| whole.iter().filter(|w| w == r).count()).expect("some");
        for r in roots.iter().filter(|r| **r != big) {
            let l = &b.lumps[whole.iter().position(|w| w == r).expect("its own")];
            say(format!("something hangs in the air at {:.1} .. {:.1} ({:?})", l.lo, l.hi, l.bone));
        }
    }
    // ---- two faces in one plane flicker
    let mut shown = 0;
    for (i, f) in b.faces.iter().enumerate() {
        if f.two {
            continue;
        }
        let c = (f.p[0] + f.p[2]) * 0.5;
        let (u, w) = ((f.p[3] - f.p[0]).normalize_or(Vec3::X), (f.p[1] - f.p[0]).normalize_or(Vec3::Y));
        let rect = |p: &[Vec3; 4]| p.iter().fold((Vec2::MAX, Vec2::MIN), |b, q| { let v = Vec2::new((*q - c).dot(u), (*q - c).dot(w)); (b.0.min(v), b.1.max(v)) });
        let a = rect(&f.p);
        for g in &b.faces[i + 1..] {
            if g.two || g.bone != f.bone || f.n.dot(g.n) < 0.9995 || (g.p[0] - c).dot(f.n).abs() > 0.03 {
                continue;
            }
            let e = rect(&g.p);
            let over = a.1.min(e.1) - a.0.max(e.0);
            if over.x > 0.3 && over.y > 0.3 && shown < 4 {
                shown += 1;
                say(format!("two faces in one plane near {c:.1}, looking {:.1}", f.n));
            }
        }
    }
    // ---- and it has to be carried and drawn
    let m = p.model();
    let (lo, hi) = m.bounds();
    let long = (hi - lo).max_element() * TEXEL;
    let (a, z) = match hold { Hold::Pistol | Hold::Fist => (0.12, 1.05), Hold::Lash => (0.2, 1.4), Hold::Pole => (0.9, 2.3), Hold::Bow => (0.9, 2.1), Hold::Hip => (0.6, 1.6), _ => (0.45, 1.75) };
    if !(a..=z).contains(&long) {
        say(format!("it is {long:.2} m long, and such a thing is {a} to {z}"));
    }
    if m.triangles() > 2600 {
        say(format!("{} triangles", m.triangles()));
    }
    if m.w * m.h > 512 * 256 {
        say(format!("a painting of {} by {}", m.w, m.h));
    }
    if m.parts.iter().flat_map(|p| p.pos.iter().chain(&p.nrm)).any(|v| !v.is_finite()) {
        say("numbers that are no numbers".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;
    use crate::maker::Maker;
    use crate::story::STORIES;

    /// Thousands of them, off the bench at random, and every one that has a name.
    #[test]
    fn they_all_hold_together() {
        let mut bad = std::collections::BTreeMap::<String, (usize, String)>::new();
        let mut look = |p: Piece| for f in faults(&p) {
            let e = bad.entry(f.split(" at ").next().unwrap_or(&f).split(" near ").next().unwrap_or("").to_string()).or_insert((0, format!("{:?} {:?} {:?}: {f}", p.maker, p.class, p.part)));
            e.0 += 1;
        };
        let mut d = Dice::new(5);
        for (k, _) in STORIES.iter().enumerate() {
            look(Piece::storied(k, &mut d));
        }
        for m in Maker::ALL {
            for (c, _) in m.makes() {
                for g in 0..5 {
                    for _ in 0..3 {
                        look(Piece::forge(*m, *c, g, &mut d));
                    }
                }
            }
        }
        let v: Vec<String> = bad.values().map(|(n, s)| format!("{n:4}  {s}")).collect();
        assert!(v.is_empty(), "\n{}", v.join("\n"));
    }
}
