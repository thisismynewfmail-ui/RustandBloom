//! What holds a head in whatever it has been built into. It is the same everywhere: a gullet, a ring that seeks the slot in the neck, three fingers of bone round
//! the jaw, a plug that rises into the throat, two leads with oil beating in them, and a bead that says whether there is anybody.
//!
//! And what all the machines have in common that run on a head:
//!
//! * [`SHARED`]: `in out torn dark wake mend wiped`, the first seven options of every one of them (`with_shared!`), and [`shared`], which writes their scores.
//!   A machine says what its own limb does meanwhile ([`Limb`]);
//! * [`Manner`]: how whoever is in it feels, as a way of moving. Glad goes all the way, fear too far and close to its own face, and whoever has given up stops
//!   half way, and then the house finishes it;
//! * [`alive`]: what every throat does by itself, all the time; call it first in a machine's habit, once for each place;
//! * [`meanwhile`]: while a score runs nothing has happened before it has: for whoever fills in [`Now`].
//!
//! Three rules. **The limb obeys the head; the collar obeys the house**: mood changes how a limb moves, never whether the collar holds. **The limb is taken first and
//! given last**: going out it dies before the neck is free, going in it moves before the face does. **Nothing is used without something being seen to serve.**
//!
//! Bodies handed to a score: 0 .. n-1 the heads by place, n whoever uses the machine ([`user`]). Where a head is, is said by [`Score::perch`]; [`sits`] seats them all.
//! A part whose habit depends on how things are (lit or dark, somebody in it or nobody) and that a score moves as well is said to be the score's: [`Score::mine`].

use super::*;
use crate::body::{Feeling, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, P3};
use crate::paint::{Facing, Stuff, Tile, Weave};
use crate::rig::{Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------------------------------------ what can be asked of all of them

/// What can happen to whoever is in a machine, whichever it is. They are the first seven options of every one, in this order (`with_shared!`).
pub const SHARED: [Choice; 7] = [
    Choice { id: "in", name: "Put in", about: "It closes round the neck. It is not tight. It only closes.", takes: takes::HEAD },
    Choice { id: "out", name: "Take out", about: "The leads first, then the plug, then the fingers.", takes: takes::HEAD },
    Choice { id: "torn", name: "Tear out", about: "All at once.", takes: takes::HEAD },
    Choice { id: "dark", name: "Switch off", about: "A rod beside the nape. Three millimetres.", takes: takes::HEAD },
    Choice { id: "wake", name: "Switch on", about: "The limb comes round first.", takes: takes::HEAD },
    Choice { id: "mend", name: "See to it", about: "Tipped forward, and a needle in one contact after another.", takes: takes::HEAD },
    Choice { id: "wiped", name: "Wipe the face", about: "Everything keeps still for the cloth.", takes: takes::HEAD },
];
/// The first option that is a machine's own.
pub const OWN: u8 = SHARED.len() as u8;
/// The options of a machine that runs on a head: the shared ones, and then its own. `options: with_shared![Choice { .. }, ..]`.
#[macro_export]
macro_rules! with_shared {
    ($($own:expr),* $(,)?) => {{
        use $crate::station::throat::SHARED as Q;
        &[Q[0], Q[1], Q[2], Q[3], Q[4], Q[5], Q[6], $($own),*]
    }};
}
pub use crate::with_shared;

// ------------------------------------------------------------------------------------------------ the thing itself

/// The names of its parts, place by place: whatever may touch a head begins with `tip`.
struct Names { seat: &'static str, ring: &'static str, f: [&'static str; 3], a: [&'static str; 3], plug: &'static str, nib: &'static str, rod: &'static str, bead: [&'static str; 3], end: [&'static str; 2], lead: [&'static str; 2], first: [&'static str; 2], neck: &'static str }
macro_rules! names {
    ($($n:literal)*) => { [$(Names {
        seat: concat!("seat", $n), ring: concat!("ring", $n), f: [concat!("tip", $n, ".0"), concat!("tip", $n, ".1"), concat!("tip", $n, ".2")],
        a: [concat!("tip", $n, ".0a"), concat!("tip", $n, ".1a"), concat!("tip", $n, ".2a")], plug: concat!("tip", $n, ".plug"), nib: concat!("tip", $n, ".nib"), rod: concat!("tip", $n, ".rod"),
        bead: [concat!("bead", $n, ".0"), concat!("bead", $n, ".1"), concat!("bead", $n, ".2")], end: [concat!("tip", $n, ".end0"), concat!("tip", $n, ".end1")],
        lead: [concat!("tip", $n, ".lead0"), concat!("tip", $n, ".lead1")], first: [concat!("tip", $n, ".lead0.0"), concat!("tip", $n, ".lead1.0")], neck: concat!("neck.", $n),
    }),*] };
}
static NAMES: [Names; 6] = names![0 1 2 3 4 5];
/// Where the three fingers stand round the neck: two at the corners of the jaw, one behind.
const ROUND: [f32; 3] = [122.0, -122.0, 0.0];
/// Links to a lead.
const LINKS: usize = 9;
/// Where a finger is by itself: this far from the middle of the neck, and this far below its end; the second joint from the first; and where the pad is from that.
const ROOT: [f32; 2] = [0.100, -0.050];
const JOINT: [f32; 2] = [0.105, 0.095];
const PAD: [f32; 2] = [0.012, 0.130];

/// Everything that holds a head, for the `n`-th place, on whatever is being made just now: `at` is the end of the neck. `leads`: with leads that live, a ring that seeks and fingers
/// with two joints (34 parts); without, a small one of eight parts, for machines with many places. Says which part carries it (`seat{n}`): it may be moved, and all of it goes along.
pub fn throat(k: &mut Bench, n: usize, at: P3, leads: bool) -> Id {
    throat_in(k, n, at, leads, 0)
}
/// The same, in the dress of a house (`Spec::house`).
pub fn throat_in(k: &mut Bench, n: usize, at: P3, leads: bool, house: u8) -> Id {
    made(k, n, at, house, leads, [leads; 2])
}
/// The same, piece by piece: `fine` has a ring that seeks, two joints to a finger and a rod that puts her out; `leads`: the one at the nape, the one under the jaw. (A machine that brings a gut of
/// its own to the nape leaves out the first, and calls its links `tip0.lead0.*` and its end `tip0.end0`: then all that is done with a lead is done with that.)
pub fn made(k: &mut Bench, n: usize, at: P3, house: u8, fine: bool, leads: [bool; 2]) -> Id {
    let q = &NAMES[n];
    let black = house == 1;
    let (cast, gullet, cup, thin) = if black { (S::BLACK_IRON, S::HOSE, S::STEEL, S::SINEW_DARK) } else { (S::BONE, S::GULLET, S::BRASS, S::SINEW) };
    let seat = k.bone(q.seat, at);
    k.on(seat, |k| {
        // ---- a gullet, that widens
        k.lathe([0.0, -0.150, 0.0], [0.0, 1.0, 0.0], &[[0.046, 0.0], [0.060, 0.018], [0.050, 0.040], [0.068, 0.056], [0.057, 0.076], [0.088, 0.096], [0.106, 0.118]], 9, gullet);
        for deg in [62.0f32, -62.0, 180.0] {
            let (sn, c) = deg.to_radians().sin_cos();
            let p = |r: f32, y: f32| Vec3::new(sn * r, y, c * r);
            k.gut(&[(p(0.052, -0.142), 0.009), (p(0.082, -0.095), 0.014), (p(0.104, -0.036), 0.008)], 5, thin);
        }
        // ---- the ring, with six contacts and a key
        let ring = |k: &mut Bench| {
            k.lathe([0.0, -0.034, 0.0], [0.0, 1.0, 0.0], &[[0.102, 0.0], [0.117, 0.008], [0.117, 0.024], [0.106, 0.034], [0.074, 0.029]], 12, S::STEEL);
            for i in 0..6 {
                let a = (i as f32 + 0.5) / 6.0 * TAU;
                k.turned([0.0; 3], [0.0, a.to_degrees(), 0.0], |k| { k.cube([0.0, 0.000, -0.090], if i == 2 { [0.012, 0.030, 0.034] } else { [0.020, 0.012, 0.020] }, if i == 2 { S::BLADE } else { cup }); });
            }
        };
        if fine { k.part(q.ring, [0.0; 3], ring); } else { ring(k); }
        // ---- a bead for each way things can be, on a plate at its right cheek
        k.turned([0.0; 3], [0.0, -34.0, 0.0], |k| {
            k.cube([0.0, -0.058, -0.112], [0.084, 0.030, 0.014], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
            for (i, (m, c)) in [(S::LAMP_GREEN, [0.3, 1.0, 0.45]), (S::LAMP_AMBER, [1.0, 0.6, 0.2]), (S::LAMP_RED, [1.0, 0.2, 0.1])].into_iter().enumerate() {
                k.part(q.bead[i], [0.025 - 0.025 * i as f32, -0.058, -0.119], |k| {
                    k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.0095, -0.004], [0.0095, 0.004], [0.005, 0.009]], 6, m);
                    k.lamp([0.0, 0.0, -0.03], c, 0.40);
                });
            }
        });
        // ---- three fingers: two at the jaw, one behind
        for (i, deg) in ROUND.into_iter().enumerate() {
            let (sn, c) = deg.to_radians().sin_cos();
            // (x across, y up, z away from the neck)
            let at = [sn * ROOT[0], ROOT[1], c * ROOT[0]];
            let j = Vec3::new(0.0, JOINT[1], JOINT[0]);
            let far = |k: &mut Bench| {
                k.gut(&[(Vec3::ZERO, 0.0125), (Vec3::new(0.0, 0.055, 0.030), 0.0135), (Vec3::new(0.0, 0.125, 0.030), 0.0105), (Vec3::new(0.0, 0.180, 0.004), 0.007), (Vec3::new(0.0, 0.208, -0.022), 0.0025)], 5, cast);
                k.cube([0.0, PAD[1], PAD[0] + 0.004], [0.017, 0.050, 0.012], S::RUBBER);
            };
            k.part_r(q.f[i], at, [0.0, deg, 0.0], |k| {
                k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.0175, 6, S::STEEL);
                k.gut(&[(Vec3::ZERO, 0.0165), (Vec3::new(0.0, 0.030, 0.060), 0.0145), (j, 0.0150)], 5, cast);
                k.gut(&[(Vec3::new(0.0, -0.012, 0.018), 0.004), (Vec3::new(0.0, 0.012, 0.078), 0.007), (j + Vec3::new(0.0, 0.006, 0.014), 0.004)], 4, thin);
                k.tube([-0.0185, j.y, j.z], [0.0185, j.y, j.z], 0.0155, 6, S::STEEL);
                if fine { k.part(q.a[i], j.into(), far); } else { k.moved(j.into(), far); }
            });
        }
        // ---- what goes up into the throat: rings on a stalk, and pins
        k.part(q.plug, [0.0, -0.105, 0.0], |k| {
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.030, 0.014], [0.019, 0.028], [0.030, 0.042], [0.019, 0.056], [0.028, 0.070], [0.017, 0.084]], 6, S::BRASS);
            let nib = |k: &mut Bench| {
                k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.025, 0.012], [0.016, 0.025], [0.022, 0.037], [0.013, 0.048]], 6, S::BRASS);
                for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.cone([a.cos() * 0.008, 0.044, a.sin() * 0.008], [a.cos() * 0.010, 0.074, a.sin() * 0.010], 0.004, 0.0015, 4, S::BLADE); }
            };
            if fine { k.part(q.nib, [0.0, 0.084, 0.0], nib); } else { k.moved([0.0, 0.084, 0.0], nib); }
        });
        k.socket(q.neck, [0.0; 3], [0.0, 1.0, 0.0]);
        // ---- the rod that puts her out, beside the nape
        if fine {
        k.tube([0.052, -0.045, 0.086], [0.060, -0.012, 0.128], 0.011, 6, S::IRON);
        k.part(q.rod, [0.060, -0.012, 0.128], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.040, 0.012], 0.0055, 5, S::ROD); k.tube([0.0, 0.036, 0.011], [0.0, 0.048, 0.0145], 0.0105, 6, S::ENAMEL_RED); });
        }
        // ---- two leads: the thick one into the nape, the thin red one under the jaw. Their ends are parts of their own: in their ports, or looking for them
        for i in (0..2).filter(|i| leads[*i]) {
            let r = [0.0175, 0.0105][i];
            let e = port(k, n, i, r, if i == 0 { S::STEEL } else { cup });
            let (foot, way) = if i == 0 { ([0.050, -0.105, 0.062], [0.35, -0.55, 0.75]) } else { ([-0.058, -0.112, 0.040], [-0.80, -0.45, 0.35]) };
            k.tube([foot[0] * 0.7, foot[1], foot[2] * 0.7], [foot[0] + way[0] * 0.012, foot[1] + way[1] * 0.012, foot[2] + way[2] * 0.012], r * 1.25, 6, S::IRON);
            gut(k, q.lead[i], (seat, foot, way), (e, [0.0, 0.0, 0.034], [0.0, 0.0, 1.0]), [0.48, 0.42][i], r, LINKS, 0.5, if i == 0 { S::HOSE } else if black { S::SINEW_DARK } else { S::SINEW });
        }
    });
    seat
}
/// Where the two leads go in, from the end of the neck: into the nape, and under the jaw.
pub const PORT: [P3; 2] = [[0.0, 0.110, 0.190], [-0.080, 0.050, 0.125]];
/// The end of a lead, in its port: a part of its own, on the seat (say it inside `on(seat, ..)`). `r`: how thick the lead is.
pub fn port(k: &mut Bench, n: usize, i: usize, r: f32, m: Stuff) -> Id {
    k.part_r(NAMES[n].end[i], PORT[i], [[-6.0, 0.0, 0.0], [38.0, -30.0, 0.0]][i], |k| {
        k.tube([0.0, 0.0, -0.030], [0.0, 0.0, 0.004], r * 0.62, 5, S::BRASS);
        k.lathe([0.0; 3], [0.0, 0.0, 1.0], &[[r * 1.25, 0.0], [r * 1.35, 0.012], [r * 1.05, 0.026], [r * 0.9, 0.040]], 6, m);
    })
}
/// A hose of few corners, whose links swell when something runs through them ([`swells`], [`Oil::runs`]). `links` pieces, called `name.0` .. from `a` on; `stiff` as in [`Cord`].
#[allow(clippy::too_many_arguments)]
pub fn gut(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, r: f32, links: usize, stiff: f32, m: Stuff) -> Id {
    let l = long / links as f32;
    let one = k.cast(|k| {
        let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, 5);
        k.skin(&[ring(-l * 0.60, r * 0.74), ring(-l * 0.12, r), ring(l * 0.20, r), ring(l * 0.60, r * 0.74)], [false, false], m);
    });
    let ids: Vec<Id> = (0..links).map(|i| k.free_bone(format!("{name}.{i}"))).collect();
    for q in &ids { k.on(*q, |k| k.put(&one, Affine3A::IDENTITY)); }
    let first = ids[0];
    k.joins.push(Join::Cord(Cord { links: ids, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff, hang: 1.0, chain: false, live: 0.002 }));
    first
}

/// The same stuff for small pieces. They are all edge, and rust begins at edges: as they come there would be nothing else to be seen of them. `rust`: how much of it has, all the same.
pub fn clean(m: Stuff, rust: f32) -> Stuff {
    m.weave(Weave::Cast).rust(rust - 0.12, 3.0).run(0.15)
}
/// Whatever has been made since there were so many paintings, painted again like that: for arms, whose castings come out of the box half rusted.
pub fn cleaned(k: &mut Bench, since: usize, rust: f32) {
    for t in &mut k.tiles[since..] {
        if t.stuff.glow > 0.0 || !matches!(t.stuff.weave, Weave::Plate(_) | Weave::Cast) { continue; }
        *t = Tile::of(clean(t.stuff, rust), t.w, t.h, Facing::Side, k.dice.next());
    }
}
/// A vertebra of few corners (70 triangles), one high in its own measure: a body, a spur at the back (+z), a wing on either side.
pub fn vertebra(k: &mut Bench, m: Stuff) -> crate::kit::Cast {
    k.cast(|k| {
        let ring = |y: f32, r: f32, z: f32| Bench::round(Vec3::new(0.0, y, z), Vec3::Y, r, 6);
        k.skin(&[ring(-0.42, 0.44, 0.0), ring(-0.10, 0.33, 0.0), ring(0.14, 0.33, 0.0), ring(0.42, 0.44, 0.0)], [true, true], m);
        k.gut(&[(Vec3::new(0.0, 0.10, 0.24), 0.20), (Vec3::new(0.0, 0.02, 0.62), 0.13), (Vec3::new(0.0, -0.26, 1.00), 0.03)], 4, m);
        for s in [-1.0, 1.0] { k.cone([s * 0.26, 0.06, 0.10], [s * 0.86, 0.02, 0.30], 0.15, 0.03, 4, m); }
    })
}
/// The parts of a throat, once there is a rig.
#[derive(Clone, Copy, Debug)]
pub struct Throat {
    pub n: usize,
    /// what carries all of it; its joint is where the neck ends
    pub seat: Id,
    pub ring: Option<Id>,
    /// the three fingers, at the root and at the second joint
    pub f: [Id; 3],
    pub a: [Option<Id>; 3],
    pub plug: Id,
    pub nib: Option<Id>,
    pub rod: Option<Id>,
    /// the lamps in its beads: green awake, amber gone quiet, red switched off
    pub bead: [Option<usize>; 3],
    pub end: [Option<Id>; 2],
    /// the first link of each lead, counted from its foot, and how many there are
    pub lead: [Option<(Id, usize)>; 2],
}
/// How many links a hose has that begins with that one.
pub fn links(rig: &Rig, first: Id) -> usize {
    rig.joins.iter().find_map(|j| match j { Join::Cord(c) if c.links.first() == Some(&first) => Some(c.links.len()), _ => None }).unwrap_or(0)
}
impl Throat {
    pub fn of(rig: &Rig, n: usize) -> Throat {
        let q = &NAMES[n.min(5)];
        let lamp = |b: &str| rig.has(b).and_then(|b| rig.lamps.iter().position(|l| l.bone == b));
        Throat { n, seat: rig.bone(q.seat), ring: rig.has(q.ring), f: q.f.map(|f| rig.bone(f)), a: q.a.map(|a| rig.has(a)), plug: rig.bone(q.plug), nib: rig.has(q.nib), rod: rig.has(q.rod), bead: q.bead.map(lamp), end: q.end.map(|e| rig.has(e)), lead: q.first.map(|l| rig.has(l).map(|l| (l, links(rig, l)))) }
    }
    /// Where the end of her neck belongs, and what is round it: for eyes and hands.
    pub fn home(&self) -> Spot { Spot::On(self.seat, Vec3::ZERO) }
    pub fn face(&self) -> Spot { Spot::On(self.seat, Vec3::new(0.0, 0.24, -0.21)) }
    pub fn nape(&self) -> Spot { Spot::On(self.seat, Vec3::new(0.0, 0.11, 0.20)) }
    /// All of it belongs to the score from now on ([`Score::mine`]).
    pub fn mine(&self, s: &mut Score) {
        s.mine(self.seat);
        for b in self.f.into_iter().chain([self.plug]).chain(self.a.into_iter().chain([self.ring, self.nib, self.rod]).chain(self.end).flatten()) { s.mine(b); }
        for l in self.bead.into_iter().flatten() { s.mine_lamp(l); }
    }
    /// A finger goes to where it has its two joints at such angles, outwards more, inwards less ([`grip`], [`WIDE`]).
    pub fn finger(&self, s: &mut Score, i: usize, t: f32, long: f32, to: [f32; 2], e: Ease) -> f32 {
        // (nothing yet: that is how it is from the first)
        let mut put = |b: Id, d: Dof, t: f32, long: f32, v: f32, e: Ease| if t <= 0.0 && long <= 0.0 { s.set(b, d, v) } else { s.go(b, d, t, long, v, e); };
        put(self.f[i], Dof::RX, t, long, to[0], e);
        if let Some(a) = self.a[i] { put(a, Dof::RX, t + long * 0.35, long * 0.65, to[1], e); }
        t + long
    }
    /// The plug: 0 home, where its pins are in her; so many metres up or (less than nought) down.
    pub fn plug(&self, s: &mut Score, t: f32, long: f32, up: f32, e: Ease) -> f32 {
        if t <= 0.0 && long <= 0.0 { s.set(self.plug, Dof::Y, up); return t; }
        s.go(self.plug, Dof::Y, t, long, up, e)
    }
    /// The end of a lead goes to a place, off its port by so much, and turns by so many degrees about x: hanging down is `HANGS`.
    pub fn end(&self, s: &mut Score, i: usize, t: f32, long: f32, off: P3, deg: f32, e: Ease) -> f32 {
        let Some(b) = self.end[i] else { return t };
        for (d, v) in [(Dof::X, off[0]), (Dof::Y, off[1]), (Dof::Z, off[2]), (Dof::RX, deg)] {
            if t <= 0.0 && long <= 0.0 { s.set(b, d, v) } else { s.go(b, d, t, long, v, e); }
        }
        t + long
    }
    /// Something runs through the leads from the machine into her, or (`back`) out of her: every link swells as it passes. Says when it is through.
    pub fn runs(&self, s: &mut Score, t: f32, secs: f32, thick: f32, back: bool) -> f32 {
        for (l, n) in self.lead.into_iter().flatten() { swells(s, l, n, t, secs, thick, back); }
        t + secs
    }
    /// Which bead burns: 0 green, 1 amber, 2 red; 3 none.
    pub fn beads(&self, s: &mut Score, t: f32, long: f32, which: usize) {
        for (i, l) in self.bead.into_iter().enumerate() { if let Some(l) = l { s.lamp(l, t, long, if i == which { 1.0 } else { 0.0 }); } }
    }
}
/// A swelling goes along a hose, link by link, from its foot (or towards it).
pub fn swells(s: &mut Score, first: Id, links: usize, t: f32, secs: f32, thick: f32, back: bool) -> f32 {
    let one = secs / (links as f32 + 2.0);
    for i in 0..links {
        let b = first + if back { links - 1 - i } else { i } as Id;
        let t = t + one * i as f32;
        let e = s.go(b, Dof::Size, t, one * 1.3, thick, Ease::Soft);
        s.go(b, Dof::Size, e, one * 1.7, 0.0, Ease::Soft);
    }
    t + secs
}
/// How the end of a lead hangs that nobody has plugged in.
const HANGS: ([P3; 2], f32) = ([[0.030, -0.235, 0.035], [-0.030, -0.190, 0.030]], 72.0);
/// A finger that stands open, at its two joints.
pub const WIDE: [f32; 2] = [34.0, 6.0];

/// How the three fingers lie round a head of that size: the angles of their two joints, 0 as they were made (a jaw 22 cm from the middle).
pub fn grip(m: &Mind) -> [[f32; 2]; 3] {
    let size = if m.size.x > 0.05 { m.size } else { Vec3::new(0.40, 0.40, 0.42) };
    // (how far out a cheek is at the corner of the jaw, and the back of the head; whoever is all neck and eyes is held by the neck)
    let (side, back) = if m.class == 4 { (0.075, 0.070) } else { ((0.200 + (size.x - 0.36) * 0.20).clamp(0.185, 0.262), (0.168 + (size.z - 0.41) * 0.34).clamp(0.150, 0.222)) };
    let one = |r: f32| {
        // the second joint keeps to the skull while the first goes round it; then the first is asked again
        let b = ((r - 0.217) * 260.0 - 4.0).clamp(-26.0, 6.0);
        let (mut lo, mut hi) = (-44.0f32, 30.0f32);
        for _ in 0..12 {
            let a = (lo + hi) * 0.5;
            if pad(a, b)[0] > r + 0.006 { hi = a } else { lo = a }
        }
        [(lo + hi) * 0.5, b]
    };
    [one(side), one(side), one(back)]
}
/// Where the pad of a finger is with its joints at such angles: how far from the middle of the neck, and how high above its end.
fn pad(a: f32, b: f32) -> [f32; 2] {
    let turn = |v: [f32; 2], deg: f32| { let (s, c) = deg.to_radians().sin_cos(); [v[0] * c + v[1] * s, v[1] * c - v[0] * s] };
    let (j, p) = (turn(JOINT, a), turn(PAD, a + b));
    [ROOT[0] + j[0] + p[0], ROOT[1] + j[1] + p[1]]
}

// ------------------------------------------------------------------------------------------------ what a throat does by itself

/// One beat of the oil, `x` in beats: two strokes close together, and then nothing for a while.
fn stroke(x: f32) -> f32 {
    let x = x.rem_euclid(1.0);
    let hump = |at: f32, wide: f32| { let d = ((x - at) / wide).abs(); if d < 1.0 { let u = 1.0 - d; u * u * (3.0 - 2.0 * u) } else { 0.0 } };
    hump(0.14, 0.13) + 0.55 * hump(0.42, 0.12)
}
/// How often the oil beats in the leads of somebody who feels like that, to the minute: for whoever makes it heard.
pub fn beats(m: &Mind) -> f32 {
    if !m.there { 0.0 } else if !m.on { 14.0 } else { 50.0 + 60.0 * soft((m.fear - 0.35) / 0.3) }
}
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// The clock that a limb goes by in a habit. When somebody beside it has been taken it stands still for two seconds; and makes up for it afterwards.
pub fn clock(now: &Now) -> f32 {
    let lost = now.clocks.lost;
    now.clock - if lost < 0.0 { 0.0 } else if lost < 2.0 { lost } else { 2.0 * (1.0 - ((lost - 2.0) / 38.0).min(1.0)) }
}
/// How long ago a place was emptied, as a share of the way from held to open: 0 somebody is in it, 1 nobody.
pub fn empty(now: &Now, n: usize) -> f32 {
    let e = now.clocks.empty;
    match (now.heads[n].there, e >= 0.0) { (true, true) => 0.0, (true, false) => since(e, 0.4, 0.4), (false, true) => since(e, 0.4, 0.4), (false, false) => 1.0 }
}

/// The oil in whatever leads to somebody's neck, at a moment: for a machine that has a gut of its own.
#[derive(Clone, Copy, Debug)]
pub struct Oil { clock: f32, fear: f32, awake: bool, much: f32 }
impl Oil {
    pub fn of(now: &Now, n: usize) -> Oil {
        let m = &now.heads[n.min(5)];
        let seed = mix(now.seed as u64 ^ (n as u64) << 32);
        let shock = if now.clocks.lost >= 0.0 { 1.0 - soft(now.clocks.lost / 40.0) } else { 0.0 };
        let awake = m.awake();
        // (whoever has just been put in is connected last of all)
        let much = if awake { 1.0 } else { 0.30 } * (1.0 - empty(now, n)) * if now.clocks.empty < 0.0 { soft(-now.clocks.empty / 1.5) } else { 1.0 };
        Oil { clock: now.clock + (seed % 1000) as f32 * 0.37, fear: soft((m.fear - 0.35) / 0.3).max(shock), awake, much }
    }
    /// How full it is, 0 .. about 1, so many beats behind the neck. Slow and fast beat side by side, and one of them is seen: so nothing jumps when somebody takes fright.
    pub fn at(&self, back: f32) -> f32 {
        let c = self.clock;
        self.much * if self.awake { stroke(c * 50.0 / 60.0 - back) * (1.0 - self.fear) + stroke(c * 110.0 / 60.0 - back) * self.fear * 1.15 } else { stroke(c * 14.0 / 60.0 - back) }
    }
    /// It runs along a hose from its foot to the neck: every link swells as it passes, by so much of itself.
    pub fn runs(&self, p: &mut Pose, first: Id, links: usize, thick: f32) {
        for i in 0..links {
            let v = 1.0 + thick * self.at((links - i) as f32 * -0.035 + links as f32 * 0.035);
            p.grow[first as usize + i] *= Vec3::new(v, 1.0, v);
        }
    }
}

/// What every throat does by itself: the oil beats in its leads, twice as fast when there is fear in it or a neighbour has been taken; the fingers give a little with each beat, and hold faster
/// when somebody looks; whoever is switched off has sunk; a bead says how things are. And with nobody in it, it feels about. Call it first in a machine's habit, for each of its places.
pub fn alive(rig: &Rig, p: &mut Pose, now: &Now, n: usize) {
    let q = Throat::of(rig, n);
    let m = &now.heads[n.min(5)];
    let seed = mix(now.seed as u64 ^ (n as u64) << 32);
    let c = now.clock + (seed % 1000) as f32 * 0.37;
    let gone = empty(now, n);
    let awake = m.awake();
    let (stare, near) = (since(now.clocks.stare, 0.7, 1.4), since(now.clocks.near, 1.0, 2.5));
    // (afraid; or somebody beside it was there a moment ago, and is not any more)
    let fear = Oil::of(now, n).fear;
    let quiet = soft((m.mute - 0.62) / 0.16);
    // ---- the beads
    let blink = (0.55 + 0.45 * (c * 0.9).sin()) * (1.0 - 0.5 * m.talk);
    // (and while she speaks it speaks with her)
    let says = 1.0 - 0.55 * m.talk * soft(stir(c * 7.0, seed ^ 53) * 1.6);
    for (i, v) in [(0, if awake { (1.0 - quiet) * says } else { 0.0 }), (1, if awake { quiet * (0.55 + 0.45 * blink) } else { 0.0 }), (2, if m.there && !m.on { 0.8 } else { 0.0 })] {
        if let Some(l) = q.bead[i] { p.lamp[l] *= v * (1.0 - gone); }
    }
    // ---- the oil
    let oil = Oil::of(now, n);
    for (l, links) in q.lead.into_iter().flatten() { oil.runs(p, l, links, 0.30); }
    // ---- the fingers
    let held = grip(m);
    let hard = oil.at(0.0);
    let t_lost = now.clocks.empty.max(0.0);
    // (for so long it goes on looking for whoever was in it; then now and then; and whenever somebody comes near)
    let long = 7.0 + (seed >> 20) as f32 % 13.0;
    let again = { let every = 34.0 + (seed >> 32) as f32 % 40.0; let x = (now.clock + seed as u32 as f32 % 97.0).rem_euclid(every); soft(x / 1.2) * soft((6.5 - x) / 1.6) };
    let seeks = gone * if now.clocks.empty >= 0.0 { (1.0 - soft((t_lost - long) / 3.0)).max(again * 0.8) } else { again * 0.8 }.max(near * 0.85).max(0.10);
    for i in 0..3 {
        let s = seed ^ (i as u64 + 1) * 0x9E37;
        // shut: with the beat, a little; harder when it is looked at, or afraid; looser when it is glad
        let close = -(0.9 * stare + 1.3 * fear * hard + 0.5 * hard) + 1.6 * soft(m.glad) * (1.0 - stare);
        // open: each by itself, one of them now and then nearly shut
        let one = c * 0.33 + i as f32 * 0.37;
        let snatch = soft((stir(one, s) - 0.42) * 4.0) * seeks;
        let wide = [WIDE[0] - 7.0 + 8.0 * seeks + stir(c * 0.55, s ^ 5) * (2.0 + 9.0 * seeks) - 30.0 * snatch, WIDE[1] + stir(c * 0.7, s ^ 7) * (3.0 + 13.0 * seeks) - 16.0 * snatch];
        p.turn(q.f[i], Vec3::X, (held[i][0] + close) * (1.0 - gone) + wide[0] * gone);
        if let Some(a) = q.a[i] { p.turn(a, Vec3::X, (held[i][1] + close * 0.6) * (1.0 - gone) + wide[1] * gone); }
    }
    // ---- the plug: home, or going after the neck
    let up = stir(c * 0.45, seed ^ 11) * 0.5 + 0.5;
    p.slide(q.plug, Vec3::Y * gone * (-0.062 + seeks * (0.085 + 0.055 * up)));
    let (bx, bz) = (stir(c * 0.8, seed ^ 13), stir(c * 0.73, seed ^ 17));
    p.turn(q.plug, Vec3::X, bx * 15.0 * seeks);
    p.turn(q.plug, Vec3::Z, bz * 15.0 * seeks);
    if let Some(b) = q.nib { p.turn(b, Vec3::X, stir(c * 1.3, seed ^ 19) * 34.0 * seeks); p.turn(b, Vec3::Z, stir(c * 1.2, seed ^ 23) * 34.0 * seeks); }
    // ---- the ends of the leads hang, and lift themselves
    for i in 0..2 {
        let Some(e) = q.end[i] else { continue };
        let s = seed ^ (i as u64 + 41) * 77;
        let lift = seeks * (0.35 + 0.65 * soft(stir(c * 0.4, s) * 0.5 + 0.5));
        let (h, deg) = (Vec3::from(HANGS.0[i]), HANGS.1);
        let feel = Vec3::new(stir(c * 0.9, s ^ 1) * 0.055, stir(c * 0.8, s ^ 2) * 0.035, stir(c * 0.7, s ^ 3) * 0.030) * seeks;
        p.slide(e, (h * (1.0 - 0.72 * lift) + feel + Vec3::Z * 0.03 * lift) * gone);
        p.turn(e, Vec3::X, deg * (1.0 - lift) * gone);
        // (a head that is not as deep: its nape is nearer)
        if i == 0 { p.slide(e, Vec3::Z * nape(m) * (1.0 - gone)); }
    }
    // ---- and all of it: it breathes, hangs its head, sinks when it is put out, draws itself in when it is afraid
    let is = 1.0 - gone;
    let off = if m.there && !m.on { 1.0 } else { 0.0 };
    let breath = (c * TAU * if awake { 0.22 + 0.0 * fear } else { 0.0 }).sin() * if awake { 0.0022 } else { 0.0 };
    p.slide(q.seat, Vec3::Y * is * (breath - 0.016 * off - 0.010 * fear + 0.006 * soft(m.glad)) + Vec3::Z * is * 0.010 * fear);
    p.turn(q.seat, Vec3::X, is * (SUNK * off - 6.0 * quiet * (1.0 - off) + 2.0 * fear + stir(c * 0.19, seed ^ 29) * 0.9 * (1.0 - off)));
    p.turn(q.seat, Vec3::Z, is * (lean(seed) * off + stir(c * 0.15, seed ^ 31) * 1.1 * (1.0 - off)));
    p.turn(q.seat, Vec3::Y, is * stir(c * 0.17, seed ^ 37) * 2.4 * (1.0 - off));
    if fear > 0.5 && awake { p.slide(q.seat, Vec3::new(stir(c * 13.0, seed ^ 43), 0.0, stir(c * 12.0, seed ^ 47)) * 0.0012 * fear); }
    // (it hurts: now and then all of it jerks to one side, and the collar holds)
    let hurts = soft((m.pain - 0.25) / 0.4) * if awake { is } else { 0.0 };
    if hurts > 0.0 { let x = (c * 0.9).rem_euclid(1.0); let k = soft(x / 0.06) * (1.0 - soft((x - 0.10) / 0.5)) * hurts; p.turn(q.seat, Vec3::Z, 5.0 * k * if (c * 0.9).floor() as i64 & 1 == 0 { 1.0 } else { -1.0 }); p.turn(q.seat, Vec3::X, 3.0 * k); }
}
/// How far forward a head hangs that has been switched off, in degrees; and to which side.
const SUNK: f32 = -9.0;
fn lean(seed: u64) -> f32 {
    ((seed >> 44) % 9) as f32 - 4.0
}
/// How much nearer the nape is than it was made for.
fn nape(m: &Mind) -> f32 {
    match m.class { 0 => -0.055, 1 => -0.030, 3 => 0.020, 4 => -0.140, _ => if m.size.z > 0.05 { ((m.size.z - 0.50) * 0.30).clamp(-0.02, 0.02) } else { 0.0 } }
}

/// What a machine does to the face of whoever is in it by itself, with no score running: the lamp burns behind the eyes of whoever is lit. The game lays it on under whatever a score says.
/// (A machine that does nothing of the kind is not named here.)
pub fn face(make: &str, spec: &Spec, now: &Now, n: usize) -> crate::body::Mask {
    let _ = (spec, n);
    match make {
        "lamp" => head_lamp::face(now),
        "bell" => head_bell::face(now),
        _ => Default::default(),
    }
}

// ------------------------------------------------------------------------------------------------ mood is movement

/// How somebody feels, as far as one can see it in what they move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Even,
    /// all the way, and a kindness on top of it
    Glad,
    /// at once, too far, trembling, and close to its own face
    Afraid,
    /// too hard, and no word
    Cross,
    /// late, slowly, two thirds of the way, and something left out
    Quiet,
    /// it stops half way. Then the house finishes it
    Lost,
}
/// Mood as a way of moving: laid over whatever is to be done.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    pub mood: Mood,
    /// so long before it begins, in seconds
    pub waits: f32,
    /// so many times as fast
    pub pace: f32,
    /// how it goes
    pub ease: Ease,
    /// how much of the way it goes
    pub far: f32,
    /// and how much of it too far, before it comes back
    pub past: f32,
    /// how it trembles, in metres (as degrees: a hundred times as much)
    pub tremor: f32,
    /// how hard it arrives, 1 as anything does
    pub hard: f32,
}
impl Manner {
    pub fn of(m: &Mind) -> Manner {
        let even = Manner { mood: Mood::Even, waits: 0.12, pace: 1.0, ease: Ease::Soft, far: 1.0, past: 0.0, tremor: 0.0, hard: 1.0 };
        if m.mute > 0.9 { Manner { mood: Mood::Lost, waits: 1.1, pace: 0.65, ease: Ease::Oil, hard: 0.7, ..even } }
        else if m.mute > 0.7 { Manner { mood: Mood::Quiet, waits: 0.9, pace: 0.7, ease: Ease::Notch(3), far: 0.67, hard: 0.6, ..even } }
        else if m.fear > 0.5 { Manner { mood: Mood::Afraid, waits: 0.0, pace: 1.35, ease: Ease::Snap, past: 0.08, tremor: 0.012 * m.fear * m.fear, ..even } }
        else if m.cross > 0.4 { Manner { mood: Mood::Cross, waits: 0.2, ease: Ease::Hit, hard: 1.6, ..even } }
        else if m.glad > 0.3 { Manner { mood: Mood::Glad, waits: 0.05, pace: 1.1, ease: Ease::Snap, ..even } }
        else { even }
    }
    pub fn is(&self, m: Mood) -> bool { self.mood == m }
    /// Does it do the kind thing? leave something out? show that it is afraid?
    pub fn kind(&self) -> bool { self.mood == Mood::Glad }
    pub fn omits(&self) -> bool { matches!(self.mood, Mood::Quiet | Mood::Lost) }
    pub fn tells(&self) -> bool { self.mood == Mood::Afraid }
    /// So many seconds, as fast as it moves.
    pub fn secs(&self, long: f32) -> f32 { long / self.pace }
    /// Any movement on the way: at the pace it has, and as far as it goes, without waiting.
    pub fn plain(&self, t: f32, long: f32) -> Act {
        let long = self.secs(long);
        Act { t, long, ease: if self.mood == Mood::Lost { Ease::Oil } else { self.ease }, far: if self.mood == Mood::Lost { 1.0 } else { self.far }, past: self.past, tremor: self.tremor, halts: None, done: t + long }
    }
    /// The movement on which it all depends. It waits first; and whoever has given up stops half way for one to three seconds, and is then driven through the rest ([`Act::house`]).
    pub fn act(&self, s: &mut Score, t: f32, long: f32) -> Act {
        let mut a = self.plain(t + self.waits * s.dice.range(0.7, 1.3), long);
        if self.mood == Mood::Lost {
            let (up, hangs, on) = (a.long * 0.8, s.dice.range(1.0, 3.0), 0.34);
            let all = up + hangs + on;
            a.ease = Ease::Driven((up / all * 100.0).round() as u8, ((up + hangs) / all * 100.0).round() as u8);
            a.long = all;
            a.halts = Some([a.t + up, a.t + up + hangs]);
        }
        a.done = a.t + a.long;
        a
    }
    /// A part trembles about where it is, as much as this mood does; `much` 1 is ordinary. Nothing happens to whoever is not afraid.
    pub fn trembles(&self, s: &mut Score, b: Id, d: Dof, t: f32, long: f32, much: f32) {
        if self.tremor <= 0.0 { return; }
        let v = s.now(b, d, t);
        let k = self.tremor * much * if matches!(d, Dof::RX | Dof::RY | Dof::RZ) { 100.0 } else { 1.0 };
        let mut q = t;
        while q < t + long - 0.09 {
            let one = s.dice.range(0.045, 0.085);
            q = s.go(b, d, q, one, v + s.dice.clone().range(-1.0, 1.0) * k, Ease::Soft);
            s.dice.next();
        }
        s.go(b, d, q, 0.08, v, Ease::Soft);
    }
}
/// One movement as somebody in that mood makes it: when it sets out, how long it takes, how it goes and how far. Lay it over as many parts and arms as go together.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub t: f32,
    pub long: f32,
    pub ease: Ease,
    pub far: f32,
    pub past: f32,
    pub tremor: f32,
    /// whoever gives up half way: when; and when the house takes over
    pub halts: Option<[f32; 2]>,
    pub done: f32,
}
impl Act {
    /// A part goes there, or as much of the way as it goes in that mood. Says when.
    pub fn go(&self, s: &mut Score, b: Id, d: Dof, to: f32) -> f32 {
        self.late(s, b, d, to, 0.0)
    }
    /// The same, so many seconds after the others.
    pub fn late(&self, s: &mut Score, b: Id, d: Dof, to: f32, late: f32) -> f32 {
        let t = self.t + late;
        let was = s.now(b, d, t);
        let v = was + (to - was) * self.far;
        if self.past > 0.0 && self.halts.is_none() {
            s.go(b, d, t, self.long * 0.72, v + (v - was) * self.past, self.ease);
            return s.go(b, d, t + self.long * 0.72, self.long * 0.28, v, Ease::Soft);
        }
        s.go(b, d, t, self.long, v, self.ease)
    }
    /// An arm goes there; it swings out by `arc` on the way.
    pub fn over(&self, s: &mut Score, h: &mut Hand, at: Spot, arc: P3) {
        h.t = h.t.max(self.t);
        if self.tremor > 0.0 { s.shake(h, self.long + 0.6, self.tremor, 9.0); }
        s.over(h, at, self.long, self.ease, arc);
    }
    pub fn to(&self, s: &mut Score, h: &mut Hand, at: Spot) {
        self.over(s, h, at, [0.0; 3]);
    }
    /// The house finishes it: one hard beat in the leads, the fingers close by a hair, and the eyes have to watch what is being done with it. Nothing happens to whoever has gone all the way
    /// by themselves.
    pub fn house(&self, s: &mut Score, q: &Throat, limb: Spot) {
        let Some([a, b]) = self.halts else { return };
        let who = q.n as u8;
        s.sees(who, a, Some(limb));
        q.runs(s, b - 0.30, 0.42, 0.75, false);
        for i in 0..3 { let v = s.now(q.f[i], Dof::RX, b); s.go(q.f[i], Dof::RX, b - 0.05, 0.10, v - 2.2, Ease::Hit); s.go(q.f[i], Dof::RX, b + 0.5, 0.8, v, Ease::Soft); }
        s.eyes(who, b - 0.10, Some(limb));
        s.eyes(who, self.done + 0.9, None);
        s.sound(b - 0.28, "arm.mill.head.gut", q.nape(), 0.35, 0.8);
        s.cue(b, What::Dread(0.12));
        s.cue(b, What::Hurt(0.06));
    }
}

// ------------------------------------------------------------------------------------------------ whoever sits in it

/// How many places it has.
pub fn places(rig: &Rig) -> usize {
    NAMES.iter().take_while(|n| rig.sockets.iter().any(|s| s.name == n.neck)).count()
}
/// Which body whoever uses it is: they come after the heads.
pub fn user(rig: &Rig) -> u8 {
    places(rig) as u8
}
/// Where a head is that whoever uses it holds before them in both hands, looking at them; and how it is turned there.
pub fn in_hands(rig: &Rig) -> (Spot, Quat) {
    (Spot::Of(user(rig), J::Chest, Vec3::new(0.0, -0.06, -0.40)), Quat::from_rotation_y(PI))
}
/// Every head in its place, for a machine's own options: say it first, then whatever is measured from them has something to be measured from.
pub fn sits(s: &mut Score, rig: &Rig) {
    for n in 0..places(rig) { s.perch(n as u8, 0.0, 0.0, Spot::On(rig.bone(NAMES[n].seat), Vec3::ZERO), Quat::IDENTITY, Ease::Line); }
}
/// Is whoever this is about awake as it begins?
pub fn awake(j: &Job) -> bool {
    if j.mind.there { j.mind.on } else { j.awake }
}
/// How they feel, if the job says so.
pub fn mind(j: &Job) -> Mind {
    if j.mind.there { j.mind } else { Mind { there: true, on: j.awake, size: Vec3::new(0.40, 0.40, 0.42), class: 2, fear: 0.1, ..Default::default() } }
}

/// What a machine knows of whoever sits in it while a score is running: nothing has happened to them before it has. The game knows at once that somebody has been put in, taken out,
/// switched off; this puts `Now` back to how things were until the moment in the score at which it is done. Ask it before the habit.
pub fn meanwhile(now: &mut Now, make: &Make, s: &Score, j: &Job) {
    let Some(t) = now.t else { return };
    let at = changes(make, s, j).unwrap_or(0.0);
    let one = make.sort == Sort::Head && !now.heads.iter().enumerate().any(|(i, h)| i != j.place as usize && h.there);
    let m = &mut now.heads[j.place.min(5) as usize];
    match make.options.get(j.option as usize).map_or("", |o| o.id) {
        "in" => { *m = if t < at { Mind::default() } else { Mind { there: true, ..mind(j) } }; if one { now.clocks.empty = if t < at { 99.0 } else { at - t }; } }
        "out" | "torn" | "thief" => { *m = if t < at { Mind { there: true, ..mind(j) } } else { Mind::default() }; if one { now.clocks.empty = if t < at { -99.0 } else { t - at }; } }
        // (a lamp burns when it has been lit)
        "lit" => now.state = (t >= at) as u8 as f32,
        "dawn" | "pull" if make.id == "lamp" => now.state = (t < at) as u8 as f32,
        "dark" => m.on = t < at,
        "wake" => m.on = t >= at,
        // (the drum beside a waking frame counts on when it goes dark, and not before)
        "again" if make.id == "frame" => if t < at { now.state = (now.state - [1.0, 10.0, 100.0][j.place.min(2) as usize]).max(0.0) },
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
        "price" if j.mind.tag > 0.0 => m.tag = if t < at { j.mind.tag } else { j.much },
        _ => {}
    }
}

/// When what is done makes another thing of it, and it does something else by itself from then on: of nobody somebody, of dark light. Nothing, if it does not.
fn changes(make: &Make, s: &Score, j: &Job) -> Option<f32> {
    let when = |f: Deed| s.cues.iter().find(|c| matches!(c.what, What::Deed(d) if d == f)).map(|c| c.t);
    match make.options.get(j.option as usize).map_or("", |o| o.id) {
        "in" | "out" | "torn" | "thief" | "lit" | "price" => when(Deed::Serve(0)),
        "dawn" | "pull" if make.id == "lamp" => when(Deed::Serve(0)),
        "dark" => when(Deed::Quiet),
        "again" if make.id == "frame" => when(Deed::Quiet),
        "wake" => when(Deed::Wake),
        _ => None,
    }
}
/// What [`meanwhile`] says has happened has happened between two pictures, and whatever a machine does by itself would be somewhere else in the next. So for the best part of a second after
/// that it is still partly as it was. For whoever draws one: after the habit, and before the score is laid over it.
#[allow(clippy::too_many_arguments)]
pub fn by_degrees(p: &mut Pose, rig: &Rig, spec: &Spec, make: &Make, now: &Now, s: &Score, j: &Job) {
    let (Some(t), Some(at), Sort::Head) = (now.t, changes(make, s, j), make.sort) else { return };
    // (as the score ends it has to be over: there the habit is what everything goes back to)
    let long = (s.long - 0.45 - at).clamp(0.12, 0.85);
    if t < at || t >= at + long { return; }
    let mut was = *now;
    was.t = Some(at - 1e-3);
    meanwhile(&mut was, make, s, j);
    was.t = now.t;
    let mut q = rig.still();
    (q.now, q.rate) = (p.now, p.rate);
    (make.habit)(rig, spec, &mut q, &was);
    let k = soft((t - at) / long);
    for i in 0..p.slide.len() {
        (p.slide[i], p.turn[i], p.grow[i]) = (q.slide[i].lerp(p.slide[i], k), q.turn[i].slerp(p.turn[i], k), q.grow[i].lerp(p.grow[i], k));
        p.heat[i] = q.heat[i] + (p.heat[i] - q.heat[i]) * k;
    }
    for (a, b) in p.lamp.iter_mut().zip(&q.lamp) { *a = b + (*a - b) * k; }
    for i in 0..p.reach.len() {
        match (&mut p.reach[i], &q.reach[i]) {
            // (it goes by the same marks as before, and they are on their way already: only its hand has to be turned)
            (Some(a), Some(b)) if (a.from, a.to, a.way.0, a.way.1) == (b.from, b.to, b.way.0, b.way.1) => {
                let turn = (a.roll - b.roll + 180.0).rem_euclid(360.0) - 180.0;
                (a.roll, a.open, a.mix) = (b.roll + turn * k, b.open + (a.open - b.open) * k, b.mix + (a.mix - b.mix) * k);
            }
            // (otherwise an arm knows by itself how to be between two places)
            (_, Some(b)) => p.was[i] = Some((*b, 1.0 - k)),
            _ => {}
        }
    }
}

// ------------------------------------------------------------------------------------------------ the seven that all of them have

/// The one limb a machine has given to whoever is in it, as the shared scores need to know it. Three things have to be said of it; the rest only of some.
///
/// Whatever it moves here should belong to the score (`s.mine(part)` in [`Limb::lies`] when `t` and `long` are nought), for it has a habit of its own.
pub trait Limb {
    /// It goes to where it lies: limp, where its own weight takes it, because nobody moves it (`life` 0), or as it rests when somebody does (1). From `t` on, within `long`; if both are nought,
    /// that is how it is when the score begins. Says when it is there.
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32;
    /// It does the one thing it is there for, small and once, from limp and back to limp: before there is anybody in the eyes; as a twitch; when a needle has found it. `i` says which way,
    /// if it has several. Says when it is over.
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32;
    /// Where one sees it, for eyes that have to watch it.
    fn at(&self, rig: &Rig) -> Spot;
    // ---- what only some of them have
    /// The collar comes to the hands, or whatever carries it does, and says when it is there: a neck that bows, a place that slides out. To be filled or emptied; and so that somebody can
    /// see to her, or wipe her face.
    fn comes(&self, _s: &mut Score, _rig: &Rig, _j: &Job, t: f32) -> f32 { t }
    /// And goes back, with somebody in it or with nobody.
    fn goes(&self, _s: &mut Score, _rig: &Rig, _j: &Job, t: f32) -> f32 { t }
    /// It has hands of its own, and fetches the head from whoever brings it ([`Score::perch`], from [`in_hands`]): when it has it a finger's breadth over the ring, it says so.
    fn fetches(&self, _s: &mut Score, _rig: &Rig, _j: &Job, _t: f32) -> Option<f32> { None }
    /// And gives it away: from a hand's breadth over the ring to whoever takes it.
    fn gives(&self, _s: &mut Score, _rig: &Rig, _j: &Job, _t: f32) -> Option<f32> { None }
    /// Whatever else has to be fastened to her once the leads are in: paper, rods, wires. Says when it is.
    fn fastens(&self, _s: &mut Score, _rig: &Rig, _j: &Job, t: f32) -> f32 { t }
    /// And undone, before the plug goes.
    fn undoes(&self, _s: &mut Score, _rig: &Rig, _j: &Job, t: f32) -> f32 { t }
    /// A lead (0 at the nape, 1 under the jaw) is being drawn, from `t` on for so long: whoever has a hand may help, or hold on to the sleeve.
    fn helps(&self, _s: &mut Score, _rig: &Rig, _j: &Job, _lead: usize, _t: f32, _long: f32) {}
    /// She has been torn out of it at `t`: what it does then, and until when. As a rule it falls where it is; a neck that nobody holds up any more goes down with it.
    fn bereft(&self, s: &mut Score, rig: &Rig, _j: &Job, t: f32) -> f32 { self.lies(s, rig, 0.0, t, 0.35) }
    /// Somebody goes over the face with a cloth from `t` until then: it holds itself out of the way.
    fn aside(&self, _s: &mut Score, _rig: &Rig, _j: &Job, _t: f32, _until: f32) {}
}

/// Write the score of one of the seven that all of them have, if that is what has been asked for (`Job::option` below [`OWN`]). Otherwise it does nothing and says so.
pub fn shared(s: &mut Score, rig: &Rig, _spec: &Spec, j: &Job, limb: &dyn Limb) -> bool {
    sits(s, rig);
    match SHARED.get(j.option as usize).map_or("", |o| o.id) {
        "in" => goes_in(s, rig, j, limb),
        "out" => goes_out(s, rig, j, limb),
        "torn" => is_torn(s, rig, j, limb),
        "dark" => goes_dark(s, rig, j, limb),
        "wake" => wakes(s, rig, j, limb),
        "mend" => is_mended(s, rig, j, limb),
        "wiped" => is_wiped(s, rig, j, limb),
        _ => return false,
    }
    true
}
/// Everything a face can do, one after another, as current runs through it.
const ALL_IT_CAN: [Feeling; 6] = [Feeling::Joy, Feeling::Fear, Feeling::Grief, Feeling::Anger, Feeling::Pain, Feeling::Surprise];

/// Somebody is put in: 4.4 s, and whatever the machine needs to come and fetch them.
fn goes_in(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("in");
    let k = d.range(0.85, 1.18);
    let on = awake(j);
    q.mine(s);
    // ---- nobody is in it: the fingers stand open, the plug is down, the leads hang, and the limb lies as it fell
    limb.lies(s, rig, 0.0, 0.0, 0.0);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, [WIDE[0] - 7.0, WIDE[1]], Ease::Line); }
    q.plug(s, 0.0, 0.0, -0.062, Ease::Line);
    for i in 0..2 { q.end(s, i, 0.0, 0.0, HANGS.0[i], HANGS.1, Ease::Line); }
    q.beads(s, 0.0, 0.0, 3);
    let (hands, turn) = in_hands(rig);
    s.perch(who, 0.0, 0.0, hands, turn, Ease::Line);
    s.fight(who, 0.0, 0.1, if on { 0.35 + 0.5 * m.fear } else { 0.0 });
    // ---- it comes to meet the neck, and opens its fingers one by one
    let over = Spot::On(q.seat, Vec3::Y * 0.030);
    let mut order = [0usize, 1, 2];
    d.shuffle(&mut order);
    let mut t = match limb.fetches(s, rig, j, 0.0) {
        Some(t) => t,
        None => {
            let t = limb.comes(s, rig, j, 0.0);
            s.go(q.seat, Dof::Y, t, 0.42 * k, 0.060, Ease::Stalk);
            // (one holds her over it, and lets her down)
            s.perch(who, t + 0.03, 0.31 * k, Spot::On(q.seat, Vec3::new(0.0, 0.17, -0.06)), Quat::IDENTITY, Ease::Soft);
            s.perch(who, t + 0.04 + 0.31 * k, 0.17 * k, over, Quat::IDENTITY, Ease::Soft);
            if on { s.sees(who, 0.0, Some(q.home())); }
            t + 0.50 * k
        }
    };
    for (i, f) in order.into_iter().enumerate() { q.finger(s, f, (t - 0.50 * k + 0.09 * i as f32).max(0.01), 0.22, WIDE, Ease::Out); }
    // ---- the ring turns under it until the key has found its slot; it may miss, and scrape
    let neck = q.home();
    s.sound(t, "arm.mill.head.ring", neck, 0.5, d.range(0.92, 1.08));
    let mut at = 0.0f32;
    for _ in 0..d.weighted(&[1.0, 1.1, 0.6]) {
        at = if at > 0.0 { -d.range(8.0, 20.0) } else { d.range(8.0, 20.0) };
        let long = d.range(0.20, 0.32) * k;
        if let Some(r) = q.ring { s.go(r, Dof::RY, t, long, at, Ease::Notch(3)); }
        s.perch(who, t, long, Spot::On(q.seat, Vec3::Y * 0.024), Quat::from_rotation_y((at * 0.22).to_radians()), Ease::Notch(3));
        s.sound(t + long * 0.4, "arm.mill.head.key", neck, 0.35, d.range(0.85, 1.05));
        s.fx(t + long * 0.3, 0.10, Fx::Dust, Spot::On(q.seat, Vec3::new(0.05, 0.0, -0.09)), [0.0, -1.0, -0.4], 0.25);
        t += long + 0.06;
    }
    let long = d.range(0.16, 0.26) * k;
    if let Some(r) = q.ring { s.go(r, Dof::RY, t, long, 0.0, Ease::Snap); }
    // it is in: neck and ring go down together
    t += long;
    s.perch(who, t, 0.10, neck, Quat::IDENTITY, Ease::Hit);
    s.go(q.seat, Dof::Y, t, 0.26, 0.0, Ease::Hit);
    s.sound(t + 0.09, "arm.mill.head.key", neck, 0.7, 1.15);
    s.cue(t + 0.10, What::Jolt(0.02));
    t += 0.34 * k;
    // ---- the fingers come home, one after another; the last waits until the head has stopped looking round
    d.shuffle(&mut order);
    if on {
        s.sees(who, t - 0.2, Some(Spot::On(q.f[order[0]], Vec3::new(0.0, 0.2, 0.1))));
        s.sees(who, t + 0.35, Some(limb.at(rig)));
    }
    for (i, f) in order.into_iter().enumerate() {
        if i == 2 {
            let w = d.range(0.2, 0.9) * (0.7 + 0.7 * m.fear) * k;
            // (it stands over the cheek meanwhile, and lets itself be seen)
            q.finger(s, f, t, w * 0.5, [hold[f][0] + 15.0, hold[f][1] + 4.0], Ease::Stalk);
            t += w;
        }
        let e = q.finger(s, f, t, 0.19 * k, hold[f], Ease::Hit);
        s.sound(e - 0.03, "arm.mill.head.finger", Spot::On(q.f[f], Vec3::new(0.0, 0.15, 0.10)), 0.5, d.range(0.9, 1.15));
        s.perch(who, e - 0.03, 0.05, Spot::On(q.seat, Vec3::new(-0.004 * ROUND[f].to_radians().sin(), 0.0, -0.004 * ROUND[f].to_radians().cos())), Quat::IDENTITY, Ease::Out);
        s.perch(who, e + 0.02, 0.12, neck, Quat::IDENTITY, Ease::Soft);
        t += d.range(0.17, 0.27) * k;
    }
    // ---- the leads lift their ends already, and feel along the jaw; they go in when the plug has
    let feels = t - 0.35 * k;
    // ---- the plug rises, stops at the contacts, turns a quarter, and is home. And the face runs through everything it can do
    if on { s.sees(who, t - 0.1, None); }
    q.plug(s, t, 0.30 * k, -0.016, Ease::Oil);
    s.hum_to(t, 0.34 * k, "arm.on.mill.head.gut", neck, [0.05, 0.15], [0.8, 1.2]);
    t += 0.35 * k;
    s.go(q.plug, Dof::RY, t, 0.16, 90.0, Ease::Snap);
    t += 0.18;
    q.plug(s, t, 0.10, 0.0, Ease::Hit);
    s.sound(t + 0.08, "arm.mill.head.plug", neck, 0.65, d.range(0.94, 1.06));
    s.fx(t + 0.08, 0.14, Fx::Crackle, Spot::On(q.seat, Vec3::new(0.0, 0.03, -0.04)), [0.0, 1.0, -0.3], 0.6);
    s.cue(t + 0.09, What::Hurt(0.05));
    t += 0.11;
    let home = t;
    if on {
        s.power(who, t, 0.0, Some(2.0));
        s.power(who, t + 0.08, 0.05, Some(1.3));
        let mut six = ALL_IT_CAN;
        d.shuffle(&mut six);
        for (i, f) in six.into_iter().enumerate() {
            let one = 0.09;
            s.shows(who, t + one * i as f32, one, f, 1.0);
            for e in 0..2 { s.lid(who, e, t + one * i as f32, 0.02, Some(if d.chance(0.25) { 0.1 } else { d.range(0.8, 1.2) })); }
        }
        t += 0.09 * 6.0;
        // from here on there is nobody in the eyes
        s.power(who, t, 0.10, Some(0.22));
        for e in 0..2 { s.lid(who, e, t, 0.12, Some(0.62)); }
        s.eyes(who, t, Some(Spot::On(q.seat, Vec3::new(0.0, 0.18, -3.0))));
        s.fight(who, t - 0.5, 0.1, 0.0);
    }
    // ---- the ports: which lead is first, and whether it tries the ear before (one in seven)
    let first = d.below(2);
    let mut last = t;
    for (n, i) in [first, 1 - first].into_iter().enumerate() {
        if q.end[i].is_none() { continue; }
        let mut u = feels + 0.16 * n as f32;
        let goes = home + 0.10 + d.range(0.26, 0.40) * k * n as f32;
        if d.chance(0.15) { let r = d.range(0.20, 0.30) * k; q.end(s, i, u, r, if i == 0 { [0.17, 0.07, -0.13] } else { [-0.12, 0.10, -0.06] }, 10.0, Ease::Stalk); u += r + 0.10; }
        while u + 0.18 < goes {
            let r = d.range(0.13, 0.26) * k;
            q.end(s, i, u, r, [d.range(-0.055, 0.055), d.range(-0.075, 0.045), d.range(0.035, 0.065)], d.range(-14.0, 24.0), Ease::Stalk);
            u += r + 0.03;
        }
        let u = u.max(goes);
        q.end(s, i, u, 0.11, [0.0, 0.0, 0.045], 0.0, Ease::Snap);
        let deep = if i == 0 { nape(&m) } else { 0.0 };
        q.end(s, i, u + 0.11, 0.08, [0.0, 0.0, deep], 0.0, Ease::Hit);
        if let Some(b) = q.end[i] { s.go(b, Dof::RZ, u + 0.21, 0.12, 90.0, Ease::Snap); s.sound(u + 0.18, "arm.mill.head.port", Spot::On(b, Vec3::ZERO), 0.45, [0.9, 1.15][i]); }
        s.cue(u + 0.18, What::Hurt(0.03));
        // the oil comes
        if let Some((l, n)) = q.lead[i] { swells(s, l, n, u + 0.24, 0.38, 0.6, false); }
        last = last.max(u + 0.34);
    }
    t = last;
    // ---- whatever else belongs to her in this machine
    t = limb.fastens(s, rig, j, t);
    // ---- the limb tries itself, once, before there is anybody in the eyes
    if on {
        t = limb.tries(s, rig, t, d.below(3)) + d.range(0.05, 0.25);
    }
    t = limb.goes(s, rig, j, t);
    // ---- and there is somebody
    q.beads(s, t, 0.12, if !on { 2 } else if m.mute > 0.7 { 1 } else { 0 });
    s.sound(t, "arm.mill.head.tick", neck, 0.3, 1.3);
    s.deed(t, Deed::Serve(0));
    if on {
        s.power(who, t, 0.25, Some(1.0));
        s.power(who, t + 0.3, 0.05, None);
        comes_round(s, &mut d, who, t);
        s.eyes(who, t + 0.30, None);
        s.fight(who, t, 0.3, 0.35);
        // the first thing it looks at is what it has been given
        s.sees(who, t + 0.32, Some(limb.at(rig)));
        limb.lies(s, rig, 1.0, t + 0.1, 0.7 * k);
        s.say(t + 0.45, Voice::Head, "in");
        s.sees(who, t + 0.85, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
        s.end(t + 1.05);
    } else {
        s.go(q.seat, Dof::RX, t, 0.7, SUNK, Ease::Soft);
        s.go(q.seat, Dof::Y, t, 0.7, -0.016, Ease::Soft);
        s.end(t + 0.9);
    }
}
/// The lids flutter, and one is behind the other; after it they are nobody's but hers.
fn comes_round(s: &mut Score, d: &mut Dice, who: u8, t: f32) {
    for e in 0..2 {
        let mut q = t + if e == 1 { d.range(0.02, 0.10) } else { 0.0 };
        for i in 0..d.int(1, 3) { s.lid(who, e, q, 0.06, Some(if i == 0 { 0.25 } else { d.range(0.0, 0.2) })); q += d.range(0.09, 0.14); s.lid(who, e, q, 0.07, Some(d.range(0.55, 0.95))); q += d.range(0.08, 0.16); }
        s.lid(who, e, q, 0.10, Some(1.0));
        s.lid(who, e, q + 0.12, 0.02, None);
    }
}

/// And taken out: 5.2 s. The limb goes first: from here on nothing in this thing is hers.
fn goes_out(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("out");
    let k = d.range(0.86, 1.22);
    let on = awake(j);
    q.mine(s);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    q.end(s, 0, 0.0, 0.0, [0.0, 0.0, nape(&m)], 0.0, Ease::Line);
    limb.lies(s, rig, 1.0, 0.0, 0.0);
    s.fight(who, 0.0, 0.1, if on { 0.35 } else { 0.0 });
    q.beads(s, 0.0, 0.0, if !on { 2 } else if m.mute > 0.7 { 1 } else { 0 });
    // ---- it is laid down, and goes dead
    if on { s.sees(who, 0.05, Some(limb.at(rig))); }
    q.runs(s, 0.15, 0.7 * k, 0.45, true);
    let mut t = limb.lies(s, rig, 0.0, 0.10, 0.65 * k).max(0.7 * k);
    let came = limb.comes(s, rig, j, 0.25);
    t = t.max(came - 0.6);
    let neck = q.home();
    // ---- the leads, by feel: the nape first; then under the jaw, and from then on she has hardly any voice
    for i in 0..2 {
        let Some(b) = q.end[i] else { continue };
        for _ in 0..if i == 0 { d.weighted(&[1.0, 0.8, 0.4]) } else { d.below(2) } {
            // (hair, or a pipe that is only a pipe)
            let e = s.go(b, Dof::X, t, 0.10, d.range(-0.006, 0.006), Ease::Out);
            s.go(b, Dof::X, e, 0.14, 0.0, Ease::Soft);
            s.go(q.seat, Dof::RX, t, 0.16, -d.range(1.0, 2.6), Ease::Soft);
            s.go(q.seat, Dof::RX, t + 0.18, 0.3, 0.0, Ease::Soft);
            s.sound(t + 0.05, "arm.mill.head.leaf", Spot::On(b, Vec3::ZERO), 0.2, d.range(0.8, 1.2));
            t += d.range(0.28, 0.48) * k;
        }
        let deep = if i == 0 { nape(&m) } else { 0.0 };
        limb.helps(s, rig, j, i, t, 0.6 * k);
        s.go(b, Dof::RZ, t, 0.24 * k, -90.0, Ease::Notch(2));
        s.sound(t + 0.05, "arm.mill.head.draw", Spot::On(b, Vec3::ZERO), 0.45, [0.85, 1.1][i]);
        t += 0.27 * k;
        q.end(s, i, t, 0.20 * k, [0.0, 0.0, deep + 0.075], 0.0, Ease::Out);
        s.go(q.seat, Dof::Z, t, 0.12, 0.010, Ease::Out);
        s.go(q.seat, Dof::Z, t + 0.14, 0.3, 0.0, Ease::Soft);
        s.cue(t + 0.05, What::Hurt([0.06, 0.04][i]));
        s.fx(t + 0.10, 0.55, Fx::Oil, Spot::On(b, Vec3::new(0.0, 0.0, -0.03)), [0.0, -1.0, 0.0], 0.30);
        s.sound(t + 0.30, "arm.mill.head.drip", Spot::On(b, Vec3::ZERO), 0.25, d.range(0.9, 1.2));
        if on {
            // the lids sink by a third
            for e in 0..2 { s.lid(who, e, t, 0.02, Some(1.0 - 0.18 * i as f32)); s.lid(who, e, t + 0.05, 0.5, Some([0.70, 0.55][i])); }
        }
        // it is let go of, and falls; it goes on dripping
        let h = HANGS.0[i];
        q.end(s, i, t + 0.24 * k, 0.42, h, HANGS.1, Ease::Drop);
        q.end(s, i, t + 0.24 * k + 0.42, 0.18, [h[0] + 0.02, h[1] + 0.035, h[2] + 0.02], HANGS.1 - 20.0, Ease::Out);
        q.end(s, i, t + 0.24 * k + 0.60, 0.40, h, HANGS.1, Ease::Soft);
        s.fx(t + 0.75 * k, 3.4, Fx::Oil, Spot::On(b, Vec3::new(0.0, 0.0, -0.03)), [0.0, -1.0, 0.0], 0.10);
        t += d.range(0.50, 0.68) * k;
    }
    // ---- whatever else is fastened to her
    t = limb.undoes(s, rig, j, t);
    // ---- the plug turns back and sinks: for a moment there is nothing behind the eyes, and then what she has of her own
    s.go(q.plug, Dof::RY, t, 0.18, -90.0, Ease::Snap);
    s.sound(t + 0.15, "arm.mill.head.plug", neck, 0.45, 0.8);
    t += 0.22;
    q.plug(s, t, 0.32 * k, -0.070, Ease::Oil);
    q.beads(s, t + 0.05, 0.10, 3);
    if on {
        s.power(who, t, 0.0, Some(1.0));
        s.power(who, t + 0.02, 0.10, Some(0.25));
        s.power(who, t + 0.30 * k, 0.25, Some(0.8));
        for e in 0..2 { s.lid(who, e, t, 0.12, Some(0.15)); s.lid(who, e, t + 0.36 * k, 0.25, Some(0.75)); }
    }
    t += 0.55 * k;
    // ---- the fingers; one may stick, and is bent up by hand
    let mut order = [0usize, 1, 2];
    d.shuffle(&mut order);
    let sticks = if d.chance(0.3) { order[d.below(3)] } else { 9 };
    let fingers = |s: &mut Score, d: &mut Dice, mut t: f32| {
        for f in order {
            if f == sticks {
                let w = d.range(0.5, 1.1);
                q.finger(s, f, t, w, [hold[f][0] + 9.0, hold[f][1] + 2.0], Ease::Notch(3));
                s.sound(t + w * 0.4, "arm.mill.groan", Spot::On(q.f[f], Vec3::ZERO), 0.4, 1.4);
                s.go(q.seat, Dof::RZ, t, w, 2.5 * ROUND[f].signum(), Ease::Notch(3));
                s.go(q.seat, Dof::RZ, t + w, 0.25, 0.0, Ease::Snap);
                t += w;
            }
            q.finger(s, f, t, 0.21, WIDE, Ease::Out);
            s.sound(t, "arm.mill.head.finger", Spot::On(q.f[f], Vec3::new(0.0, 0.15, 0.10)), 0.4, d.range(1.0, 1.25));
            t += d.range(0.17, 0.27) * k;
        }
        t
    };
    t = fingers(s, &mut d, t);
    // ---- it lifts her towards the hands, and the neck is free
    s.go(q.seat, Dof::Y, t, 0.40 * k, 0.080, Ease::Oil);
    s.go(q.seat, Dof::RX, t, 0.40 * k, -8.0, Ease::Oil);
    t += 0.36 * k;
    s.sound(t, "arm.mill.head.ring", neck, 0.45, 0.85);
    s.fx(t, 0.4, Fx::Oil, Spot::On(q.plug, Vec3::Y * 0.12), [0.0, -0.6, -0.3], 0.35);
    if on { s.say(t + 0.15, Voice::Head, "out"); s.sees(who, t, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    let (hands, turn) = in_hands(rig);
    let gone = match limb.gives(s, rig, j, t) {
        Some(e) => e,
        // (up out of it first, and then to them)
        None => {
            s.perch(who, t, 0.20 * k, Spot::On(q.seat, Vec3::new(0.0, 0.16, -0.10)), Quat::IDENTITY, Ease::Soft);
            s.perch(who, t + 0.20 * k, 0.40 * k, hands, turn, Ease::Out);
            t + 0.60 * k
        }
    };
    // (she is out when she is in their hands)
    s.deed(gone - 0.04, Deed::Serve(0));
    if on {
        s.power(who, t + 0.6, 0.4, Some(1.0));
        s.power(who, t + 1.05, 0.02, None);
        for e in 0..2 { s.lid(who, e, t + 0.2, 0.4, Some(1.0)); s.lid(who, e, t + 0.65, 0.02, None); }
    }
    // ---- it goes after the neck for a hand's breadth, and feels about
    q.plug(s, t + 0.05, 0.40, 0.075, Ease::Stalk);
    if let Some(b) = q.nib { s.go(b, Dof::RX, t + 0.35, 0.3, -30.0, Ease::Stalk); s.go(b, Dof::RZ, t + 0.65, 0.35, d.range(-34.0, 34.0), Ease::Soft); }
    s.go(q.seat, Dof::RX, t + 0.6, 0.8, 0.0, Ease::Soft);
    s.go(q.seat, Dof::Y, t + 0.6, 0.8, 0.0, Ease::Soft);
    let back = limb.goes(s, rig, j, gone);
    s.end(back.max(gone).max(t + 1.3));
}

/// Whoever takes her pulls, or it was a blow: all at once, .8 s. Two fingers stay bent out.
fn is_torn(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("torn");
    let on = awake(j);
    q.mine(s);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    q.end(s, 0, 0.0, 0.0, [0.0, 0.0, nape(&m)], 0.0, Ease::Line);
    q.beads(s, 0.0, 0.0, if !on { 2 } else { 0 });
    limb.lies(s, rig, 1.0, 0.0, 0.0);
    s.fight(who, 0.0, 0.05, 0.8);
    // where to: towards whoever has hold of her
    let way = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    let t = 0.10;
    s.go(q.seat, Dof::RX, 0.0, t, -12.0 * -way.z.signum(), Ease::In);
    s.go(q.seat, Dof::Z, 0.0, t, way.z * 0.05, Ease::In);
    s.go(q.seat, Dof::X, 0.0, t, way.x * 0.05, Ease::In);
    s.cue(t, What::Hurt(0.4));
    s.cue(t, What::Jolt(0.10));
    s.deed(t, Deed::Serve(0));
    s.sound(t, "arm.mill.tear", q.home(), 0.8, 1.25);
    s.fx(t, 0.26, Fx::Crackle, Spot::On(q.seat, Vec3::Y * 0.05), [0.0, 1.0, 0.0], 1.2);
    s.fx(t, 0.30, Fx::Gush, Spot::On(q.seat, Vec3::Y * 0.03), (way * 0.7 + Vec3::Y * 0.5).into(), 0.5);
    if on { s.power(who, t, 0.0, Some(2.0)); s.power(who, t + 0.10, 0.2, Some(0.5)); s.say(t + 0.15, Voice::Head, "torn"); }
    // (from there on she has nothing to do with it any more, wherever it goes)
    let was: Vec3 = rig.solve(&rig.still(), &[]).bones[q.seat as usize].translation.into();
    s.perch(who, t, 0.42, Spot::At(was + way * 0.75 + Vec3::Y * 0.12), Quat::from_axis_angle(way.cross(Vec3::Y).normalize_or(Vec3::X), -0.5), Ease::Out);
    q.beads(s, t, 0.05, 3);
    // two of them stay bent out; the third only stands open
    let whole = d.below(3);
    for i in 0..3 {
        q.finger(s, i, t, 0.09, if i == whole { WIDE } else { [WIDE[0] + d.range(16.0, 30.0), WIDE[1] + d.range(12.0, 30.0)] }, Ease::Hit);
        if i != whole { s.sound(t + 0.05, "arm.mill.head.finger", Spot::On(q.f[i], Vec3::ZERO), 0.8, 0.7); }
    }
    q.plug(s, t, 0.10, 0.09, Ease::Out);
    if let Some(b) = q.nib { s.go(b, Dof::RX, t, 0.12, way.z * 50.0, Ease::Out); s.go(b, Dof::RZ, t, 0.12, -way.x * 50.0, Ease::Out); s.go(b, Dof::RX, t + 0.3, 0.7, 8.0, Ease::Soft); }
    q.plug(s, t + 0.5, 0.9, 0.02, Ease::Soft);
    // the leads whip; one of them goes along for as far as it is long
    let along = d.below(2);
    for i in 0..2 {
        let Some(b) = q.end[i] else { continue };
        if i == along { q.end(s, i, t, 0.14, (way * 0.36 + Vec3::Y * 0.05).into(), 30.0, Ease::Out); }
        let from = t + if i == along { 0.16 } else { 0.02 };
        let h = HANGS.0[i];
        let mut u = from;
        for w in 0..3 {
            let v = 1.0 - w as f32 * 0.3;
            let long = d.range(0.13, 0.20);
            q.end(s, i, u, long, [h[0] + d.sign() * 0.16 * v, h[1] + d.range(0.04, 0.24) * v, h[2] + d.range(-0.02, 0.12) * v], HANGS.1 - 90.0 * v * d.f(), Ease::Out);
            u += long;
        }
        q.end(s, i, u, 0.35, h, HANGS.1, Ease::Soft);
        s.fx(t, 1.6, Fx::Oil, Spot::On(b, Vec3::ZERO), [0.0, -0.2, 0.0], 1.0);
        s.fx(t + 0.1, 0.18, Fx::Crackle, Spot::On(b, Vec3::ZERO), [0.0, 1.0, 0.0], 0.6);
    }
    s.go(q.seat, Dof::RX, t, 0.5, 0.0, Ease::Snap);
    s.go(q.seat, Dof::Z, t, 0.4, 0.0, Ease::Snap);
    s.go(q.seat, Dof::X, t, 0.4, 0.0, Ease::Snap);
    // what the limb was doing is cut off where it was
    let e = limb.bereft(s, rig, j, t + d.range(0.0, 0.15));
    s.end(e.max(t + d.range(1.3, 1.7)));
}

/// A rod beside the nape is pressed by three millimetres. The limb runs down first and stays where it is; then it sinks. The face goes out, one eye last.
fn goes_dark(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("dark");
    q.mine(s);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    q.end(s, 0, 0.0, 0.0, [0.0, 0.0, nape(&m)], 0.0, Ease::Line);
    q.beads(s, 0.0, 0.0, if m.mute > 0.7 { 1 } else { 0 });
    s.fight(who, 0.0, 0.1, 0.35);
    limb.lies(s, rig, 1.0, 0.0, 0.0);
    let t = d.range(0.22, 0.40);
    if let Some(b) = q.rod { s.go(b, Dof::Y, t - 0.14, 0.14, -0.003, Ease::Hit); s.go(b, Dof::Z, t - 0.14, 0.14, -0.001, Ease::Hit); s.go(b, Dof::Y, t + 0.7, 0.2, 0.0, Ease::Soft); s.go(b, Dof::Z, t + 0.7, 0.2, 0.0, Ease::Soft); }
    s.sound(t, "arm.mill.head.tick", q.nape(), 0.5, 0.8);
    // she knows what it is
    s.sees(who, 0.02, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
    for e in 0..2 { s.lid(who, e, t - 0.12, 0.08, Some(1.15)); }
    s.sees(who, t, None);
    // ---- the limb first: it was in the middle of something, stays there for a moment, and sinks
    limb.tries(s, rig, 0.02, d.below(3));
    let stops = t + d.range(0.05, 0.25);
    let sink = d.range(2.6, 4.2);
    let end = limb.lies(s, rig, 0.0, stops + d.range(0.35, 0.9), sink);
    // ---- the word it was in the middle of is cut there; the light goes from the rim inwards, one eye last
    s.lips(who, t - 0.2, 0.0, Some(0.4));
    s.lips(who, t + 0.02, 0.0, Some(0.35));
    s.power(who, t, 0.0, Some(1.0));
    s.power(who, t + 0.05, 0.75, Some(0.30));
    let last = d.below(2);
    let late = d.range(0.2, 1.1);
    s.lid(who, 1 - last, t + 0.10, 0.55, Some(0.10));
    s.lid(who, last, t + 0.20, 0.5 + late * 0.6, Some(0.55));
    s.lid(who, last, t + 0.45 + late, 0.30, Some(0.10));
    s.power(who, t + 0.45 + late, 0.32, Some(0.0));
    s.fight(who, t, 0.8, 0.0);
    s.deed(t + 0.45 + late + 0.30, Deed::Quiet);
    // the oil has one more beat in it
    q.runs(s, t + 0.2, 0.9, 0.5, true);
    q.beads(s, t + 0.35, 0.25, 2);
    s.hum_to(t, 1.4, "arm.on.mill.head.gut", q.nape(), [0.15, 0.0], [1.0, 0.5]);
    s.go(q.seat, Dof::RX, t + 0.35, 1.3, SUNK, Ease::Soft);
    s.go(q.seat, Dof::Y, t + 0.35, 1.3, -0.016, Ease::Soft);
    s.go(q.seat, Dof::RZ, t + 0.5, 1.1, d.sign() * d.range(1.0, 4.0), Ease::Soft);
    s.end(end.max(t + 1.9));
}

/// And on again: the limb twitches before there is anybody; the lids flutter; the eyes come on, not together, and look for whoever they saw last. `much` is how long it was dark, 0 .. 1.
fn wakes(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("wake");
    let k = d.range(0.85, 1.2) * (1.0 + 0.9 * j.much.clamp(0.0, 1.0));
    q.mine(s);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    q.end(s, 0, 0.0, 0.0, [0.0, 0.0, nape(&m)], 0.0, Ease::Line);
    s.set(q.seat, Dof::RX, SUNK);
    s.set(q.seat, Dof::Y, -0.016);
    q.beads(s, 0.0, 0.0, 2);
    limb.lies(s, rig, 0.0, 0.0, 0.0);
    s.fight(who, 0.0, 0.0, 0.0);
    s.power(who, 0.0, 0.0, Some(0.0));
    for e in 0..2 { s.lid(who, e, 0.0, 0.0, Some(0.10)); }
    // ---- the rod lets go; the oil starts
    if let Some(b) = q.rod { s.go(b, Dof::Y, 0.05, 0.10, -0.003, Ease::Hit); s.go(b, Dof::Y, 0.25, 0.12, 0.0, Ease::Snap); }
    s.sound(0.14, "arm.mill.head.tick", q.nape(), 0.5, 1.0);
    let mut t = q.runs(s, 0.25, 0.55 * k, 0.6, false) - 0.1;
    s.hum_to(0.25, 1.6 * k, "arm.on.mill.head.gut", q.nape(), [0.0, 0.18], [0.6, 1.0]);
    // ---- twitches: the limb is there, and nobody else
    for i in 0..d.int(1, 3) {
        let e = limb.tries(s, rig, t, i as usize);
        q.runs(s, t - 0.1, 0.35, 0.4, false);
        s.go(q.seat, Dof::RX, t, 0.10, SUNK * d.range(0.4, 0.8), Ease::Out);
        s.go(q.seat, Dof::RX, t + 0.14, 0.35, SUNK, Ease::Soft);
        t = e.max(t + 0.3) + d.range(0.05, 0.35) * k;
    }
    // ---- the eyes: not together
    let first = d.below(2);
    let late = d.range(0.1, 0.7) * k;
    s.power(who, t, 0.20, Some(0.5));
    for (e, mut u) in [(first, t), (1 - first, t + late)] {
        for _ in 0..d.int(2, 5) { s.lid(who, e, u, 0.05, Some(d.range(0.3, 0.8))); u += d.range(0.07, 0.13); s.lid(who, e, u, 0.05, Some(d.range(0.05, 0.25))); u += d.range(0.06, 0.16); }
        s.lid(who, e, u, 0.22, Some(1.0));
        s.lid(who, e, t + late + 1.6, 0.02, None);
    }
    let t = t + late + 0.55 * k;
    s.power(who, t, 0.18, Some(1.25));
    s.power(who, t + 0.2, 0.3, Some(1.0));
    s.power(who, t + 0.6, 0.02, None);
    s.deed(t, Deed::Wake);
    q.beads(s, t, 0.12, if m.mute > 0.7 { 1 } else { 0 });
    s.go(q.seat, Dof::RX, t - 0.1, 0.7 * k, 0.0, Ease::Snap);
    s.go(q.seat, Dof::Y, t - 0.1, 0.7 * k, 0.0, Ease::Soft);
    s.fight(who, t, 0.3, 0.4);
    // whoever it saw last; then what it has for a limb
    s.sees(who, t + 0.05, Some(Spot::On(q.seat, Vec3::new(d.range(-1.6, 1.6), 0.25, -1.6))));
    s.sees(who, t + 0.55, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
    s.sees(who, t + 1.3, Some(limb.at(rig)));
    let up = limb.lies(s, rig, 1.0, t + 0.35, 1.0 * k);
    s.say(t + 0.5, Voice::Head, "wake");
    s.end(up.max(t + 1.7));
}

/// Seen to where it stands: 9 s. She is tipped forward, so that she looks at the floor and one has her nape before one; a needle tries the four contacts, and at each the limb does
/// something by itself.
fn is_mended(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("mend");
    let k = d.range(0.80, 1.25);
    let on = awake(j);
    q.mine(s);
    let hold = grip(&m);
    for i in 0..3 { q.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    q.end(s, 0, 0.0, 0.0, [0.0, 0.0, nape(&m)], 0.0, Ease::Line);
    q.beads(s, 0.0, 0.0, if !on { 2 } else if m.mute > 0.7 { 1 } else { 0 });
    limb.lies(s, rig, 1.0, 0.0, 0.0);
    s.fight(who, 0.0, 0.1, if on { 0.3 } else { 0.0 });
    // ---- it comes to whoever is to do it; and she is tipped, in two goes
    limb.lies(s, rig, 0.0, 0.1, 0.9 * k);
    let t = limb.comes(s, rig, j, 0.12) - 0.12;
    s.go(q.seat, Dof::RX, t + 0.15, 0.6 * k, -14.0, Ease::Oil);
    s.go(q.seat, Dof::RX, t + 0.15 + 0.75 * k, 0.45 * k, -25.0, Ease::Notch(2));
    s.sound(t + 0.3, "arm.mill.head.ring", q.home(), 0.3, 0.8);
    if on { s.sees(who, t + 0.3, Some(Spot::On(q.seat, Vec3::new(0.0, -1.2, -0.9)))); }
    let mut t = t + 1.5 * k;
    // ---- one contact after another, in whatever order
    let mut order = [0usize, 1, 2, 3];
    d.shuffle(&mut order);
    let wrong = if d.chance(0.4) { d.below(4) } else { 9 };
    let talks = d.chance(0.55);
    let port = |i: usize| Spot::On(q.seat, Vec3::from([[0.045, 0.05, 0.13], [-0.045, 0.05, 0.13], [0.03, 0.13, 0.17], [-0.03, 0.13, 0.17]][i]));
    for i in order {
        let at = port(i);
        for _ in 0..d.int(1, 2) {
            s.fx(t, 0.10, Fx::Crackle, at, [0.0, 0.3, 1.0], 0.5);
            s.sound(t, "arm.mill.head.arc", at, 0.25, d.range(0.9, 1.3));
            t += d.range(0.10, 0.22) * k;
        }
        s.cue(t, What::Hurt(0.05));
        if on { s.power(who, t, 0.0, Some(1.5)); s.power(who, t + 0.12, 0.15, Some(1.0)); }
        if i == wrong {
            // an eye shuts, and it ought to have been the limb. It is changed over
            let e = d.below(2);
            s.lid(who, e, t, 0.05, Some(0.0));
            s.lid(who, e, t + 0.9 * k, 0.12, Some(1.0));
            s.lid(who, e, t + 1.1 * k, 0.02, None);
            t += 1.0 * k;
            s.sound(t, "arm.mill.head.draw", at, 0.35, 1.1);
            s.sound(t + 0.35 * k, "arm.mill.head.port", at, 0.40, 1.0);
            t += 0.6 * k;
            s.fx(t, 0.12, Fx::Crackle, at, [0.0, 0.3, 1.0], 0.6);
        }
        let e = limb.tries(s, rig, t, i);
        if on && talks { s.say(t + 0.25, Voice::Head, if i == wrong { "mend.cold" } else { "mend.warm" }); }
        t = e.max(t + 0.45) + d.range(0.10, 0.45) * k;
    }
    if on { s.power(who, t, 0.02, None); }
    // ---- the fingers are straightened: each is opened, and let go home
    for f in 0..3 {
        q.finger(s, f, t, 0.24, [hold[f][0] + 12.0, hold[f][1] + 14.0], Ease::Notch(2));
        let e = q.finger(s, f, t + 0.30 * k, 0.16, hold[f], Ease::Hit);
        s.sound(e, "arm.mill.head.finger", Spot::On(q.f[f], Vec3::ZERO), 0.4, 1.1);
        t += d.range(0.26, 0.40) * k;
    }
    // ---- and she is set up again
    t += 0.2;
    s.go(q.seat, Dof::RX, t, 0.7 * k, 0.0, Ease::Oil);
    s.deed(t + 0.4, Deed::Serve(0));
    if on { s.sees(who, t + 0.5 * k, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); s.say(t + 0.9 * k, Voice::Head, "mend"); }
    let t = limb.goes(s, rig, j, t + 0.7 * k);
    let e = limb.lies(s, rig, if on { 1.0 } else { 0.0 }, t - 0.4, 0.9 * k);
    s.end(e.max(t + 0.6));
}

/// Somebody goes over her face with a cloth, for as long as they like (`much` seconds; six if nothing is said). The limb holds itself out of the way.
fn is_wiped(s: &mut Score, rig: &Rig, j: &Job, limb: &dyn Limb) {
    let q = Throat::of(rig, j.place as usize);
    let (who, m) = (q.n as u8, mind(j));
    let mut d = s.dice.fork("wiped");
    let long = if j.much > 1.0 { j.much.min(30.0) } else { d.range(5.0, 7.0) };
    let on = awake(j);
    s.mine(q.seat);
    limb.lies(s, rig, if on { 1.0 } else { 0.0 }, 0.0, 0.0);
    let t0 = limb.comes(s, rig, j, 0.05) - 0.05;
    let long = long + t0;
    limb.aside(s, rig, j, t0, long);
    s.fight(who, 0.0, 0.1, if on { 0.2 } else { 0.0 });
    let glad = m.glad > 0.3 && on;
    if on {
        s.sees(who, 0.0, Some(Spot::Of(user(rig), J::HandR, Vec3::ZERO)));
        for e in 0..2 { s.lid(who, e, t0 + 0.5, 0.02, Some(1.0)); s.lid(who, e, t0 + 0.55 + 0.05 * e as f32, 0.25, Some(0.0)); }
    } else {
        s.set(q.seat, Dof::RX, SUNK);
        s.set(q.seat, Dof::Y, -0.016);
    }
    // the cloth pushes: to and fro, and round; whoever likes it leans into it
    let mut t = t0 + 0.7;
    let mut side = d.sign();
    while t < long - 0.8 {
        let one = d.range(0.35, 0.75);
        let v = if glad { side * 3.0 } else { -side * 1.3 };
        s.go(q.seat, Dof::RZ, t, one, v * d.range(0.6, 1.2), Ease::Soft);
        s.go(q.seat, Dof::RY, t, one, -side * d.range(1.0, 4.0), Ease::Soft);
        s.sound(t + 0.1, "arm.mill.head.leaf", q.face(), 0.12, d.range(0.7, 1.0));
        side = -side;
        t += one * d.range(0.85, 1.1);
        // (it stops, looks, and does that corner again)
        if d.chance(0.25) { t += d.range(0.3, 0.7); }
    }
    s.go(q.seat, Dof::RZ, t, 0.4, 0.0, Ease::Soft);
    s.go(q.seat, Dof::RY, t, 0.4, 0.0, Ease::Soft);
    if on {
        // one eye looks whether it is over
        let e = d.below(2);
        s.lid(who, e, t, 0.15, Some(0.45));
        s.lid(who, e, t + 0.5, 0.15, Some(1.0));
        s.lid(who, 1 - e, t + 0.55, 0.15, Some(1.0));
        for e in 0..2 { s.lid(who, e, t + 0.8, 0.02, None); }
        s.sees(who, t + 0.3, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
        s.say(t + 0.7, Voice::Head, "wiped");
    }
    s.deed(t + 0.5, Deed::Serve(0));
    let t = limb.goes(s, rig, j, t + 0.6);
    s.end(long.max(t + 0.45));
}

/// Something to point at: for whoever wants an arm to look where somebody looks.
pub fn towards(at: Spot) -> Way {
    Way::To(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Figure};
    use crate::check;

    /// A machine at a moment: by itself, or with what is written over it; the ends of all its parts and how its lamps burn.
    fn stands(m: &Make, rig: &Rig, s: &Score, j: &Job, now: Now, t: f32, written: bool) -> (Vec<Vec3>, Vec<f32>) {
        stands_after(m, rig, s, j, now, t, written, &mut crate::rig::Frame::default())
    }
    /// The same after whatever stood there a moment ago (`f`): a hose lies as it lay, and not as it might.
    #[allow(clippy::too_many_arguments)]
    fn stands_after(m: &Make, rig: &Rig, s: &Score, j: &Job, now: Now, t: f32, written: bool, f: &mut crate::rig::Frame) -> (Vec<Vec3>, Vec<f32>) {
        let mut now = Now { t: Some(t), clock: 50.0 + t, run: 50.0 + t, rate: 1.0, seed: 3, ..now };
        meanwhile(&mut now, m, s, j);
        let mut p = rig.still();
        (m.habit)(rig, &Spec::default(), &mut p, &now);
        if written { by_degrees(&mut p, rig, &Spec::default(), m, &now, s, j); s.pose(&mut p, t); }
        let fig = Figure::new(1.7);
        let mut who: Vec<Body> = vec![];
        rig.solve_into(&p, &who, f);
        for _ in 0..3 {
            let held = s.held(rig, &p, f, &who, t);
            who = check::company(rig, f, &held, &|_| fig.clone(), (&fig, Some(check::before(m))), t);
            rig.solve_into(&p, &who, f);
        }
        (f.bones.iter().zip(&rig.bones).filter(|b| b.1.name != "aim").flat_map(|(b, _)| [b.translation.into(), b.transform_point3(Vec3::Y * 0.2)]).collect(), p.lamp)
    }
    fn somebody() -> Mind {
        Mind { there: true, on: true, size: Vec3::new(0.42, 0.44, 0.44), class: 1, fear: 0.1, ..Default::default() }
    }

    /// Whoever asks for one of the seven by its number gets that one, wherever it is.
    #[test]
    fn the_first_seven_are_the_same_everywhere() {
        for m in ALL.iter().filter(|m| m.sort == Sort::Head && m.options.first().is_some_and(|o| o.id == "in")) {
            assert!(m.options.iter().zip(&SHARED).all(|(a, b)| a.id == b.id) && m.options.len() >= SHARED.len(), "{}", m.id);
        }
    }
    /// Large or small, a finger lies against the cheek of whoever it holds; and round somebody who is all neck it goes round the neck.
    #[test]
    fn three_fingers_find_every_head() {
        for (class, w, d) in [(0u8, 0.36, 0.41), (1, 0.43, 0.41), (2, 0.60, 0.54), (2, 0.62, 0.60), (3, 0.44, 0.53)] {
            let g = grip(&Mind { class, size: Vec3::new(w, 0.4, d), ..Default::default() });
            for (i, a) in g.iter().enumerate() {
                let r = pad(a[0], a[1])[0];
                assert!((0.14..0.28).contains(&r) && a[0] > -30.0 && a[0] < 25.0, "finger {i} of class {class}: {a:?}, {r:.3} from the middle");
            }
        }
        let thin = grip(&Mind { class: 4, size: Vec3::new(0.38, 0.3, 0.28), ..Default::default() });
        assert!(thin.iter().all(|a| pad(a[0], a[1])[0] < 0.12), "{thin:?}");
    }
    /// Whoever is afraid is quicker than anybody and does not wait; whoever has gone quiet does not go all the way; and whoever has given up stops in the middle of it, and then it is done
    /// with them, to the end.
    #[test]
    fn mood_is_a_way_of_moving() {
        let rig = by_id("signal").or(by_id("lamp")).expect("one of them").rig(&Spec::default());
        let mut s = Score::new(&rig, 4);
        let how = |s: &mut Score, m: Mind| Manner::of(&m).act(s, 1.0, 1.0);
        let even = how(&mut s, somebody());
        let afraid = how(&mut s, Mind { fear: 0.9, ..somebody() });
        let quiet = how(&mut s, Mind { mute: 0.8, ..somebody() });
        let lost = how(&mut s, Mind { mute: 0.96, ..somebody() });
        assert!(afraid.t <= even.t && afraid.long < even.long && afraid.tremor > 0.0);
        assert!(quiet.t > even.t + 0.3 && quiet.far < 0.8 && quiet.halts.is_none());
        let [a, b] = lost.halts.expect("they stop");
        assert!((1.0..=3.05).contains(&(b - a)) && lost.done > b);
        let q = Throat::of(&rig, 0);
        lost.go(&mut s, q.seat, Dof::Y, 0.10);
        let at = |t: f32| s.now(q.seat, Dof::Y, t);
        assert!((at((a + b) * 0.5) - 0.05).abs() < 0.002 && (at(lost.done + 0.01) - 0.10).abs() < 1e-4, "{} {}", at((a + b) * 0.5), at(lost.done + 0.01));
    }
    /// The game knows at once that somebody has been put in, taken out or switched off. The machine learns it when it is done.
    #[test]
    fn nothing_has_happened_before_it_has() {
        for m in ALL.iter().filter(|m| m.sort == Sort::Head && m.option("in") == Some(0)) {
            let rig = m.rig(&Spec::default());
            for (what, was, is) in [("in", (false, false), (true, true)), ("out", (true, true), (false, false)), ("dark", (true, true), (true, false)), ("wake", (true, false), (true, true))] {
                let j = Job { option: m.option(what).expect("all of them have it"), seed: 5, mind: Mind { on: what != "wake", ..somebody() }, awake: true, ..Default::default() };
                let s = (m.score)(&rig, &Spec::default(), &Job { mind: Mind { on: true, ..j.mind }, ..j });
                let see = |t: f32| { let mut n = Now { t: Some(t), ..Default::default() }; n.heads[0] = Mind { on: is.1, ..somebody() }; meanwhile(&mut n, m, &s, &Job { mind: Mind { on: true, ..j.mind }, ..j }); (n.heads[0].there, n.heads[0].awake()) };
                assert_eq!((see(0.0), see(s.long)), (was, is), "{}: {what}", m.id);
            }
        }
    }
    /// Somebody beside it has been taken: for two seconds it does not move at all. And after a while it has lost no time by that.
    #[test]
    fn for_two_seconds_nothing_moves() {
        let at = |clock: f32, lost: f32| super::clock(&Now { clock, clocks: Clocks { lost, ..Default::default() }, ..Default::default() });
        assert_eq!((at(100.0, -1.0), at(101.5, 1.5), at(102.0, 2.0)), (100.0, 100.0, 100.0));
        assert!((at(140.0, 40.0) - 140.0).abs() < 1e-3 && (0..400).all(|i| { let t = i as f32 * 0.1; let d = at(100.0 + t + 0.1, t + 0.1) - at(100.0 + t, t); (-1e-3..0.12).contains(&d) }));
    }
    /// Out of what it does by itself into what is asked of it, and back again: nothing jumps, however it stood and whatever has become of whoever is in it.
    #[test]
    fn nobody_sees_where_a_score_begins_and_ends() {
        for m in ["lamp", "signal"].into_iter().filter_map(by_id) {
            let rig = m.rig(&Spec::default());
            for o in 0..m.options.len() as u8 {
                for seed in 0..3u64 {
                    let id = m.options[o as usize].id;
                    let mut now = Now::default();
                    now.heads[0] = Mind { there: id != "empty", ..somebody() };
                    (now.clocks.near, now.eyes, now.state) = (4.0, Some(Vec3::new(0.0, 1.6, -1.2)), (m.id == "lamp") as u8 as f32);
                    if id == "empty" { now.clocks.empty = 90_000.0; now.clocks.night = 1.0; }
                    let j = Job { option: o, seed, has: 1, tall: 1.7, awake: true, much: 0.9, at: Vec3::new(1.0 - seed as f32, 1.5, -2.2), mind: now.heads[0], ..Default::default() };
                    let s = (m.score)(&rig, &Spec::default(), &j);
                    for t in [0.0, s.long] {
                        let (a, b) = (stands(m, &rig, &s, &j, now, t, false), stands(m, &rig, &s, &j, now, t, true));
                        let (i, far) = a.0.iter().zip(&b.0).map(|(a, b)| a.distance(*b)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).expect("it has parts");
                        assert!(far < 0.03, "{}, {id}, {seed}, at {t:.2} of {:.2}: \"{}\" is {far:.2} m from where it is by itself", m.id, s.long, rig.bones.iter().filter(|b| b.name != "aim").nth(i / 2).map_or("", |b| &b.name));
                    }
                }
            }
        }
    }
    /// Nothing is somewhere else from one picture to the next that hardly moved before and hardly moves after: not at a deed, when it all becomes another thing, and not on the way.
    #[test]
    fn nothing_jumps_from_one_picture_to_the_next() {
        let mut bad: Vec<String> = vec![];
        for m in ["lamp", "signal"].into_iter().filter_map(by_id) {
            let rig = m.rig(&Spec::default());
            for o in 0..m.options.len() as u8 {
                for seed in 0..3u64 {
                    let id = m.options[o as usize].id;
                    let (mut now, night) = (Now::default(), (seed == 1) as u8 as f32);
                    now.heads[0] = Mind { there: id != "empty", fear: [0.0, 0.0, 0.8][seed as usize], ..somebody() };
                    (now.clocks.near, now.clocks.night, now.eyes, now.state) = (4.0, night, Some(Vec3::new(0.3, 1.6, -1.8)), night);
                    if id == "empty" { now.clocks.empty = 90_000.0; }
                    let j = Job { option: o, seed, has: 1, tall: 1.7, awake: true, much: 0.9, at: Vec3::new(1.0 - seed as f32, 1.2, -2.0), mind: now.heads[0], ..Default::default() };
                    let s = (m.score)(&rig, &Spec::default(), &j);
                    let (mut v, mut f) = (std::collections::VecDeque::new(), crate::rig::Frame::default());
                    for i in 0..(s.long * 60.0) as usize {
                        v.push_back(stands_after(m, &rig, &s, &j, now, i as f32 / 60.0, true, &mut f).0);
                        if v.len() < 4 { continue; }
                        for b in 0..v[0].len() {
                            let went = |k: usize| v[k][b].distance(v[k + 1][b]);
                            let name = rig.bones.iter().filter(|b| b.name != "aim").nth(b / 2).map_or("", |b| &b.name);
                            // (a mark that nobody sees may be anywhere; an arc is not there until it catches; and which way a knuckle looks, that is as long as a finger is thick, is
                            // neither here nor there. A hose whips when what had hold of it lets go, or when somebody has run into it)
                            let hose = name.starts_with("gut") || name.starts_with("sinew");
                            // (and the end of a loose wire flies wherever it likes)
                            if !(name.starts_with("rest") || name == "arc" || name.contains(".lead") || name.ends_with(".wrist") && b % 2 == 1 || went(1) < if hose { 0.30 } else { 0.10 } || went(1) < 3.0 * went(0).max(went(2)) + 0.02) && bad.iter().filter(|b| b.contains(&format!("\"{name}\""))).count() < 2 { bad.push(format!("{}, {id}, {seed}: \"{name}\" jumps by {:.2} m at {:.2} s", m.id, went(1), (i - 1) as f32 / 60.0)); }
                        }
                        v.pop_front();
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} jumps:\n{}", bad.len(), bad.join("\n"));
    }
    /// Four times the same thing is never the same; and once more out of the same dice it is what it was.
    #[test]
    fn no_two_times_are_alike() {
        for m in ["lamp", "signal"].into_iter().filter_map(by_id) {
            let rig = m.rig(&Spec::default());
            for o in 0..m.options.len() as u8 {
                let write = |seed: u64| format!("{:?}", (m.score)(&rig, &Spec::default(), &Job { option: o, seed, awake: true, mind: somebody(), at: Vec3::new(1.0, 1.4, -2.0), ..Default::default() }));
                let v: Vec<String> = (0..4).map(write).collect();
                for a in 0..4 { for b in 0..a { assert!(v[a] != v[b], "{}, {}: {a} and {b}", m.id, m.options[o as usize].id); } }
                assert!(write(2) == v[2], "{}, {}", m.id, m.options[o as usize].id);
            }
        }
    }
    /// Whatever is said there is said by somebody, and not about what they are.
    #[test]
    fn what_is_said_there() {
        for l in head_lamp::LINES.iter().chain(head_signal::LINES) {
            assert!(l.text.len() < 120 && l.text.ends_with(['.', '!', '?']) && !l.text.contains("machine") && !l.text.contains("robot"), "{}", l.text);
        }
    }
}
