//! What the copyist does (`copyist.rs`): the longest score there is. A head sits in the cradle, wide awake, and the whole station makes another one before its eyes.
//!
//! It goes in beats, each a function that is told when it begins and says when it is over: seated, traced, lit through, drawn out of the pot, eyes, shell, the word, hair, paint, the thread, the
//! moment, and after it. Every one throws dice of its own (`Dice::fork`), so that a throw more in one does not change the next.
//!
//! Bodies: 0 whoever is copied, 1 the copy, 2 whoever stands at the desk. The copy is held where its head will be from the first moment on ([`Work::nobody`]): the hands
//! have to know where it is before it is there. Its pieces are the first things (`copyist::PIECES`), and five more say how much of the paint is on (`copyist::COATS`).
//!
//! Deeds: `Begin` from here on there is somebody in it; `Bead(k)` one memory more (`Cut(k)`: that one it does not get); `Fit(i)` a piece is on (from 23 on: a coat of paint); `Stamp` a 2 in the
//! nape; `Copy` it opens its eyes; `Quiet`, `Pass(1)` the old one is put out and goes down the mouth; `Serve(0)` it is over, and both are there to be taken. `Wrong(n)`: see [`wrong`].

use super::copyist::*;
use super::throat::{self, awake, grip, mind, Limb, Throat, OWN, WIDE};
use super::*;
use crate::body::{Body, Feeling, Figure, J};
use crate::dice::Dice;
use crate::kit::{Id, P3};
use crate::phrases::Hands;
use crate::rig::{Frame, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use glam::Quat;

/// What the numbers of `Deed::Wrong` mean, here.
pub mod wrong {
    /// she started while she was traced, and it has a scar there that she has not got
    pub const SCAR: u8 = 0;
    /// a wire in the wrong place: it shuts an eye when it means to smile
    pub const CONTACT: u8 = 1;
    /// the thread broke, and the memory that was on it is gone in both of them
    pub const LOST: u8 = 2;
    /// two memories came the wrong way round
    pub const ORDER: u8 = 3;
    /// it was awake before it had a face
    pub const SOON: u8 = 4;
    /// there was too much current in her, and it begins with that
    pub const BURNT: u8 = 5;
    /// one eye is of another colour, and nobody has said anything
    pub const EYE: u8 = 6;
    /// half a face slid back into the pot, and was drawn again
    pub const TORN: u8 = 7;
}

/// What stands on the form besides the option: how far it is to go (1 what is inside, 2 the shell, 3 hair, 4 all of it), whether it is to be as she was, without what has happened to her since,
/// and how each of the eleven memories feels (-1 cold, 0, 1 warm). It travels as one number (`Job::much`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub stop: u8,
    pub was: bool,
    pub feels: [i8; 11],
}
impl Order {
    pub fn much(&self) -> f32 {
        let f = self.feels.iter().rev().fold(0u32, |n, f| n * 3 + (f.signum() + 1) as u32);
        (4 + (self.stop.clamp(1, 4) as u32 - 1) + 4 * self.was as u32 + 8 * f) as f32
    }
    /// The same back again. A number under four is nobody's order: then it goes as far as that says, and what there is to remember is thrown.
    pub fn read(much: f32, d: &mut Dice) -> Order {
        if much >= 4.0 {
            let n = much as u32 - 4;
            let mut f = n / 8;
            return Order { stop: (n % 4) as u8 + 1, was: n / 4 % 2 == 1, feels: std::array::from_fn(|_| { let v = (f % 3) as i8 - 1; f /= 3; v }) };
        }
        Order { stop: (1.0 + much.clamp(0.0, 0.999) * 4.0) as u8, was: d.chance(0.5), feels: std::array::from_fn(|i| if i == 10 { -1 } else { *d.pick(&[-1i8, -1, 0, 1, 1]) }) }
    }
}

/// Which card is held up is the game's to know as well: `word.<n>` is said by both.
const WORD: [&str; 7] = ["word.0", "word.1", "word.2", "word.3", "word.4", "word.5", "word.6"];
/// What either says when it has understood: by what make they are.
const WAKES: [&str; 5] = ["wakes.0", "wakes.1", "wakes.2", "wakes.3", "wakes.4"];
/// So far the pads turn them, besides what they are turned already.
const LOOK: f32 = 30.0;

/// A place on a head: from the middle of it, and which way one comes away from there.
#[derive(Clone, Copy, Debug)]
struct Place {
    p: Vec3,
    n: Vec3,
}

struct Work<'a> {
    s: Score,
    rig: &'a Rig,
    j: &'a Job,
    m: Mind,
    o: Order,
    /// everything is stretched by this
    q: f32,
    /// the one that feels, the one that makes; two that sew; and the one that sees to her
    guide: Hand,
    maker: Hand,
    sew: [Hand; 2],
    nurse: Hand,
    throat: [Throat; 2],
    seat: [Id; 2],
    /// how large each head is, and how far the middle of it is above the end of the neck
    big: [Vec3; 2],
    mid: [f32; 2],
    /// how far either seat, and the table, is turned just now, in degrees
    yaw: [f32; 2],
    table: f32,
    drum: f32,
    tool: usize,
    last: Place,
    /// what make the copy is (`Mind::class`)
    kind: u8,
    on: bool,
    hands: Hands,
    /// when the glass was wanted for something else; and when everything stood still
    begun: f32,
    still: f32,
    woke: f32,
    /// at whom the loose eyes on the drum look, and from when on; at nobody: up, as they lie
    glances: Vec<(f32, Option<Vec3>)>,
}

pub fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    if j.option < OWN {
        let mut s = Score::new(rig, j.seed);
        lies_ready(&mut s, rig, j, j.option == 0);
        throat::shared(&mut s, rig, spec, j, &Station { from_afar: true });
        return s.done();
    }
    let mut w = Work::new(rig, spec, j);
    match j.option {
        OTHER => w.other(),
        VOICE => w.voice(),
        TURN => w.round(),
        _ => w.whole(),
    }
    w.tray_looks();
    w.lives();
    w.s.done()
}

// ------------------------------------------------------------------------------------------------ what it has of a limb: the table, that comes and goes

/// The limb that this machine has given to whoever sits in it is a table that turns, and two arms that do the same. (`throat.rs` says what that is for.)
struct Station {
    /// they are brought to the front, on the left, and the table comes to meet them
    from_afar: bool,
}
impl Limb for Station {
    fn lies(&self, s: &mut Score, _: &Rig, _: f32, t: f32, long: f32) -> f32 {
        s.end(t + long);
        t + long
    }
    /// Both arms do the same small thing: the one here, the other over there, before there is anybody in the eyes.
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let up = [[0.0, -0.16, -0.10], [0.0, -0.10, -0.20], [0.10, -0.16, -0.06]][i % 3];
        let mut end = t;
        for (n, q) in [("guide", 1.0f32), ("maker", -1.0)] {
            let mut h = s.hand_at(rig.arm(n), t);
            let a = &rig.arms[h.arm];
            let home = Spot::On(rig.bones[a.foot as usize].on, rig.bones[a.foot as usize].rest.transform_point3(a.home.0));
            s.to(&mut h, home.off([up[0] * q, up[1], up[2]]), 0.55, Ease::Stalk);
            s.wait(&mut h, 0.15);
            s.home(&mut h, 0.6);
            end = h.t;
        }
        s.sound(t + 0.3, "arm.mill.copy.feel", Spot::at(BEAM), 0.3, 1.0);
        end
    }
    fn at(&self, _: &Rig) -> Spot {
        Spot::at([0.0, 2.2, -0.2])
    }
    fn comes(&self, _: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        t
    }
    /// With them in it the table turns, and brings them to where they are to look from.
    fn goes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let table = rig.bone("table");
        let (came, back) = (j.option == 0 || j.option >= OWN, if j.place == 1 { 45.0 } else { READY });
        let _ = back;
        if came && self.from_afar {
            // (it has begun with that while the leads were still looking for their ports)
            let a = (t - 2.3).max(0.0);
            s.hum(a, 2.6, "arm.on.mill.copy.ringgear", Spot::On(table, Vec3::ZERO), 0.5, 1.0);
            let t = s.go(table, Dof::RY, a, 2.6, 0.0, Ease::Oil);
            s.sound(t, "arm.mill.latch", Spot::On(table, Vec3::ZERO), 0.6, 0.8);
            return t + 0.1;
        }
        t
    }
    /// Whoever brings them holds them out where the empty cradle is held out: there they are before anything has begun.
    fn fetches(&self, s: &mut Score, rig: &Rig, j: &Job, _: f32) -> Option<f32> {
        let who = j.place;
        let q = Throat::of(rig, who as usize);
        s.perch(who, 0.0, 0.02, Spot::On(q.seat, Vec3::new(0.0, 0.16, -0.05)), Quat::from_rotation_x(0.10), Ease::Line);
        s.go(q.seat, Dof::Y, 0.10, 0.5, 0.060, Ease::Stalk);
        let t = s.perch(who, 0.25, 0.55, Spot::On(q.seat, Vec3::Y * 0.030), Quat::IDENTITY, Ease::Soft);
        Some(t)
    }
    /// The one that is given back is brought round to the front, on the right.
    fn gives(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> Option<f32> {
        let table = rig.bone("table");
        let was = s.now(table, Dof::RY, t);
        let to = if j.place == 1 { -45.0 } else { 135.0 };
        let long = 1.4 + (to - was).abs() / 60.0;
        s.hum(t, long, "arm.on.mill.copy.ringgear", Spot::On(table, Vec3::ZERO), 0.5, 1.0);
        let t = s.go(table, Dof::RY, t, long, to, Ease::Oil);
        s.sound(t, "arm.mill.latch", Spot::On(table, Vec3::ZERO), 0.6, 0.8);
        let q = Throat::of(rig, j.place as usize);
        s.sound(t + 0.2, "arm.mill.clip", Spot::On(q.seat, Vec3::ZERO), 0.6, 1.0);
        let t = s.perch(j.place, t + 0.1, 0.9, Spot::On(q.seat, Vec3::new(0.0, 0.16, -0.05)), Quat::from_rotation_x(0.12), Ease::Soft);
        s.deed(t + 0.1, Deed::Pass(0));
        Some(t + 0.2)
    }
}
/// How everything stands when one of the seven begins that all machines have. `empty`: nobody is in the cradle yet, and it is held out.
fn lies_ready(s: &mut Score, rig: &Rig, j: &Job, empty: bool) {
    let b = |n: &str| rig.bone(n);
    let second = j.place == 1 || j.many & 2 != 0;
    for n in ["table", "seat1", "pot", "tip.pad.l", "tip.pad.r"] { s.mine(b(n)); }
    s.set(b("table"), Dof::RY, if empty { READY } else { 0.0 });
    s.set(b("seat1"), Dof::Y, if second { 0.0 } else { -DEEP });
    s.set(b("pot"), Dof::Y, if second { -SINKS } else { 0.0 });
    s.set(b("tip.pad.l"), Dof::RY, -40.0);
    s.set(b("tip.pad.r"), Dof::RY, 40.0);
}

impl<'a> Work<'a> {
    fn new(rig: &'a Rig, _spec: &Spec, j: &'a Job) -> Work<'a> {
        let mut s = Score::new(rig, j.seed);
        let m = mind(j);
        let mut d = s.dice.fork("order");
        let o = Order::read(j.much, &mut d);
        let q = d.range(0.76, 0.87) * (0.95 + 0.06 * j.cruel);
        let size = if m.size.x > 0.05 { m.size } else { Vec3::new(0.36, 0.38, 0.37) };
        let kind = if j.option == OTHER { if j.kind == m.class { (m.class + 1) % 3 } else { j.kind } } else { m.class };
        // (another head is of another size; whose, only the game knows. As a rule they are not far apart)
        let other = match (j.option == OTHER, kind) { (false, _) => size, (_, 0) => Vec3::new(0.35, 0.33, 0.40), (_, 1) => Vec3::new(0.32, 0.36, 0.32), (_, 3) => Vec3::new(0.43, 0.45, 0.50), (_, 4) => Vec3::new(0.38, 0.20, 0.27), _ => Vec3::new(0.38, 0.38, 0.39) };
        let mid = |c: u8, v: Vec3| if c == 4 { 0.50 } else { v.y * 0.5 + 0.05 };
        let hand = |n: &str| s.hand(rig.arm(n));
        let (guide, maker, sew, nurse) = (hand("guide"), hand("maker"), [hand("sew0"), hand("sew1")], hand("nurse"));
        let throat = [Throat::of(rig, 0), Throat::of(rig, 1)];
        let seat = [throat[0].seat, throat[1].seat];
        let hands = Hands::new(j.cruel, d.range(0.1, 0.5), 1.0 / q);
        for n in ["table", "seat1", "pot", "oil", "swell", "tip.pad.l", "tip.pad.r", "glare", "drum", "mirror", "pane", "rib.l", "rib.r", "sweep", "pen", "paper", "rod", "rod.arc", "snips", "snip2", "flame", "box", "box.lamp"] { s.mine(rig.bone(n)); }
        for i in 0..6 { s.mine(rig.bone(&format!("skin{i}"))); }
        for i in 0..STROKES { s.mine(rig.bone(&format!("draw{i}"))); }
        for i in 0..TONES { s.mine(rig.bone(&format!("tone{i}"))); }
        for i in 0..4 { s.mine(rig.bone(&format!("slime{i}.0"))); }
        for i in 0..PAIRS { s.mine(rig.bone(&format!("offer{i}"))); s.mine(rig.bone(&format!("eye{}", i * 2))); s.mine(rig.bone(&format!("eye{}", i * 2 + 1))); }
        for i in 0..4 { s.mine(rig.bone(&format!("wet{i}"))); }
        for i in 0..WORDS.len() { s.mine(rig.bone(&format!("card{i}"))); }
        for i in 0..BEADS { s.mine(rig.bone(&format!("memo{i}"))); s.mine(rig.bone(&format!("view{i}"))); }
        for (i, l) in rig.lamps.iter().enumerate() {
            let n = &rig.bones[l.bone as usize].name;
            if ["lamp.her", "lamp.pot", "lamp.too", "glare.lamp", "flame", "rod.arc", "box.lamp", "gate.lamp", "lens"].contains(&n.as_str()) || n.starts_with("warm") || n.starts_with("cold") { s.mine_lamp(i); }
        }
        let on = awake(j);
        let mut w = Work { s, rig, j, m, o, q, guide, maker, sew, nurse, throat, seat, big: [size, other], mid: [mid(m.class, size), mid(kind, other)], yaw: [0.0; 2], table: 0.0, drum: 0.0, tool: BURNER, last: Place { p: Vec3::new(0.0, 0.3, -0.4), n: Vec3::NEG_Z }, kind, on, hands, begun: 0.0, still: 0.0, woke: 0.0, glances: vec![] };
        w.stands();
        w
    }
    /// How everything stands at the first moment.
    fn stands(&mut self) {
        let b = |n: &str| self.rig.bone(n);
        let gone: Vec<Id> = ["swell", "rod.arc", "flame", "box", "box.lamp"].iter().map(|n| b(n)).chain((0..6).map(|i| b(&format!("skin{i}")))).chain((0..WORDS.len()).map(|i| b(&format!("card{i}")))).chain((0..PAIRS).map(|i| b(&format!("offer{i}")))).chain((0..STROKES).map(|i| b(&format!("draw{i}")))).chain((0..TONES).map(|i| b(&format!("tone{i}")))).chain((0..4).map(|i| b(&format!("slime{i}.0")))).chain((1..4).map(|i| b(&format!("wet{i}")))).chain((0..BEADS).flat_map(|i| [b(&format!("memo{i}")), b(&format!("view{i}"))])).collect();
        for g in gone { self.s.set(g, Dof::Size, -1.0); }
        let (s, rig) = (&mut self.s, self.rig);
        for (n, d, v) in [("seat1", Dof::Y, -DEEP), ("tip.pad.l", Dof::RY, -44.0), ("tip.pad.r", Dof::RY, 44.0), ("glare", Dof::RY, 78.0), ("mirror", Dof::RX, -84.0), ("rod", Dof::RX, 158.0), ("snips", Dof::RZ, 152.0), ("snip2", Dof::RZ, -152.0)] { s.set(rig.bone(n), d, v); }
        for (n, v) in [("lamp.pot", 0.85f32), ("lamp.her", 0.9), ("lamp.too", 0.0), ("glare.lamp", 0.0), ("flame", 0.0), ("rod.arc", 0.0), ("box.lamp", 0.0), ("gate.lamp", 0.0), ("lens", 0.05)] { self.lamp(n, 0.0, 0.0, v); }
        for i in 0..BEADS - 1 { self.lamp(&format!("warm{i}"), 0.0, 0.0, 0.0); self.lamp(&format!("cold{i}"), 0.0, 0.0, 0.0); }
        // ---- the pieces lie on the drum, each at its place; what is inside is in the pot; and the hair is not there yet
        let drum = rig.bone("drum");
        let whole = matches!(self.j.option, OTHER | TURN);
        for i in 0..PIECES + 5 {
            let (at, turn) = match i {
                // (a whole one: asleep on the drum, or there already)
                _ if self.j.option == OTHER => { let (p, q) = self.asleep(); (Spot::On(drum, p), q) }
                _ if self.j.option == TURN => (Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY),
                0 => (Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY),
                1 | 2 => { let r = Quat::from_rotation_y((90.0 - eye_deg(PAIRS)).to_radians()) * Quat::from_rotation_x(90f32.to_radians()); (Spot::On(drum, eye_place(PAIRS * 2 + 2 - i) - r * self.eye(i - 1)), r) }
                3..=8 => { let r = Self::lying(i); (Spot::On(drum, on_tray(0, piece_deg(i)) + Vec3::Y * 0.02 - r * self.grip(i)), r) }
                9..=22 => (Spot::On(self.seat[1], self.middle(1) + root(i - 9, self.big[1])), Quat::IDENTITY),
                _ => (Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY),
            };
            let n = self.s.thing(at, turn);
            debug_assert_eq!(n as usize, i);
            if whole || i >= 9 { let v = if whole { 1.0 } else { 0.0 }; self.s.size(n, -0.02, 0.01, v, Ease::Line); }
        }
        self.nobody(0.0);
    }

    /// How a whole head lies on the drum, with its face up, that has not been given to anybody yet.
    fn asleep(&self) -> (Vec3, Quat) {
        let lie = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(82f32.to_radians());
        (Vec3::new(0.0, TRAYS[0] + 0.06 + self.big[1].z * 0.5, -0.36) - lie * self.middle(1), lie)
    }

    // -------------------------------------------------------- small words

    fn secs(&self, v: f32) -> f32 {
        v * self.q
    }
    fn b(&self, n: &str) -> Id {
        self.rig.bone(n)
    }
    fn lamp(&mut self, n: &str, t: f32, long: f32, v: f32) {
        let q = self.rig.bone(n);
        for i in 0..self.rig.lamps.len() { if self.rig.lamps[i].bone == q { self.s.lamp(i, t, long, v); } }
    }
    fn lit(&self, n: &str) -> usize {
        let q = self.rig.bone(n);
        self.rig.lamps.iter().position(|l| l.bone == q).unwrap_or(0)
    }
    /// Nobody begins with anything before then.
    fn not_before(&mut self, t: f32) {
        for h in [&mut self.guide, &mut self.maker, &mut self.nurse] { h.t = h.t.max(t); }
        for h in &mut self.sew { h.t = h.t.max(t); }
    }
    /// The bead on a collar that says how things are: 0 green, 1 amber, 2 red, 3 none. Low, so that the face is seen and not the bead.
    fn bead(&mut self, w: usize, t: f32, long: f32, which: usize) {
        for i in 0..3 { if let Some(l) = self.throat[w].bead[i] { self.s.lamp(l, t, long, if i == which { 0.30 } else { 0.0 }); } }
    }
    /// A step begins (`seated traced lit drawn eyes plates word hair painted thread slack opens after`): whoever looks on may say something about it, and whoever keeps the books knows where one is.
    fn step(&mut self, t: f32, which: &'static str) {
        self.s.cue(t, What::Say(Voice::Watcher, which));
        // (and for a while the loose eyes look at whoever is looking on)
        self.glances.push((t + 0.4, Some(self.you())));
        self.glances.push((t + 4.0, None));
    }
    /// Where whoever stands here has his eyes.
    fn you(&self) -> Vec3 {
        if self.j.at == Vec3::ZERO { Vec3::new(0.0, 1.6, -3.0) } else { self.j.at }
    }
    /// The next beat of the works, or this one.
    fn beat(t: f32) -> f32 {
        (t / BEAT - 0.02).ceil() * BEAT
    }
    /// The middle of a head, from the end of its neck.
    fn middle(&self, w: usize) -> Vec3 {
        Vec3::new(0.0, self.mid[w], 0.0)
    }
    /// An eye of the copy (0 theirs on the left), from the end of its neck.
    fn eye(&self, i: usize) -> Vec3 {
        self.middle(1) + eye_seat(self.kind, self.big[1], if i == 0 { -1.0 } else { 1.0 })
    }
    /// Where a cup takes hold of a piece of the shell, from the end of the neck; and which way that place looks.
    fn grip(&self, piece: usize) -> Vec3 {
        let h = self.big[1] * 0.5;
        self.middle(1) + match piece { 3 => Vec3::new(0.0, 0.0, h.z), 4 => Vec3::new(0.0, h.y, 0.0), 5 => Vec3::new(-h.x, 0.0, 0.0), 6 => Vec3::new(h.x, 0.0, 0.0), 7 => Vec3::new(0.0, -h.y * 0.82, -h.z), _ => Vec3::new(0.0, 0.0, -h.z) }
    }
    fn out_of(piece: usize) -> Vec3 {
        match piece { 3 => Vec3::Z, 4 => Vec3::Y, 5 => Vec3::NEG_X, 6 => Vec3::X, _ => Vec3::NEG_Z }
    }
    /// How a piece lies on the tray: with its outside up.
    fn lying(piece: usize) -> Quat {
        let a = (piece as f32 * 1.7).sin() * 0.3;
        Quat::from_rotation_y((90.0 - piece_deg(piece)).to_radians() + a) * Quat::from_rotation_arc(Self::out_of(piece), Vec3::Y)
    }
    /// Which way a head's own directions lie in the room just now.
    fn turned(&self, w: usize) -> Quat {
        Quat::from_rotation_y((self.table + if w == 0 { TURNED } else { -TURNED } + self.yaw[w]).to_radians())
    }
    fn on(&self, w: usize, p: Vec3) -> Spot {
        Spot::Of(w as u8, J::Head, p)
    }
    fn way(&self, w: usize, v: Vec3) -> Way {
        Way::With(self.seat[w], v)
    }
    fn sound(&mut self, t: f32, n: &'static str, at: Spot, loud: f32, pitch: f32) {
        self.s.sound(t, n, at, loud, pitch);
    }
    /// Whoever is copied looks there from now on.
    fn sees(&mut self, t: f32, at: Spot) {
        if self.on { self.s.sees(0, t, Some(at)); }
    }
    /// Both her lids, or one of them.
    fn lids(&mut self, t: f32, long: f32, v: [Option<f32>; 2]) {
        if !self.on { return; }
        for (i, v) in v.into_iter().enumerate() { if let Some(v) = v { self.s.lid(0, i, t, long, Some(v)); } }
    }
    /// She shuts them for a moment.
    fn blinks(&mut self, t: f32, long: f32) {
        self.lids(t, 0.06, [Some(0.0); 2]);
        self.lids(t + 0.06 + long, 0.10, [Some(1.0); 2]);
    }
    fn hurts(&mut self, t: f32, much: f32) {
        self.s.cue(t, What::Hurt(much));
    }
    fn says(&mut self, t: f32, who: Voice, about: &'static str) {
        if !self.on && who == Voice::Victim { return; }
        self.s.say(t, who, about);
        // (whatever has eyes looks at whoever speaks)
        let from = match who { Voice::Victim => X, Voice::Second => -X, _ => return };
        self.glances.push((t + 0.15, Some(Vec3::new(from, 1.55, Z))));
        self.glances.push((t + 2.2, None));
    }
    /// The copy is held where its head is going to be, whether there is anything there or not.
    fn nobody(&mut self, t: f32) {
        let at = Spot::On(self.b("table"), Vec3::new(-X, Y - FLOOR, 0.0));
        self.s.perch(1, t, 0.01, at, Quat::from_rotation_y((-TURNED + self.yaw[1]).to_radians()), Ease::Line);
    }
    /// And from here on it is where its neck is.
    fn somebody(&mut self, t: f32) {
        self.s.perch(1, t, 0.02, Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    }
    /// How everything is at a moment, as far as it is written.
    fn moment(&self, t: f32) -> (Frame, Vec<Body>) {
        let mut p = self.rig.still();
        self.s.pose(&mut p, t);
        let fig = Figure::new(if self.j.tall > 0.1 { self.j.tall } else { 1.65 });
        let mut who = vec![Body::default(); 2];
        let mut f = self.rig.solve(&p, &who);
        for _ in 0..2 {
            who = self.s.held(self.rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect();
            f = self.rig.solve(&p, &who);
        }
        (f, who)
    }
    fn place(&self, t: f32, at: Spot) -> Vec3 {
        let mut p = self.rig.still();
        self.s.pose(&mut p, t);
        let (f, who) = self.moment(t);
        self.rig.frame(at, &p, &who, &f.bones, 0).translation.into()
    }
    /// A hand has just been told to go somewhere: on the way it turns its tool so that it lies across `x` (a direction in the room) when it gets there.
    fn lies_across(&mut self, h: &Hand, from: f32, long: f32, x: Vec3) {
        let (f, _) = self.moment(h.t);
        let m = f.bones[self.rig.arms[h.arm].tool as usize].matrix3;
        let (tx, d) = (Vec3::from(m.x_axis), -Vec3::from(m.y_axis));
        let x = (x - d * x.dot(d)).normalize_or(tx);
        let deg = d.dot(tx.cross(x)).atan2(tx.dot(x)).to_degrees();
        self.s.roll(&Hand { arm: h.arm, t: from }, deg, long, Ease::Soft);
    }
    fn hum(&mut self, t: f32, long: f32, n: &'static str, at: Spot, loud: f32, pitch: f32) {
        self.s.hum(t, long, n, at, loud, pitch);
    }

    // -------------------------------------------------------- the phrase it is all made of

    /// A place on the front of a face, from -1 to 1 to their right and up.
    fn front(&self, u: f32, v: f32) -> Place {
        let h = self.big[0] * 0.5;
        Place { p: Vec3::new(u * h.x, v * h.y, -h.z), n: Vec3::new(u * 0.45, v * 0.20, -1.0).normalize() }
    }
    /// At its side (-1 theirs on the left), so high and so far back. Hair stands off by some fingers.
    fn side(&self, q: f32, v: f32, w: f32) -> Place {
        let h = self.big[0] * 0.5;
        Place { p: Vec3::new(q * (h.x + self.hair()), v * h.y, w * h.z), n: Vec3::new(q, 0.0, w * 0.35).normalize() }
    }
    fn over(&self, u: f32, w: f32) -> Place {
        let h = self.big[0] * 0.5;
        Place { p: Vec3::new(u * h.x, h.y + self.hair() * 0.6, w * h.z), n: Vec3::new(0.0, 1.0, w * 0.25).normalize() }
    }
    fn behind(&self, u: f32, v: f32) -> Place {
        let h = self.big[0] * 0.5;
        Place { p: Vec3::new(u * h.x, v * h.y, h.z + self.hair() * 0.7), n: Vec3::new(u * 0.3, 0.15, 1.0).normalize() }
    }
    fn hair(&self) -> f32 {
        if matches!(self.m.class, 1 | 2) { 0.052 } else { 0.004 }
    }
    /// The way a tool points that comes to such a place: into it, and a little from above.
    fn into(n: Vec3) -> Vec3 {
        (-n - Vec3::Y * (0.30 * (1.0 - n.y.abs()))).normalize_or(Vec3::NEG_Y)
    }
    /// **Whatever touches the one touches the other**, at the same place, at the same moment. Both hands go to a place on their heads, or `off` it; round the head, if it lies between.
    fn both(&mut self, at: Place, off: f32, long: f32, e: Ease) -> f32 {
        let t0 = self.s.meet(&mut [&mut self.guide, &mut self.maker]);
        let was = self.last;
        let turn = was.n.angle_between(at.n);
        let long = long.max(0.05);
        // (from the front to the nape one does not go through the head)
        let mid = if turn > 1.9 { let n = ((was.n + at.n) * 0.2 + Vec3::Y).normalize(); Some(Place { p: Vec3::new(0.0, self.big[0].y * 0.5 + 0.20, 0.0), n }) } else { None };
        for (w, h) in [(0usize, self.guide), (1, self.maker)] {
            let mut h = h;
            let to = self.on(w, at.p + at.n * (off + 0.006));
            self.s.point(&h, self.way(w, Self::into(at.n)), long * 0.8);
            if let Some(m) = mid { self.s.to(&mut h, self.on(w, m.p), long * 0.5, Ease::Soft); self.s.to(&mut h, to, long * 0.5, e); } else {
                let out = (was.n + at.n).normalize_or(at.n) * (0.025 + 0.12 * (turn / 1.6).powi(2)) + at.n * if off < 0.02 && long > 0.3 { 0.03 } else { 0.0 };
                let arc = self.turned(w) * out;
                self.s.over(&mut h, to, long, e, arc.into());
            }
            if w == 0 { self.guide = h } else { self.maker = h }
        }
        self.last = at;
        let _ = t0;
        self.guide.t
    }
    fn both_wait(&mut self, long: f32) -> f32 {
        self.s.meet(&mut [&mut self.guide, &mut self.maker]);
        self.s.wait(&mut self.guide, long);
        self.s.wait(&mut self.maker, long);
        self.guide.t
    }
    /// The head with the five tools turns until the one that is wanted hangs at the end of it.
    fn turret(&mut self, t: f32, to: usize) -> f32 {
        if self.tool == to { return t; }
        let b = self.b("turret");
        let was = self.s.now(b, Dof::RY, t);
        // the shorter way round
        let want = -(to as f32) * 72.0;
        let step = (want - was + 180.0).rem_euclid(360.0) - 180.0;
        let end = self.s.go(b, Dof::RY, t, 0.18 + step.abs() / 420.0, was + step, Ease::Snap);
        self.sound(end - 0.05, "arm.mill.copy.index", Spot::On(b, Vec3::ZERO), 0.4, 1.0 + 0.05 * to as f32);
        self.tool = to;
        end + 0.05
    }
    /// The beam runs to one side, with both of them.
    fn beam(&mut self, t: f32, long: f32, to: f32) -> f32 {
        let b = self.b("carriage");
        let was = self.s.now(b, Dof::X, t);
        if (was - to).abs() < 0.01 { return t; }
        self.hum(t, long, "arm.on.mill.copy.carrier", Spot::On(b, Vec3::ZERO), 0.35, 1.0);
        self.s.go(b, Dof::X, t, long, to.clamp(-RUN, RUN), Ease::Oil)
    }
    /// The drum turns until something at so many degrees is where the maker can get at it.
    fn brings(&mut self, t: f32, deg: f32, long: f32) -> f32 {
        let b = self.b("drum");
        let was = self.s.now(b, Dof::RY, t);
        let step = (deg - HANDY - was + 180.0).rem_euclid(360.0) - 180.0;
        if step.abs() < 0.5 { return t; }
        self.drum = was + step;
        let e = *self.s.dice.pick(&[Ease::Snap, Ease::Notch(3), Ease::Oil]);
        let end = self.s.go(b, Dof::RY, t, long.max(step.abs() / 190.0), was + step, e);
        self.sound(end, "arm.mill.copy.drum", Spot::On(b, Vec3::Y * 0.5), 0.45, 1.0);
        end
    }
    /// The seat of one of them turns, with whoever is on it.
    fn turns(&mut self, w: usize, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        self.yaw[w] = to;
        self.s.go(self.seat[w], Dof::RY, t, long, to, e)
    }
    /// Pads: how far each stands open, in degrees; 0 lies at her temples.
    fn pads(&mut self, t: f32, long: f32, open: [f32; 2], e: Ease) -> f32 {
        let shut = ((self.big[0].x * 0.5 * 0.97 - 0.126) / 0.268).clamp(-0.2, 0.6).asin().to_degrees();
        for (n, q, o) in [("tip.pad.l", -1.0f32, open[0]), ("tip.pad.r", 1.0, open[1])] { let b = self.b(n); self.s.go(b, Dof::RY, t, long, q * (shut + o), e); }
        t + long
    }
    /// An arm that is not wanted hangs about where it is until then.
    fn idles(&mut self, which: usize, near: Spot, until: f32) {
        let mut h = [self.sew[0], self.sew[1], self.nurse][which];
        self.s.waits_about(&mut h, near, until);
        match which { 0 | 1 => self.sew[which] = h, _ => self.nurse = h }
    }

    // ------------------------------------------------------------------------------------------ the beats

    /// 0. She comes into the cradle, the pads turn her face to the pot, somebody lifts her chin. The surface is quite still.
    fn seated(&mut self) -> f32 {
        let mut d = self.s.dice.fork("seated");
        self.step(0.0, "seated");
        let mut t = 0.0;
        let table = self.b("table");
        if self.j.place != 1 {
            // (they are brought: the machine takes them as every machine does)
            self.s.set(table, Dof::RY, READY);
            let j = Job { option: 0, place: 0, ..*self.j };
            throat::shared(&mut self.s, self.rig, &Spec::default(), &j, &Station { from_afar: true });
            t = self.s.long;
            // (`Serve` says here that all of it is over, and not that somebody has been put in)
            self.s.cues.retain(|c| c.what != What::Deed(Deed::Serve(0)));
            self.nobody(0.02);
            self.bead(0, t, 0.3, if self.on { 0 } else { 2 });
            self.s.fight(0, t, 0.3, if self.on { 0.35 } else { 0.0 });
        } else {
            self.s.set(table, Dof::RY, 0.0);
            self.s.perch(0, 0.0, 0.0, Spot::On(self.seat[0], Vec3::ZERO), Quat::IDENTITY, Ease::Line);
            self.s.fight(0, 0.0, 0.1, if self.on { 0.35 } else { 0.0 });
            let g = grip(&self.m);
            self.throat[0].mine(&mut self.s);
            for i in 0..3 { self.throat[0].finger(&mut self.s, i, 0.0, 0.0, g[i], Ease::Line); }
            self.bead(0, 0.0, 0.0, if self.on { 0 } else { 2 });
        }
        self.throat[1].mine(&mut self.s);
        for i in 0..3 { self.throat[1].finger(&mut self.s, i, 0.0, 0.0, [WIDE[0] * 0.6, WIDE[1]], Ease::Line); }
        self.bead(1, 0.0, 0.0, 3);
        self.not_before(t - 0.6);
        // ---- she looks at who there is: the glass, the hands, whoever stands there
        let (you, pot) = (Spot::At(self.you()), Spot::at([-X, BRIM, Z]));
        self.sees(t - 0.8, you);
        self.sees(t + self.secs(0.6), Spot::at(PANE));
        self.says(t + 0.3, Voice::Victim, "what_for");
        // ---- the one beside her lifts her chin
        let chin = self.on(0, Vec3::new(0.05, -self.big[0].y * 0.5, -self.big[0].z * 0.42));
        let mut n = self.nurse;
        self.s.point(&n, self.way(0, Vec3::new(-0.2, -0.5, 0.9)), 0.5);
        self.s.open(&n, 0.15, 0.3, Ease::Soft);
        self.s.comes_near(&mut n, &self.hands, chin, Vec3::new(0.4, -0.2, -1.0), 0.10);
        let e = self.secs(0.35);
        self.s.to(&mut n, chin.off([0.0, -0.012, 0.0]), e, Ease::Soft);
        let up = self.secs(0.7);
        self.s.go(self.seat[0], Dof::RX, n.t, up, 7.0, Ease::Soft);
        self.s.wait(&mut n, up + 0.2);
        self.sees(n.t - 0.4, pot);
        self.says(n.t - 0.1, Voice::Staff, "look_there");
        // ---- the pads: the one, the other; they take hold, and turn her
        let first = d.below(2);
        let mut p = n.t - self.secs(0.5);
        let wide = [44.0 - 12.0; 2];
        self.pads(p - 0.3, 0.25, wide, Ease::Soft);
        let twice = d.chance(0.35 + 0.3 * self.j.cruel);
        let e = *d.pick(&[Ease::Hit, Ease::Snap, Ease::Stalk]);
        p = self.pads(p, self.secs(0.42), if first == 0 { [0.0, wide[1]] } else { [wide[0], 0.0] }, e);
        self.sound(p - 0.05, "arm.mill.copy.felt", self.on(0, Vec3::ZERO), 0.4, 1.0);
        p = self.pads(p + d.range(0.05, 0.35), self.secs(0.38), [0.0; 2], e);
        self.sound(p - 0.05, "arm.mill.copy.felt", self.on(0, Vec3::ZERO), 0.5, 0.92);
        if twice {
            p = self.pads(p + 0.25, 0.22, [9.0; 2], Ease::Out);
            p = self.pads(p + 0.15, 0.20, [-1.5; 2], Ease::Hit);
            self.sound(p - 0.03, "arm.mill.copy.felt", self.on(0, Vec3::ZERO), 0.6, 0.85);
        }
        self.hum(p + 0.1, self.secs(1.5), "arm.on.mill.copy.ringgear", Spot::On(self.seat[0], Vec3::ZERO), 0.25, 1.7);
        let q = self.secs(1.5);
        let t2 = self.turns(0, p + 0.15, q, LOOK, Ease::Oil);
        self.s.cue(t2, What::Dread(0.08));
        // ---- a lock is put straight, for no reason that anybody could give
        let temple = self.side(1.0, 0.35, -0.55);
        self.s.to(&mut n, self.on(0, temple.p + temple.n * 0.10), up, Ease::Soft);
        n.t = n.t.max(t2 - 0.4);
        self.s.point(&n, self.way(0, Self::into(temple.n)), 0.3);
        let e = self.secs(0.5);
        self.s.to(&mut n, self.on(0, temple.p + temple.n * 0.02), e, Ease::Stalk);
        self.s.to(&mut n, self.on(0, temple.p + Vec3::new(0.012, -0.05, 0.03)), e, Ease::Soft);
        self.s.home(&mut n, 0.9);
        self.nurse = n;
        self.sees(t2 + 0.2, pot);
        // ---- meanwhile both stretch themselves, exactly alike; and a drop falls into the pot
        let stretch = d.range(0.10, 0.22);
        for (w, q) in [(0usize, 1.0f32), (1, -1.0)] {
            let mut h = if w == 0 { self.guide } else { self.maker };
            h.t = t.max(h.t) + 0.3;
            let home = self.home(h.arm);
            let e = self.secs(1.1);
            self.s.to(&mut h, home.off([q * 0.05, -stretch, -0.12]), e, Ease::Stalk);
            self.s.wait(&mut h, 0.3);
            self.s.to(&mut h, home.off([0.0, 0.02, 0.03]), e * 0.8, Ease::Soft);
            if w == 0 { self.guide = h } else { self.maker = h }
        }
        let drip = t2 + d.range(0.1, 0.6);
        self.s.fx(drip, 0.10, Fx::Oil, Spot::at([-X + 0.02, 1.9, Z]), [0.0, -1.0, 0.0], 0.35);
        self.sound(drip + 0.42, "arm.mill.drip", pot, 0.5, 0.8);
        let t = t2.max(drip + 0.8).max(self.nurse.t - 0.8);
        for i in 0..2 { let h = self.home(self.sew[i].arm); self.idles(i, h, t); }
        t + self.secs(d.range(0.3, 0.9 + self.j.cruel))
    }
    fn home(&self, arm: usize) -> Spot {
        let a = &self.rig.arms[arm];
        let f = &self.rig.bones[a.foot as usize];
        Spot::On(f.on, f.rest.transform_point3(a.home.0))
    }

    /// 1. The ball goes over her; and over the pot, where there is nobody, the other hand makes the same movements in the air.
    fn traced(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("traced");
        for h in [&mut self.guide, &mut self.maker] { h.t = h.t.max(t); }
        let t0 = self.turret(self.maker.t, BURNER);
        self.maker.t = self.maker.t.max(t0);
        // (it is not lit, as far as that goes: a flame the size of a fingernail stands on it, so that one sees where it is in the air)
        let flame = self.b("flame");
        self.s.go(flame, Dof::Size, t0 + 0.1, 0.12, -0.45, Ease::Out);
        self.lamp("flame", t0 + 0.1, 0.12, 0.22);
        self.sound(t0 + 0.1, "arm.mill.stove", Spot::On(flame, Vec3::ZERO), 0.15, 1.5);
        // ---- it stops before her, and lets itself be looked at. So does the other one, and there is nobody to look
        let first = self.front(d.range(-0.4, 0.4), 0.42);
        self.last = Place { p: Vec3::new(0.0, 0.5, -0.5), n: Vec3::new(0.0, 0.6, -1.0).normalize() };
        let e = self.secs(1.5);
        self.both(first, 0.20, e, Ease::Stalk);
        self.sees(self.guide.t - e * 0.5, Spot::On(self.rig.arms[self.guide.arm].tool, Vec3::NEG_Y * REACH));
        let w = self.secs(d.range(0.3, 0.8 + 0.8 * self.j.cruel));
        self.both_wait(w);
        self.s.cue(self.guide.t, What::Dread(0.10));
        // ---- what it goes over: strokes from one place to another, or only a touch
        let (f, sd, ov, bh) = (|u: f32, v: f32| self.front(u, v), |q: f32, v: f32, w: f32| self.side(q, v, w), |u: f32, w: f32| self.over(u, w), |u: f32, v: f32| self.behind(u, v));
        let q = d.sign();
        // (each with the stroke of the drawing it leaves in the glass; theirs on the left come first there)
        let of = |a: usize, side: f32| a + (side > 0.0) as usize;
        let mut brow = vec![(vec![f(-0.18 * q, 0.44), f(-0.62 * q, 0.40)], of(1, -q)), (vec![f(0.18 * q, 0.44), f(0.62 * q, 0.40)], of(1, q)), (vec![f(-0.80 * q, -0.10), f(-0.52 * q, -0.34)], of(3, -q)), (vec![f(0.80 * q, -0.10), f(0.52 * q, -0.34)], of(3, q)), (vec![f(0.0, 0.10), f(0.0, -0.18)], 5)];
        let mut round = vec![(vec![sd(q, 0.05, 0.05)], of(7, q)), (vec![ov(0.0, -0.6), ov(0.0, 0.3)], 9), (vec![bh(0.0, -0.30)], 99), (vec![sd(-q, 0.05, 0.05)], of(7, -q)), (vec![sd(q, 0.5, -0.35), sd(q, -0.75, -0.30)], 9), (vec![sd(-q, 0.5, -0.35), sd(-q, -0.75, -0.30)], 9)];
        let crack = vec![f(0.55 * q, -0.10), f(0.68 * q, -0.40), f(0.50 * q, -0.60)];
        let lips = vec![f(-0.26 * q, -0.47), f(0.0, -0.42), f(0.26 * q, -0.47), f(0.0, -0.56), f(-0.22 * q, -0.50)];
        let chin = vec![f(-0.40 * q, -0.86), f(0.0, -0.90), f(0.40 * q, -0.86)];
        d.shuffle(&mut brow);
        let mut list: Vec<(Vec<Place>, u8, usize)> = brow.into_iter().map(|(p, w)| (p, 0, w)).collect();
        // (round the head it goes in one go: up over the crown and down at the other side, or the other way about)
        if d.chance(0.5) { round.reverse(); }
        if d.chance(0.5) { round.swap(0, 3); }
        let cut = d.int(3, 5) as usize;
        let at = d.int(1, list.len() as i32 - 1) as usize;
        for (i, (r, w)) in round.into_iter().take(cut).enumerate() { list.insert((at + i).min(list.len()), (r, 1, w)); }
        list.insert(d.below(list.len()), (crack, 2, 10));
        list.push((chin, 0, 0));
        list.push((lips, 3, 6));
        // two of them it does twice
        let again = d.below(4);
        let twice = list[again].clone();
        list.insert(again + 2, twice);
        let starts = if self.on && d.chance(0.05 + 0.25 * self.m.fear) { Some(d.int(2, list.len() as i32 - 3) as usize) } else { None };
        let n = list.len();
        for (i, (p, sort, line)) in list.into_iter().enumerate() {
            let quick = 1.0 - 0.25 * (i as f32 / n as f32);
            let to = self.secs(d.range(0.42, 0.72)) * quick;
            let e = *d.pick(&[Ease::Stalk, Ease::Soft, Ease::Stalk, Ease::Snap]);
            let t0 = self.guide.t;
            self.both(p[0], 0.0, to, e);
            let near_eye = p[0].n.z < -0.8 && p[0].p.y > -0.02 && p[0].p.y < self.big[0].y * 0.24;
            // she shuts the one it comes too near to
            if near_eye && self.on { let i = (p[0].p.x > 0.0) as usize; let t = t0 + to * 0.62; let mut v = [None; 2]; v[i] = Some(0.0); self.lids(t, 0.08, v); let mut o = [None; 2]; o[i] = Some(1.0); let t1 = t + to * 0.5 + 0.8 * self.q; self.lids(t1, 0.16, o); }
            self.sound(self.guide.t, "arm.mill.copy.feel", self.on(0, p[0].p), 0.22, d.range(0.9, 1.15));
            self.swells(t0, self.guide.t, p[0]);
            let t1 = self.guide.t;
            self.draws(line, t1, &mut d);
            let stop = self.secs(match sort { 3 => 0.5 + 1.2 * self.j.cruel, 2 => 0.35, _ => d.range(0.08, 0.30) });
            self.both_wait(stop);
            for q in p.iter().skip(1) {
                let t1 = self.guide.t;
                let long = self.secs(match sort { 3 => 0.30 + 0.35 * self.j.cruel, 2 => 0.45, 1 => 0.55, _ => 0.32 }) * d.range(0.85, 1.2);
                self.both(*q, 0.0, long, if sort == 2 { Ease::Notch(3) } else { Ease::Soft });
                self.swells(t1, self.guide.t, *q);
                self.hum(t1, long, "arm.on.mill.copy.pen", self.on(0, q.p), 0.14, 1.0);
            }
            if sort == 2 { self.says(self.guide.t, Voice::Staff, "crack"); }
            if sort == 3 { self.says(self.guide.t + 0.2, Voice::Victim, "traced"); }
            // ---- she starts; and the tool over there does it as well
            if starts == Some(i) {
                let t = self.guide.t;
                self.s.perch(0, t, 0.09, Spot::On(self.seat[0], Vec3::new(0.0, 0.004, 0.012)), Quat::from_rotation_y(0.10 * q) * Quat::from_rotation_x(0.06), Ease::Out);
                let hop = Place { p: self.last.p + Vec3::new(0.05 * q, 0.045, 0.0), ..self.last };
                self.both(hop, 0.015, 0.09, Ease::Out);
                self.blinks(t, 0.5);
                self.s.go(flame, Dof::Size, t, 0.05, 0.5, Ease::Out);
                self.s.go(flame, Dof::Size, t + 0.35, 0.4, -0.45, Ease::Soft);
                self.lamp("flame", t, 0.04, 1.0);
                self.lamp("flame", t + 0.35, 0.3, 0.22);
                self.s.fx(t, 0.25, Fx::Sparks, self.on(1, hop.p), [0.0, 0.3, -1.0], 0.5);
                self.sound(t, "arm.mill.slip", self.on(0, hop.p), 0.5, 1.3);
                self.hurts(t, 0.10);
                self.s.deed(t, Deed::Wrong(wrong::SCAR));
                let w = self.secs(0.8 + 0.6 * self.j.cruel);
                self.both_wait(w);
                self.s.perch(0, t + 0.5, 0.5, Spot::On(self.seat[0], Vec3::ZERO), Quat::IDENTITY, Ease::Soft);
                // (and is held a little faster from now on)
                let p = self.pads(t + 0.4, 0.2, [-2.5; 2], Ease::Hit);
                self.sound(p, "arm.mill.copy.felt", self.on(0, Vec3::ZERO), 0.6, 0.8);
                self.says(t + 0.6, Voice::Staff, "started");
            }
            // now and then she looks across, at what is being done there to nobody
            if d.chance(0.55) { let t = self.guide.t - 0.2; let tool = Spot::On(self.rig.arms[if d.chance(0.6) { self.maker.arm } else { self.guide.arm }].tool, Vec3::NEG_Y * REACH); self.sees(t, tool); }
        }
        // ---- both draw back, and wait, open
        let up = Place { p: Vec3::new(0.10, 0.16, -self.big[0].z * 0.5), n: Vec3::new(0.25, 0.75, -0.6).normalize() };
        let e = self.secs(0.8);
        let t = self.both(up, 0.30, e, Ease::Soft);
        self.swells(t - 0.6, t, Place { p: Vec3::new(0.0, 0.4, 0.0), ..up });
        self.s.go(flame, Dof::Size, t - 0.5, 0.1, -1.0, Ease::In);
        self.lamp("flame", t - 0.5, 0.1, 0.0);
        self.sees(t - 0.2, Spot::at([-X, BRIM, Z]));
        t + self.secs(0.25)
    }
    /// A stroke of her face appears in the glass, where the ball has just been.
    fn draws(&mut self, line: usize, t: f32, d: &mut Dice) {
        if line >= STROKES { return; }
        let b = self.b(&format!("draw{line}"));
        if self.s.now(b, Dof::Size, t) > -0.5 { return; }
        self.s.go(b, Dof::Size, t + 0.05, 0.01, 0.0, Ease::Line);
        self.flickers(b, t + 0.05, d);
        self.sound(t + 0.05, "arm.mill.copy.tick", Spot::at(PANE), 0.15, 0.9 + 0.03 * line as f32);
    }
    /// A voice stands in the glass for so long: hers (0), or the other's (1 wrong, 2 nearer, 3 the same). It grows out of the row where the mouth is, and beats as long as it speaks.
    fn tone(&mut self, n: usize, t: f32, speaks: f32, stays: f32, d: &mut Dice) {
        let b = self.b(&format!("tone{n}"));
        self.s.go(b, Dof::Size, t, 0.01, 0.0, Ease::Line);
        self.s.go(b, Dof::Long, t, 0.01, -0.85, Ease::Line);
        let mut x = t + 0.01;
        while x < t + speaks { let long = d.range(0.06, 0.13); x = self.s.go(b, Dof::Long, x, long, d.range(-0.55, 0.12), Ease::Soft); }
        self.s.go(b, Dof::Long, x, 0.10, 0.0, Ease::Soft);
        self.s.go(b, Dof::Size, t + stays.max(speaks + 0.12), 0.01, -1.0, Ease::Line);
    }
    /// Nothing is left of the face in the glass but its mouth, for so long; then the rest comes back.
    fn only_the_mouth(&mut self, t: f32, back: f32) {
        for i in (0..STROKES).filter(|i| *i != 6) {
            let b = self.b(&format!("draw{i}"));
            if self.s.now(b, Dof::Size, t) < -0.5 { continue; }
            let a = 0.05 * ((i * 7) % STROKES) as f32;
            self.s.go(b, Dof::Size, t + a, 0.01, -1.0, Ease::Line);
            self.s.go(b, Dof::Size, back + a, 0.01, 0.0, Ease::Line);
        }
    }
    /// A stroke that is there goes out and comes on again, so many times.
    fn winks(&mut self, line: usize, t: f32, n: usize) {
        let b = self.b(&format!("draw{line}"));
        if self.s.now(b, Dof::Size, t) < -0.5 { return; }
        for i in 0..n { let a = t + 0.16 * i as f32; self.s.go(b, Dof::Size, a, 0.01, -1.0, Ease::Line); self.s.go(b, Dof::Size, a + 0.08, 0.01, 0.0, Ease::Line); }
    }
    /// And all of it goes out, one stroke after another.
    fn wipes(&mut self, t: f32) {
        for i in 0..STROKES { let b = self.b(&format!("draw{i}")); let a = t + 0.06 * ((i * 7) % STROKES) as f32; self.s.go(b, Dof::Size, a, 0.01, -1.0, Ease::Line); }
    }
    /// What is in the pot leans after the tool that goes about over it.
    fn swells(&mut self, a: f32, b: f32, at: Place) {
        let o = self.turned(1) * (at.p + at.n * 0.02);
        let (x, z) = (o.x.clamp(-0.19, 0.19) * 0.9, o.z.clamp(-0.19, 0.19) * 0.9);
        let high = (0.62 - (at.p.y + 0.16) * 1.5).clamp(0.0, 0.95);
        let q = self.b("swell");
        self.s.go(q, Dof::X, a, (b - a).max(0.05) + 0.12, x, Ease::Soft);
        self.s.go(q, Dof::Z, a, (b - a).max(0.05) + 0.12, z, Ease::Soft);
        self.s.go(q, Dof::Size, a, (b - a).max(0.05) + 0.12, high - 1.0, Ease::Soft);
    }

    /// 2. A lamp is swung behind her skull, and her own bones show through her face. A needle goes from contact to contact, and at each something in it moves by itself.
    fn lit_through(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("lit");
        let glare = self.b("glare");
        let q = self.secs(1.3);
        self.lamp("lamp.her", t, 0.8, 0.22);
        let t1 = self.s.go(glare, Dof::RY, t + 0.1, q, TURNED + LOOK, Ease::Stalk);
        self.sound(t1, "arm.mill.latch", Spot::On(glare, Vec3::ZERO), 0.4, 1.4);
        for (k, v) in [(0.0f32, 0.7f32), (0.10, 0.1), (0.22, 0.9), (0.30, 0.2), (0.45, 1.0)] { self.lamp("glare.lamp", t1 + 0.15 + k, 0.03, v); if self.on || k > 0.4 { self.s.through(0, t1 + 0.15 + k, 0.03, Some(v)); } }
        self.sound(t1 + 0.15, "arm.mill.copy.switch", Spot::On(glare, Vec3::Y * 0.6), 0.5, 1.0);
        // ---- the other one of the two takes its lens, and comes to look
        self.guide.t = self.guide.t.max(t);
        self.maker.t = self.maker.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, LENS);
        self.beam(t, self.secs(1.6), 0.30);
        let far = Spot::at([-0.06, 1.72, Z - 0.42]);
        self.s.point(&self.maker, Way::To(self.on(0, Vec3::ZERO)), 0.8);
        let mut m = self.maker;
        self.s.to(&mut m, far, q * 1.3, Ease::Soft);
        self.lamp("lens", t + 0.4, 0.3, 0.55);
        self.maker = m;
        let mut g = self.guide;
        self.s.to(&mut g, Spot::at([X + 0.30, 2.25, Z + 0.25]), q * 1.1, Ease::Soft);
        self.guide = g;
        // ---- a needle folds out of the wrist
        let rod = self.b("rod");
        self.nurse.t = self.nurse.t.max(t + 0.3);
        let mut n = self.nurse;
        self.s.go(rod, Dof::RX, n.t, 0.45, 0.0, Ease::Snap);
        self.sound(n.t + 0.3, "arm.mill.copy.index", Spot::On(rod, Vec3::ZERO), 0.4, 1.5);
        self.s.open(&n, 0.0, 0.3, Ease::Snap);
        // (the end of it is a little farther out than the fingers)
        let tip = 0.054;
        let c = |w: &Work, k: usize| match k { 0 => w.front(-0.78, 0.30), 1 => w.front(0.78, 0.30), 2 => w.front(-0.36, 0.52), 3 => w.front(0.36, 0.52), 4 => w.front(-0.62, -0.42), 5 => w.front(0.62, -0.42), 6 => w.side(1.0, -0.3, 0.1), 7 => w.front(0.0, -0.72), _ => w.over(0.35, -0.2) };
        let mut order: Vec<usize> = (0..9).collect();
        d.shuffle(&mut order);
        let wrong_one = if d.chance(0.30) { d.int(2, 7) as usize } else { 99 };
        let mut deg = 0.0f32;
        let drum = self.b("drum");
        let was = self.s.now(drum, Dof::RY, t);
        self.sees(t1, Spot::On(self.rig.arms[self.maker.arm].tool, Vec3::NEG_Y * REACH));
        self.says(t1 + 0.8, Voice::Victim, "lit");
        self.glances.push((t1 + 0.6, Some(Vec3::new(X, 1.55, Z))));
        let arc = self.lit("rod.arc");
        for (i, k) in order.iter().copied().enumerate() {
            let p = c(self, k);
            self.s.point(&n, self.way(0, Self::into(p.n)), 0.3);
            let far = self.on(0, p.p + p.n * (0.05 + tip));
            let long = self.secs(if i == 0 { 0.9 } else { d.range(0.30, 0.50) * (1.0 - 0.03 * i as f32) });
            let e = *d.pick(&[Ease::Snap, Ease::Stalk, Ease::Soft]);
            let out = self.turned(0) * (p.n * 0.06);
            self.s.over(&mut n, far, long, e, out.into());
            self.s.to(&mut n, self.on(0, p.p + p.n * tip), 0.10, Ease::Hit);
            let t = n.t;
            let hold = self.secs(d.range(0.30, 0.48) + 0.35 * self.j.cruel);
            // current
            self.s.go(self.b("rod.arc"), Dof::Size, t, 0.02, 0.0, Ease::Line);
            self.s.lamp(arc, t, 0.02, 1.0);
            self.s.fx(t, 0.14, Fx::Crackle, self.on(0, p.p), [0.0, 0.2, -1.0], 0.5);
            self.sound(t, "arm.mill.copy.relay", self.on(0, p.p), 0.45, 0.8 + 0.09 * i as f32);
            self.hurts(t, 0.05 + 0.15 * self.j.cruel);
            // something moves by itself; and once it is something else
            let what = if i == wrong_one { order[(i + 1) % 9] } else { k };
            if self.on {
                let (a, long) = (t + 0.04, hold * 0.8);
                match what {
                    0 => { self.s.lid(0, 0, a, 0.05, Some(0.0)); self.s.lid(0, 0, a + long, 0.12, Some(1.0)); }
                    1 => { self.s.lid(0, 1, a, 0.05, Some(0.0)); self.s.lid(0, 1, a + long, 0.12, Some(1.0)); }
                    2 => self.s.shows(0, a, long, Feeling::Anger, 0.9),
                    3 => self.s.shows(0, a, long, Feeling::Surprise, 0.9),
                    4 => { self.s.smile(0, a, 0.05, Some(1.0)); self.s.smile(0, a + long, 0.1, None); }
                    5 => { self.s.smile(0, a, 0.05, Some(-1.0)); self.s.smile(0, a + long, 0.1, None); }
                    6 => { self.s.eyes(0, a, Some(self.on(0, Vec3::new(1.2, 0.4, -0.6)))); self.s.eyes(0, a + long, None); }
                    7 => { for z in 0..3 { self.s.lips(0, a + z as f32 * long / 3.0, 0.05, Some(if z % 2 == 0 { 0.7 } else { 0.1 })); } self.s.lips(0, a + long, 0.08, Some(0.0)); }
                    _ => self.s.shows(0, a, long, Feeling::Joy, 1.0),
                }
            }
            self.winks([3, 4, 1, 2, 6, 6, 8, 0, 9][k], t, 2);
            // the magazine goes on by a tray; and the pen writes it down
            deg += 24.0;
            self.s.go(drum, Dof::RY, t + 0.06, 0.20, was + deg, Ease::Snap);
            self.sound(t + 0.22, "arm.mill.copy.drum", Spot::On(drum, Vec3::Y * 0.5), 0.35, 1.0 + 0.03 * i as f32);
            self.scribbles(t + 0.1, hold, 9.0 + 6.0 * (i % 3) as f32);
            if i == wrong_one {
                self.s.deed(t + hold, Deed::Wrong(wrong::CONTACT));
                self.says(t + hold * 0.6, Voice::Staff, "wrong_contact");
                self.s.wait(&mut n, self.hands.secsish(0.5));
            } else if k == 0 { self.says(t + hold * 0.5, Voice::Victim, "contact"); }
            self.s.wait(&mut n, hold);
            self.s.lamp(arc, n.t, 0.03, 0.0);
            self.s.go(self.b("rod.arc"), Dof::Size, n.t, 0.02, -1.0, Ease::Line);
            let q = self.secs(0.12);
            self.s.to(&mut n, far, q, Ease::Out);
        }
        self.drum = was + deg;
        // ---- once too much
        if self.on && d.chance(0.10 + 0.30 * self.j.cruel) {
            let t = n.t;
            self.s.power(0, t, 0.05, Some(2.0));
            self.s.shows(0, t, 0.25, Feeling::Pain, 1.0);
            self.s.fx(t, 0.3, Fx::Crackle, self.on(0, Vec3::ZERO), [0.0, 1.0, 0.0], 1.2);
            self.sound(t, "arm.mill.copy.solder", self.on(0, Vec3::ZERO), 0.8, 1.0);
            self.hurts(t, 0.4);
            self.s.power(0, t + 0.25, 0.08, Some(0.0));
            self.lids(t + 0.3, 0.2, [Some(0.45); 2]);
            self.s.through(0, t + 0.25, 0.1, Some(0.5));
            let out = 2.0 * self.q;
            self.s.power(0, t + 0.25 + out, 0.5, Some(1.0));
            self.lids(t + 0.4 + out, 0.4, [Some(1.0); 2]);
            self.says(t + 1.0, Voice::Staff, "too_much");
            self.s.deed(t + 0.3, Deed::Wrong(wrong::BURNT));
            self.s.wait(&mut n, out + 0.7);
        }
        // ---- and is dark again
        let t = n.t;
        self.s.through(0, t + 0.1, 0.25, Some(0.0));
        self.s.through(0, t + 0.4, 0.05, None);
        self.lamp("glare.lamp", t + 0.1, 0.25, 0.0);
        self.lamp("lens", t + 0.1, 0.3, 0.05);
        self.lamp("lamp.her", t + 0.2, 0.9, 0.85);
        self.s.go(glare, Dof::RY, t + 0.4, q, 78.0, Ease::Soft);
        self.s.go(rod, Dof::RX, t + 0.2, 0.4, 158.0, Ease::Snap);
        self.s.home(&mut n, 1.0);
        self.nurse = n;
        let h = [self.home(self.sew[0].arm), self.home(self.sew[1].arm)];
        for i in 0..2 { self.idles(i, h[i], t); }
        self.maker.t = self.maker.t.max(t - 0.2);
        self.guide.t = self.guide.t.max(t - 0.2);
        t + self.secs(0.5)
    }
    /// The pen in the corner has something to write.
    fn scribbles(&mut self, t: f32, long: f32, wide: f32) {
        let (pen, paper) = (self.b("pen"), self.b("paper"));
        let mut x = t;
        let mut q = wide;
        while x < t + long { x = self.s.go(pen, Dof::RY, x, 0.055, q, Ease::Line); q = -q * 0.86; }
        self.s.go(pen, Dof::RY, x, 0.12, 0.0, Ease::Soft);
        let was = self.s.now(paper, Dof::RZ, t);
        self.s.go(paper, Dof::RZ, t, long + 0.2, was + 11.0, Ease::Line);
    }

    /// 3. The surface bulges, and breaks. What is inside a head comes up out of it, black and dripping, looking at her.
    fn drawn(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("drawn");
        let pot = Spot::at([-X, BRIM, Z]);
        let (swell, seat, oil) = (self.b("swell"), self.seat[1], self.b("oil"));
        self.lamp("lamp.pot", t, 1.4, 1.0);
        self.beam(t, self.secs(1.4), 0.0);
        // ---- both hands stand off, open, and wait. She looks where they look
        self.sees(t, pot);
        for (w, h) in [(0usize, self.guide), (1, self.maker)] {
            let mut h = h;
            h.t = h.t.max(t);
            let long = self.secs(1.6);
            self.s.point(&h, self.way(w, Vec3::new(-0.3, -0.8, 0.7)), long);
            self.s.to(&mut h, self.on(w, Vec3::new(0.16, 0.42, -0.42)), long, Ease::Soft);
            if w == 0 { self.guide = h } else { self.maker = h }
        }
        self.last = Place { p: Vec3::new(0.16, 0.42, -0.42), n: Vec3::new(0.3, 0.7, -0.7).normalize() };
        let t = Self::beat(t + self.secs(0.6));
        self.hum(t - 0.4, self.secs(10.0), "arm.on.mill.copy.stir", pot, 0.35, 0.7);
        // ---- something is under it, that was not there before
        for (dof, v) in [(Dof::X, 0.0f32), (Dof::Z, 0.0)] { self.s.go(swell, dof, t - 0.3, 0.8, v, Ease::Soft); }
        let mut x = t;
        for (k, v) in [(0.7f32, 0.35f32), (0.5, 0.15), (0.9, 1.1), (0.6, 0.9), (0.9, 1.9)] { x = self.s.go(swell, Dof::Size, x, self.secs(k), v - 1.0, Ease::Soft); }
        self.s.go(oil, Dof::Y, t, self.secs(3.4), 0.018, Ease::Soft);
        self.sound(t + 0.6, "arm.mill.copy.pot", pot, 0.4, 0.7);
        let up = x - self.secs(0.35);
        // ---- it is stretched over a crown; and tears
        let skin: Vec<Id> = (0..6).map(|i| self.b(&format!("skin{i}"))).collect();
        self.yaw[1] = -LOOK;
        self.s.go(seat, Dof::RY, up - 1.0, 0.5, -LOOK, Ease::Line);
        self.nobody(up - 0.4);
        let mut high = -DEEP;
        let tears = d.chance(0.06);
        let stops = d.int(1, 2);
        let mut t = up;
        // (it comes until its brow is free)
        t = self.s.go(seat, Dof::Y, t, self.secs(1.6), -DEEP + 0.17, Ease::In);
        let burst = t - self.secs(0.25);
        for (i, b) in skin.iter().enumerate() {
            let late = 0.05 * ((i * 5) % 6) as f32;
            let a = burst + late;
            self.s.go(*b, Dof::Size, a - 0.12, 0.10, 0.15, Ease::Out);
            self.s.set(*b, Dof::RX, -24.0);
            self.s.go(*b, Dof::RX, a - 0.02, 0.45, -8.0, Ease::Out);
            self.s.go(*b, Dof::Y, a, 0.5, 0.06, Ease::Soft);
            self.s.go(*b, Dof::Size, a + 0.05, 0.6, 0.45, Ease::Out);
            // and lies down again, one after another
            let f = a + 0.7 + d.range(0.0, 1.0);
            self.s.go(*b, Dof::RX, f, 0.9, 96.0, Ease::In);
            self.s.go(*b, Dof::Y, f + 0.3, 0.8, -0.035, Ease::Soft);
            self.s.go(*b, Dof::Size, f + 0.9, 0.7, -1.0, Ease::Soft);
        }
        self.s.go(swell, Dof::Size, burst, 0.12, -1.0, Ease::Out);
        // strings of it hold on to what is leaving, and give one after another
        for i in 0..4 {
            let b = self.b(&format!("slime{i}.0"));
            self.s.go(b, Dof::Size, burst + 0.2, 0.05, 0.0, Ease::Line);
            self.s.go(b, Dof::Size, burst + self.secs(d.range(2.2, 5.5)) + 0.4 * i as f32, 0.10, -1.0, Ease::In);
        }
        self.glances.push((burst + 0.2, Some(Vec3::new(-X, 1.45, Z))));
        self.sound(burst, "arm.mill.copy.tear", pot, 0.9, d.range(0.9, 1.1));
        self.s.fx(burst, 0.5, Fx::Gush, pot, [0.0, 1.0, 0.0], 0.5);
        self.s.cue(burst, What::Dread(0.18));
        self.s.cue(burst, What::Jolt(0.05));
        if self.on {
            self.lids(burst, 0.10, [Some(1.2); 2]);
            self.s.shows(0, burst + 0.1, self.secs(1.8), Feeling::Fear, 0.5 + 0.5 * self.m.fear);
            self.sees(burst - 0.1, self.on(1, Vec3::new(0.0, 0.05, -0.1)));
            // she pulls at what holds her: three times, and each time it gives a little, and takes hold again
            self.s.fight(0, burst + 0.1, 0.2, 0.95);
            self.s.fight(0, burst + self.secs(2.6), 1.2, 0.40);
            let mut x = burst + 0.35;
            let mut q = d.sign();
            for i in 0..3 {
                let much = 1.0 - 0.22 * i as f32;
                self.s.go(self.seat[0], Dof::RZ, x, 0.10, q * 3.2 * much, Ease::Out);
                self.pads(x, 0.10, if q > 0.0 { [4.0 * much, -0.5] } else { [-0.5, 4.0 * much] }, Ease::Out);
                self.s.go(self.seat[0], Dof::RZ, x + 0.16, 0.22, 0.0, Ease::Soft);
                self.pads(x + 0.16, 0.16, [-1.0; 2], Ease::Hit);
                self.sound(x + 0.05, "arm.mill.strain", self.on(0, Vec3::NEG_Y * 0.15), 0.35 * much, 1.6);
                x += self.secs(d.range(0.45, 0.75));
                q = -q;
            }
            // and shuts her eyes, and has to open them
            self.lids(x + 0.1, 0.12, [Some(0.0); 2]);
            self.lids(x + self.secs(d.range(0.9, 1.5)), 0.30, [Some(1.15); 2]);
        }
        high += 0.17;
        // ---- it runs off it
        self.s.fx(burst, self.secs(7.5), Fx::Oil, self.on(1, Vec3::new(0.05, -self.big[1].y * 0.44, -self.big[1].z * 0.45)), [0.0, -1.0, 0.0], 1.0);
        self.s.fx(burst + 0.5, self.secs(6.0), Fx::Oil, self.on(1, Vec3::new(-0.10, -self.big[1].y * 0.44, -self.big[1].z * 0.15)), [0.0, -1.0, 0.0], 0.8);
        // ---- on it comes, and stops, as if it had to think; and leans
        let lean = d.sign() * d.range(5.0, 10.0);
        let mut left = -high;
        if tears { t = self.falls_back(t, &mut d); }
        for i in 0..stops {
            let share = if i + 1 == stops { 0.62 } else { 0.40 };
            let step = left * share;
            high += step;
            left -= step;
            t = self.s.go(seat, Dof::Y, t + self.secs(d.range(0.15, 0.7)), self.secs(2.6 * share + 0.5), high, Ease::Oil);
            self.sound(t, "arm.mill.strain", pot, 0.4, 0.8);
            if i == 0 { self.s.go(seat, Dof::RZ, t - 0.9, 0.9, lean, Ease::Soft); self.s.go(seat, Dof::RX, t - 0.9, 0.9, -4.0, Ease::Soft); self.says(t + 0.2, Voice::Victim, "bones"); }
        }
        // ---- two hands set it straight, one from either side, as one does with a picture
        let from = [1.0f32, -1.0];
        for i in 0..2 {
            let q = from[i];
            let mut h = self.sew[i];
            h.t = h.t.max(t - self.secs(0.9));
            let p = Vec3::new(q * (self.big[1].x * 0.5 - 0.02), -0.02, 0.04);
            self.s.point(&h, self.way(1, Vec3::new(-q, -0.5, -0.25)), 0.4);
            self.s.open(&h, 0.2, 0.2, Ease::Soft);
            let e = self.secs(0.7);
            self.s.to(&mut h, self.on(1, p + Vec3::X * q * 0.10), e, Ease::Snap);
            self.s.to(&mut h, self.on(1, p), 0.18, Ease::Hit);
            self.sew[i] = h;
        }
        t = self.s.meet(&mut self.sew.iter_mut().collect::<Vec<_>>()[..]).max(t);
        self.s.go(seat, Dof::RZ, t, self.secs(0.7), 0.0, Ease::Notch(3));
        self.s.go(seat, Dof::RX, t, self.secs(0.7), 0.0, Ease::Soft);
        self.sound(t + 0.2, "arm.mill.tap", self.on(1, Vec3::ZERO), 0.4, 0.7);
        t = self.s.go(seat, Dof::Y, t + 0.2, self.secs(1.8), 0.0, Ease::Oil);
        self.somebody(t);
        self.s.deed(t, Deed::Fit(0));
        // ---- and the pot sinks away from under it
        let p = self.b("pot");
        let q = self.secs(1.5);
        self.s.go(p, Dof::Y, t + 0.1, q, -SINKS, Ease::Oil);
        self.s.go(oil, Dof::Y, t + 0.1, q, -0.03, Ease::Soft);
        self.sound(t + 0.3, "arm.mill.copy.pot", pot, 0.6, 0.5);
        for i in 0..3 { let g = grip(&Mind { size: self.big[1], class: self.kind, ..self.m }); let e = self.throat[1].finger(&mut self.s, i, t + 0.15 + 0.16 * i as f32, 0.2, g[i], Ease::Hit); self.sound(e, "arm.mill.head.finger", Spot::On(seat, Vec3::ZERO), 0.4, 0.8 + 0.1 * i as f32); }
        for i in 0..2 { let mut h = self.sew[i]; h.t = h.t.max(t); self.s.home(&mut h, 0.9); self.sew[i] = h; }
        if self.on { self.lids(t, 0.4, [Some(1.0); 2]); }
        let h = self.home(self.nurse.arm);
        self.idles(2, h, t);
        t + self.secs(0.9 + 0.5 * self.j.cruel)
    }
    /// Half a face slides back into it. It is stirred, and begun again: whoever that was is in there.
    fn falls_back(&mut self, t: f32, d: &mut Dice) -> f32 {
        let (seat, pot) = (self.seat[1], Spot::at([-X, BRIM, Z]));
        let t = self.s.go(seat, Dof::Y, t, self.secs(1.6), -0.30, Ease::Oil);
        self.s.go(seat, Dof::RZ, t, 0.7, 24.0, Ease::In);
        self.sound(t + 0.3, "arm.mill.copy.tear", self.on(1, Vec3::ZERO), 1.0, 0.7);
        self.s.deed(t + 0.4, Deed::Wrong(wrong::TORN));
        self.s.fx(t + 0.3, 0.6, Fx::Gush, self.on(1, Vec3::ZERO), [0.3, 0.2, -0.4], 1.0);
        let t = self.s.go(seat, Dof::Y, t + 0.4, 1.1, -DEEP, Ease::In);
        self.sound(t - 0.2, "arm.mill.copy.pot", pot, 1.0, 0.8);
        self.s.fx(t - 0.3, 0.4, Fx::Gush, pot, [0.0, 1.0, 0.0], 0.9);
        self.says(t + 0.4, Voice::Staff, "again");
        self.says(t + 1.8, Voice::Victim, "again");
        self.s.go(seat, Dof::RZ, t, 0.5, 0.0, Ease::Soft);
        // the maker goes in to the wrist, and round, and round
        let mut h = self.maker;
        h.t = h.t.max(t + 0.2);
        self.s.point(&h, Way::DOWN, 0.5);
        let n = d.int(8, 11);
        for i in 0..n { let a = i as f32 * 1.4; self.s.to(&mut h, pot.off([a.sin() * 0.16, -0.10, a.cos() * 0.16]), self.secs(if i == 0 { 1.0 } else { 0.42 }), if i == 0 { Ease::Soft } else { Ease::Line }); }
        self.hum(t + 1.0, h.t - t - 1.0, "arm.on.mill.copy.stir", pot, 0.6, 1.0);
        self.s.to(&mut h, self.on(1, Vec3::new(0.16, 0.42, -0.42)), 0.9, Ease::Soft);
        self.s.fx(h.t - 0.6, 1.4, Fx::Oil, Spot::On(self.rig.arms[h.arm].tool, Vec3::NEG_Y * REACH), [0.0, -1.0, 0.0], 1.0);
        self.maker = h;
        self.guide.t = h.t;
        let swell = self.b("swell");
        let mut x = h.t - 0.8;
        for (k, v) in [(0.8f32, 0.9f32), (0.7, 1.9)] { x = self.s.go(swell, Dof::Size, x, self.secs(k), v - 1.0, Ease::Soft); }
        let t = self.s.go(seat, Dof::Y, x - 0.3, self.secs(1.4), -DEEP + 0.17, Ease::In);
        self.s.go(swell, Dof::Size, t - 0.2, 0.15, -1.0, Ease::Out);
        self.sound(t - 0.2, "arm.mill.copy.tear", pot, 0.8, 1.0);
        t
    }

    /// 4. Eyes. Pair after pair is held to the empty sockets, and she is asked which. Then they are pressed home; and from then on they look wherever she looks.
    fn looks(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("eyes");
        let (h0, h1) = (self.big[0] * 0.5, self.big[1] * 0.5);
        self.maker.t = self.maker.t.max(t);
        self.guide.t = self.guide.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, CUP);
        let two = eye_seat(self.kind, self.big[1], 1.0);
        // (where the tool has to be for what it holds to be in its place: the pair is a finger's breadth beyond the cup)
        let at = Vec3::new(0.0, two.y, two.z - 0.012 + 0.024);
        let into = Vec3::new(0.0, -0.10, 1.0);
        let x1 = self.turned(1) * Vec3::X;
        // ---- she has hers held open, so that one can compare
        let mut n = self.nurse;
        n.t = n.t.max(t);
        let which = d.below(2);
        let q = if which == 0 { -1.0 } else { 1.0 };
        let lid = Vec3::new(q * h0.x * 0.42, h0.y * 0.34, -h0.z);
        self.s.point(&n, self.way(0, Vec3::new(-q * 0.2, -0.8, 0.7)), 0.5);
        let e = self.secs(1.0);
        self.s.open(&n, 0.25, 0.3, Ease::Soft);
        self.s.to(&mut n, self.on(0, lid + Vec3::new(0.0, 0.05, -0.05)), e, Ease::Stalk);
        self.s.to(&mut n, self.on(0, lid + Vec3::new(0.0, 0.0, -0.008)), 0.2, Ease::Soft);
        let mut v = [None; 2];
        v[which] = Some(1.2);
        self.lids(n.t, 0.12, v);
        self.nurse = n;
        // the ball lies at the corner of her eye all the while
        let mut g = self.guide;
        let corner = self.front(-q * 0.80, 0.08);
        self.s.point(&g, self.way(0, Self::into(corner.n)), 0.5);
        self.s.to(&mut g, self.on(0, corner.p + corner.n * 0.10), e, Ease::Soft);
        self.s.to(&mut g, self.on(0, corner.p + corner.n * 0.006), 0.3, Ease::Soft);
        self.guide = g;
        self.last = corner;
        // ---- pair after pair
        let pairs = 1 + d.chance(0.5 + 0.4 * self.j.cruel) as usize + (self.j.cruel > 0.7) as usize;
        let mut list: Vec<usize> = (0..PAIRS).collect();
        d.shuffle(&mut list);
        self.sees(t + 0.3, self.on(1, Vec3::new(0.0, 0.0, -h1.z)));
        for (i, k) in list.into_iter().take(pairs).enumerate() {
            let offer = self.b(&format!("offer{k}"));
            let own = [self.b(&format!("eye{}", k * 2)), self.b(&format!("eye{}", k * 2 + 1))];
            let quick = 1.0 - 0.13 * i as f32;
            let lie = self.fetch_eyes(k, quick, &mut d);
            for b in own { self.s.go(b, Dof::Size, lie, 0.02, -1.0, Ease::Line); }
            self.s.go(offer, Dof::Size, lie, 0.02, 0.0, Ease::Line);
            self.to_sockets(at, into, x1, quick, 0.045);
            self.sound(self.maker.t, "arm.mill.copy.eye", self.on(1, at), 0.35, 1.0 + 0.1 * i as f32);
            // one, or two? Two, or three?
            if i == 0 { self.says(self.maker.t + 0.1, Voice::Staff, "which"); }
            let look = self.secs(d.range(0.5, 1.0) + 0.7 * self.j.cruel) * quick;
            let mut m = self.maker;
            self.s.wait(&mut m, look * 0.5);
            // it is turned a little to the light
            let was = self.s.now(self.seat[1], Dof::RY, m.t);
            self.s.go(self.seat[1], Dof::RY, m.t, look * 0.3, was + d.range(-7.0, 7.0), Ease::Soft);
            self.s.go(self.seat[1], Dof::RY, m.t + look * 0.35, look * 0.3, was, Ease::Soft);
            self.s.wait(&mut m, look * 0.7);
            if i == 1 { self.says(m.t - 0.3, Voice::Victim, "not_those"); }
            self.maker = m;
            // no: back with them
            let back = self.fetch_eyes(k, quick * 0.9, &mut d);
            self.s.go(offer, Dof::Size, back, 0.02, -1.0, Ease::Line);
            for b in own { self.s.go(b, Dof::Size, back, 0.02, 0.0, Ease::Line); }
        }
        // ---- the last pair is hers
        let odd = d.chance(0.03);
        let lie = self.fetch_eyes(PAIRS, 0.9, &mut d);
        let tool = self.rig.arms[self.maker.arm].tool;
        let r = Quat::from_rotation_x(90f32.to_radians());
        for i in 0..2u8 {
            let c = self.eye(i as usize);
            let to = Vec3::new(if i == 0 { -c.x.abs() } else { c.x.abs() }, -(REACH + 0.012), 0.0);
            self.s.lay(i + 1, lie, 0.16, Spot::On(tool, to - r * c), r, Ease::Soft, [0.0; 3]);
        }
        self.to_sockets(at, into, x1, 1.0, 0.10);
        let w = self.secs(0.4 + 0.5 * self.j.cruel);
        self.s.wait(&mut self.maker, w);
        if odd { self.s.deed(self.maker.t, Deed::Wrong(wrong::EYE)); }
        // ---- one goes in before the other, and looks about by itself
        let first = d.below(2) as u8;
        let mut m = self.maker;
        let push = Vec3::new(0.0, at.y, at.z - 0.024);
        let e = self.secs(0.55);
        self.s.to(&mut m, self.on(1, push), e, Ease::Oil);
        let seat = Spot::On(self.seat[1], Vec3::ZERO);
        let t1 = self.s.lay(first + 1, m.t - 0.06, 0.12, seat, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        self.sound(t1, "arm.mill.copy.eye", self.on(1, at), 0.7, 1.1);
        self.s.deed(t1, Deed::Fit(first + 1));
        let alone = self.secs(d.range(0.9, 2.4));
        let about = [Vec3::new(0.8, 0.3, -1.0), Vec3::new(-0.7, 0.6, -1.0), Vec3::new(0.2, -0.8, -1.0)];
        let mut x = t1 + 0.15;
        for k in 0..3 { let p = about[(k + first as usize) % 3]; self.s.eyes(1, x, Some(self.on(1, p))); x += alone / 3.0; }
        let twist = self.maker_roll(&m);
        self.s.roll(&m, twist + 9.0, 0.3, Ease::Soft);
        self.s.wait(&mut m, alone);
        self.s.roll(&m, twist, 0.2, Ease::Hit);
        let t2 = self.s.lay(2 - first, m.t, 0.14, seat, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        self.sound(t2, "arm.mill.copy.eye", self.on(1, at), 0.7, 0.95);
        self.s.deed(t2, Deed::Fit(2 - first));
        self.s.cue(t2, What::Dread(0.10));
        self.s.wait(&mut m, 0.25);
        let e = self.secs(0.7);
        self.s.to(&mut m, self.on(1, Vec3::new(0.12, 0.30, -0.46)), e, Ease::Soft);
        self.maker = m;
        self.last = Place { p: Vec3::new(0.12, 0.30, -0.46), n: Vec3::new(0.3, 0.6, -0.7).normalize() };
        // ---- they hang; and then the wire is on
        self.s.eyes(1, t2 + 0.1, Some(self.on(1, Vec3::new(0.0, -1.0, -0.45))));
        self.s.power(1, t2, 0.05, Some(0.35));
        let mut v = [None; 2];
        v[which] = Some(1.0);
        self.lids(t2 + 0.3, 0.2, v);
        let mut n = self.nurse;
        n.t = n.t.max(t2 + 0.2);
        self.s.home(&mut n, 1.0);
        self.nurse = n;
        let t = self.wires(1, t2 + 0.2);
        self.s.power(1, t, 0.06, Some(1.7));
        self.s.power(1, t + 0.1, 0.3, Some(1.0));
        self.s.eyes(1, t + 0.08, None);
        self.s.mirrors(1, t + 0.08, Some(0));
        self.sound(t, "arm.mill.copy.relay", self.on(1, Vec3::ZERO), 0.6, 1.4);
        // ---- she looks away. So do they. She tries that twice; and shuts them
        let across = self.on(1, Vec3::new(0.0, two.y, -h1.z));
        self.sees(t - 0.6, across);
        let e = self.secs(1.0);
        let mut x = t + e * 0.8;
        self.s.cue(x, What::Dread(0.12));
        let away = [Spot::at([1.4, 2.6, -2.6]), Spot::at([-0.6, 0.5, -2.4]), Spot::at([0.0, 2.9, 0.6])];
        let k = d.below(3);
        for i in 0..2 {
            self.sees(x, away[(k + i) % 3]);
            x += e * d.range(0.55, 0.85);
            self.sees(x, across);
            x += e * d.range(0.45, 0.75);
        }
        self.says(x - 0.4, Voice::Victim, "it_looks");
        for _ in 0..2 {
            self.lids(x, 0.08, [Some(0.0); 2]);
            x += e * d.range(0.35, 0.8);
            self.lids(x, 0.12, [Some(1.0); 2]);
            x += e * 0.5;
        }
        self.guide.t = self.guide.t.max(x - e);
        let h = [self.home(self.sew[0].arm), self.home(self.nurse.arm)];
        self.idles(0, h[0], x);
        self.idles(2, h[1], x);
        x
    }
    fn maker_roll(&self, h: &Hand) -> f32 {
        let mut p = self.rig.still();
        self.s.pose(&mut p, h.t);
        p.reach[h.arm].map_or(0.0, |r| r.roll)
    }
    /// The maker goes to where a pair of eyes lies on the drum, and has it (or has put it back). Says when.
    fn fetch_eyes(&mut self, pair: usize, quick: f32, d: &mut Dice) -> f32 {
        let t = self.maker.t;
        let came = self.brings(t, eye_deg(pair), self.secs(0.5));
        let drum = self.b("drum");
        let p = (eye_place(pair * 2) + eye_place(pair * 2 + 1)) * 0.5;
        let mut m = self.maker;
        let long = self.secs(0.78) * quick;
        self.beam(t, long, -0.10);
        self.s.point(&m, Way::DOWN, long * 0.8);
        let arc = [0.0, 0.10, 0.0];
        self.s.over(&mut m, Spot::On(drum, p + Vec3::Y * 0.10), long, Ease::Soft, arc);
        let a = eye_deg(pair).to_radians() - self.drum.to_radians();
        // (across: from the middle of the drum outward)
        self.lies_across(&m, t, long, Vec3::new(a.sin(), 0.0, -a.cos()));
        m.t = m.t.max(came);
        self.s.to(&mut m, Spot::On(drum, p + Vec3::Y * 0.024), self.secs(0.18) * quick, Ease::Hit);
        self.sound(m.t, "arm.mill.copy.unstick", Spot::On(drum, p), 0.35, d.range(0.95, 1.1));
        let t = m.t;
        self.s.wait(&mut m, 0.10);
        self.s.to(&mut m, Spot::On(drum, p + Vec3::Y * 0.16), self.secs(0.22) * quick, Ease::Out);
        self.maker = m;
        t
    }
    /// And to the sockets with what it holds, or before them by so much.
    fn to_sockets(&mut self, at: Vec3, into: Vec3, x: Vec3, quick: f32, off: f32) {
        let mut m = self.maker;
        let t = m.t;
        let long = self.secs(0.85) * quick;
        self.beam(t, long, 0.12);
        self.s.point(&m, self.way(1, into), long * 0.9);
        let arc = self.turned(1) * Vec3::new(0.0, 0.16, -0.24);
        self.s.over(&mut m, self.on(1, at + Vec3::new(0.0, 0.0, -off - 0.05)), long, Ease::Soft, arc.into());
        self.lies_across(&m, t, long, x);
        let e = self.secs(0.3) * quick;
        self.s.to(&mut m, self.on(1, at + Vec3::new(0.0, 0.0, -off)), e, Ease::Soft);
        self.maker = m;
    }
    /// One of the two ends of the wire is hooked into a nape (0 hers, 1 the other's). Says when it bites.
    fn wires(&mut self, w: usize, t: f32) -> f32 {
        let end = self.b(if w == 0 { "wire.end0" } else { "wire.end1" });
        let mut h = if w == 0 { self.nurse } else { self.sew[0] };
        h.t = h.t.max(t);
        let lies = Spot::On(end, Vec3::new(0.0, 0.0, 0.0));
        self.s.point(&h, Way::With(0, Vec3::new(0.0, -0.8, -0.3)), 0.4);
        self.s.open(&h, 0.8, 0.25, Ease::Out);
        let e = self.secs(0.8);
        self.s.to(&mut h, lies.off([0.0, 0.06, 0.02]), e, Ease::Snap);
        self.s.to(&mut h, lies, 0.18, Ease::Soft);
        self.s.open(&h, 0.05, 0.12, Ease::Hit);
        self.s.wait(&mut h, 0.14);
        self.sound(h.t, "arm.mill.clamp", lies, 0.3, 1.5);
        // to the nape: where that is in the room by then
        let deep = self.big[w].z * 0.5;
        let port = Spot::On(self.seat[w], Vec3::new(0.0, 0.10, deep.max(0.17) + 0.02));
        let to = self.place(h.t + 1.5, port) - self.place(0.0, Spot::On(end, Vec3::ZERO));
        let near = to + self.turned(w) * Vec3::new(0.0, 0.05, 0.12);
        let t0 = h.t;
        let long = self.secs(0.95);
        for (dof, v) in [(Dof::X, near.x), (Dof::Y, near.y), (Dof::Z, near.z)] { self.s.go(end, dof, t0, long, v, Ease::Soft); }
        let face = (self.table + if w == 0 { TURNED } else { -TURNED } + self.yaw[w] + 360.0) % 360.0;
        self.s.go(end, Dof::RY, t0, long, if face > 180.0 { face - 360.0 } else { face }, Ease::Soft);
        self.s.point(&h, self.way(w, Vec3::new(0.0, -0.75, -0.6)), long);
        self.s.wait(&mut h, long + 0.05);
        let t1 = h.t;
        for (dof, v) in [(Dof::X, to.x), (Dof::Y, to.y), (Dof::Z, to.z)] { self.s.go(end, dof, t1, 0.12, v, Ease::Hit); }
        let t = t1 + 0.12;
        self.sound(t, "arm.mill.head.port", port, 0.6, if w == 0 { 0.9 } else { 1.2 });
        self.s.fx(t, 0.12, Fx::Crackle, port, [0.0, 0.0, 1.0], 0.5);
        self.s.wait(&mut h, 0.2);
        self.s.open(&h, 0.8, 0.2, Ease::Out);
        self.s.to(&mut h, lies.off([0.0, 0.10, 0.08]), 0.4, Ease::Soft);
        self.s.home(&mut h, 0.9);
        if w == 0 { self.nurse = h; } else { self.sew[0] = h; }
        t
    }

    /// 5. The shell: back, crown, cheeks, jaw. While each is laid on, the ball lies where it will be on her, and she feels that it is cold.
    fn shelled(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("shell");
        let mut order = [3usize, 4, 5, 6, 7];
        if d.chance(0.5) { order.swap(2, 3); }
        if d.chance(0.35) { order.swap(0, 1); }
        if d.chance(0.35) { let j = order[4]; order.rotate_right(1); order[0] = j; order[1..].sort(); }
        let grinds = if d.chance(0.25) { d.below(5) } else { 9 };
        self.maker.t = self.maker.t.max(t);
        self.guide.t = self.guide.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, CUP);
        let drum = self.b("drum");
        let steam = Spot::On(drum, on_tray(0, piece_deg(order[0])));
        self.s.fx(t, 1.0, Fx::Steam, steam, [0.0, 1.0, 0.0], 0.45);
        self.sound(t, "arm.mill.vent", steam, 0.35, 1.4);
        for (i, piece) in order.into_iter().enumerate() {
            let quick = 1.0 - 0.06 * i as f32;
            self.lays_on(piece, quick, i == grinds, &mut d);
            // two hands see to the bolts meanwhile, and are gone before the next one comes
            let n = if i == 4 { 2 } else { 1 };
            self.bolts(piece, n, &mut d);
            if i == 1 { self.says(self.guide.t, Voice::Victim, "cold"); }
        }
        let t = self.maker.t.max(self.sew[0].t).max(self.sew[1].t);
        for i in 0..2 { let mut h = self.sew[i]; self.s.home(&mut h, 0.8); self.sew[i] = h; }
        t.max(self.maker.t) + self.secs(0.2)
    }
    /// One piece of it: off the drum, through the air, to where it belongs.
    fn lays_on(&mut self, piece: usize, quick: f32, grinds: bool, d: &mut Dice) {
        let n = Self::out_of(piece);
        let c = self.grip(piece);
        let place = Place { p: c - self.middle(1), n };
        let thing = piece as u8;
        let held = Spot::Thing(thing, c);
        // ---- the ball sets out for the same place on her
        let hers = match piece { 3 => self.behind(0.0, 0.0), 4 => self.over(0.0, 0.0), 5 => self.side(-1.0, 0.0, 0.0), 6 => self.side(1.0, 0.0, 0.0), 7 => self.front(0.0, -0.80), _ => self.front(0.0, 0.0) };
        let t = self.maker.t;
        let came = self.brings(t, piece_deg(piece), self.secs(0.55) * quick);
        // ---- down to it, and it lifts it off
        let mut m = self.maker;
        let long = self.secs(0.72) * quick;
        self.beam(t, long, -0.08);
        self.s.point(&m, Way::DOWN, long * 0.8);
        self.s.over(&mut m, held.off([0.0; 3]), long, Ease::Soft, [0.0, 0.16, 0.0]);
        m.t = m.t.max(came);
        self.s.wait(&mut m, 0.12);
        self.sound(m.t - 0.1, "arm.mill.copy.unstick", held, 0.4, 0.9);
        let t0 = m.t;
        let drum = self.b("drum");
        let up = self.secs(0.32) * quick;
        let lie = Self::lying(piece);
        let on_drum = on_tray(0, piece_deg(piece)) + Vec3::Y * 0.02 - lie * c;
        self.s.lay(thing, t0, up, Spot::On(drum, on_drum + Vec3::Y * 0.20), lie, Ease::Out, [0.0; 3]);
        self.s.fx(t0, 0.5, Fx::Steam, Spot::On(drum, on_tray(0, piece_deg(piece))), [0.0, 1.0, 0.0], 0.30);
        // ---- through the air, over the head it is for, and before the place
        let fly = self.secs(0.95) * quick;
        self.beam(t0 + up, fly, 0.06);
        let seat = self.seat[1];
        let off = 0.17;
        let tilt = Quat::from_axis_angle(d.range(-1.0, 1.0) * Vec3::X + d.range(-1.0, 1.0) * Vec3::Y, d.range(0.10, 0.28));
        let before = Spot::On(seat, c + n * off - tilt * c);
        let arc = [0.0, if piece == 4 { 0.10 } else { 0.30 }, if n.z < -0.5 { -0.30 } else { 0.0 }];
        let t1 = self.s.lay(thing, t0 + up, fly, before, tilt, Ease::Soft, arc);
        self.s.point(&Hand { t: t0 + up, ..m }, self.way(1, Self::into(n)), fly);
        m.t = t1;
        // (the ball is there at the same moment, and not before)
        let mut g = self.guide;
        g.t = g.t.max(t1 - fly * 0.9);
        self.guide = g;
        self.maker = m;
        self.guide_to(hers, 0.10, (t1 - g.t).max(0.3));
        let w = self.secs(d.range(0.10, 0.35) + 0.25 * self.j.cruel);
        self.s.wait(&mut self.maker, w);
        let home = Spot::On(seat, Vec3::ZERO);
        let mut t2 = self.maker.t;
        if grinds {
            // ---- it does not fit. It is taken off again, and something is ground away from it before her eyes
            t2 = self.s.lay(thing, t2, 0.4, Spot::On(seat, n * 0.022 + Vec3::Y * 0.006), Quat::from_axis_angle(n.any_orthonormal_vector(), 0.05), Ease::Soft, [0.0; 3]);
            self.sound(t2, "arm.mill.tap", self.on(1, place.p), 0.6, 1.3);
            self.sound(t2 + 0.25, "arm.mill.tap", self.on(1, place.p), 0.6, 1.2);
            t2 = self.s.lay(thing, t2 + 0.35, 0.45, Spot::On(seat, n * 0.20 + Vec3::Y * 0.05), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            let mut h = self.sew[1];
            h.t = h.t.max(t2 - 0.9);
            let rim = Spot::Thing(thing, c + n.any_orthonormal_vector() * 0.11 + n * 0.01);
            self.s.point(&h, Way::To(rim), 0.3);
            self.s.to(&mut h, rim, 0.6, Ease::Snap);
            let long = self.secs(1.2);
            self.s.shake(&h, long, 0.012, 13.0);
            self.s.fx(h.t, long, Fx::Sparks, rim, [0.3, 0.5, -0.8], 0.9);
            self.hum(h.t, long, "arm.on.mill.bite", rim, 0.5, 1.6);
            self.s.wait(&mut h, long);
            self.says(h.t - 0.6, Voice::Staff, "grinds");
            self.sew[1] = h;
            t2 = h.t + 0.15;
            self.maker.t = t2;
        }
        // ---- home: on the beat, with all it has
        let press = self.secs(0.42) * quick;
        t2 = t2.max(self.guide.t - press);
        let t3 = Self::beat(t2 + press * 0.7).max(t2 + press * 0.6);
        let t3 = if t3 - t2 > press * 1.8 { t2 + press } else { t3 };
        self.s.lay(thing, t2, t3 - t2, home, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        self.guide.t = self.guide.t.max(t3 - 0.22);
        self.guide_to(hers, 0.0, 0.22);
        self.sound(t3, "arm.mill.copy.plate", self.on(1, place.p), 0.75, 1.15 - 0.07 * piece as f32);
        self.s.cue(t3, What::Jolt(0.03));
        self.s.deed(t3, Deed::Fit(thing));
        self.s.fx(t3, 0.25, Fx::Steam, self.on(1, place.p), n.into(), 0.25);
        // she feels it where it is not
        if self.on { self.s.perch(0, t3, 0.07, Spot::On(self.seat[0], -n * 0.006), Quat::IDENTITY, Ease::Out); self.s.perch(0, t3 + 0.1, 0.35, Spot::On(self.seat[0], Vec3::ZERO), Quat::IDENTITY, Ease::Soft); if d.chance(0.6) { self.blinks(t3, 0.12); } }
        self.maker.t = t3;
        let w = self.secs(0.35) * quick;
        self.s.wait(&mut self.maker, w);
        self.s.wait(&mut self.guide, w * 1.4);
        // ---- and lets go
        let mut m = self.maker;
        let e = self.secs(0.3) * quick;
        self.s.to(&mut m, self.on(1, place.p + n * 0.20 + Vec3::Y * 0.06), e, Ease::Out);
        self.maker = m;
        self.last = hers;
    }
    /// Only the one that feels goes to a place on her.
    fn guide_to(&mut self, at: Place, off: f32, long: f32) {
        let mut g = self.guide;
        let turn = self.last.n.angle_between(at.n);
        let e = if off < 0.02 { Ease::Soft } else { Ease::Stalk };
        self.s.point(&g, self.way(0, Self::into(at.n)), long * 0.8);
        let to = self.on(0, at.p + at.n * (off + 0.006));
        if turn > 1.9 { self.s.to(&mut g, self.on(0, Vec3::new(0.0, self.big[0].y * 0.5 + 0.22, 0.0)), long * 0.5, Ease::Soft); self.s.to(&mut g, to, long * 0.5, e); }
        else { let out = self.turned(0) * ((self.last.n + at.n).normalize_or(at.n) * (0.03 + 0.12 * (turn / 1.6).powi(2))); self.s.over(&mut g, to, long, e, out.into()); }
        self.last = at;
        self.guide = g;
    }
    /// Bolts at the rim of a piece, by whichever of the two is on that side.
    fn bolts(&mut self, piece: usize, n: usize, d: &mut Dice) {
        let h = self.big[1] * 0.5;
        let t = self.maker.t;
        for i in 0..2 {
            let q = if i == 0 { 1.0f32 } else { -1.0 };
            let (p, way) = match piece {
                3 => (Vec3::new(q * h.x * 0.8, 0.02, h.z * 0.62), Vec3::new(q, 0.1, 0.7)),
                4 => (Vec3::new(q * h.x * 0.92, h.y * 0.62, 0.02), Vec3::new(q, 0.6, 0.0)),
                5 | 6 => { if (piece == 6) != (i == 0) { continue; } (Vec3::new(q * h.x, h.y * 0.30, h.z * 0.2), Vec3::new(q, 0.1, 0.2)) }
                _ => (Vec3::new(q * h.x * 0.9, -h.y * 0.62, -h.z * 0.2), Vec3::new(q, -0.2, -0.2)),
            };
            let mut a = self.sew[i];
            a.t = a.t.max(t - self.secs(0.55) + 0.1 * i as f32);
            let way = way.normalize();
            self.s.point(&a, self.way(1, -way), 0.3);
            self.s.open(&a, 0.25, 0.2, Ease::Soft);
            for k in 0..n {
                let p = p + Vec3::new(0.0, -0.10 * k as f32, -0.05 * k as f32);
                let e = self.secs(d.range(0.34, 0.5));
                self.s.to(&mut a, self.on(1, p + way * 0.06), e, Ease::Snap);
                self.s.to(&mut a, self.on(1, p + way * 0.004), 0.10, Ease::Hit);
                let turn = self.secs(d.range(0.26, 0.40));
                self.s.roll(&a, d.range(120.0, 220.0) * if k & 1 == 0 { 1.0 } else { -1.0 }, turn, Ease::Oil);
                self.hum(a.t, turn, "arm.on.mill.key", self.on(1, p), 0.25, 1.5);
                self.s.wait(&mut a, turn);
                self.sound(a.t, "arm.mill.copy.bolt", self.on(1, p), 0.4, d.range(0.95, 1.1));
                if d.chance(0.07) { self.s.fx(a.t, 0.10, Fx::Shards, self.on(1, p), (way + Vec3::NEG_Y * 0.4).into(), 0.3); self.sound(a.t + 0.5, "arm.mill.bolt", Spot::at([-X, 0.3, Z]), 0.35, 1.3); }
                self.s.to(&mut a, self.on(1, p + way * 0.07), 0.14, Ease::Out);
            }
            self.s.to(&mut a, self.on(1, Vec3::new(q * (h.x + 0.24), h.y + 0.14, 0.24)), 0.4, Ease::Soft);
            self.sew[i] = a;
        }
    }

    /// 6. A word is held up. She says it; and something behind those teeth says it after her, wrong. A screw is turned; again; and then it is her voice, out of there, and there is no face on it.
    fn speaks(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("word");
        let word = d.below(WORDS.len());
        let card = self.b(&format!("card{word}"));
        // ---- a card, out of the box
        let mut n = self.nurse;
        n.t = n.t.max(t - self.secs(0.6));
        let cards = self.rig.at("cards");
        self.s.point(&n, Way::DOWN, 0.5);
        self.s.open(&n, 0.5, 0.3, Ease::Soft);
        let e = self.secs(0.75);
        self.s.to(&mut n, cards.off([0.0, 0.10, 0.0]), e, Ease::Snap);
        self.s.to(&mut n, cards, 0.2, Ease::Soft);
        self.s.open(&n, 0.04, 0.12, Ease::Hit);
        self.s.wait(&mut n, 0.14);
        self.s.go(card, Dof::Size, n.t, 0.02, 0.0, Ease::Line);
        self.sound(n.t, "arm.mill.copy.leaf", cards, 0.35, 1.0);
        let t0 = n.t;
        // (at arm's length before her eyes, and square to them)
        let e = self.secs(1.1);
        let hold = self.on(0, Vec3::new(0.02, 0.07, -self.big[0].z * 0.5 - 0.34));
        self.s.over(&mut n, hold, e, Ease::Soft, [-0.2, 0.18, -0.12]);
        let x = self.turned(0) * Vec3::X;
        self.lies_across(&n, t0, e, x);
        self.sees(n.t - 0.4, hold.off([0.0, -0.05, 0.0]));
        self.nurse = n;
        // ---- one of the two that sew is at the reed, between the teeth
        let h = self.big[1] * 0.5;
        let reed = Vec3::new(0.0, -h.y * 0.60, -h.z + 0.045);
        let mut a = self.sew[0];
        a.t = a.t.max(t);
        self.s.point(&a, self.way(1, Vec3::new(-0.45, -0.35, 1.0)), 0.5);
        self.s.open(&a, 0.05, 0.3, Ease::Soft);
        let e = self.secs(0.9);
        self.s.to(&mut a, self.on(1, reed + Vec3::new(0.10, 0.06, -0.16)), e, Ease::Snap);
        self.s.to(&mut a, self.on(1, reed), self.secs(0.35), Ease::Stalk);
        self.sew[0] = a;
        // the brush gets ready; the lens looks into its mouth
        self.maker.t = self.maker.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, LENS);
        let mut m = self.maker;
        self.s.point(&m, Way::To(self.on(1, reed)), 0.5);
        self.s.to(&mut m, self.on(1, Vec3::new(-0.16, 0.06, -h.z - 0.24)), self.secs(0.9), Ease::Soft);
        self.lamp("lens", mt + 0.3, 0.3, 0.5);
        self.maker = m;
        // ---- she says it; and it says it
        let tries = d.int(2, 3) + d.chance(0.3 + 0.3 * self.j.cruel) as i32;
        let mut t = self.nurse.t.max(self.sew[0].t) + self.secs(0.35);
        let mut pitch = d.range(0.55, 0.72);
        let from = d.sign();
        let (first, mut seen) = (t, vec![]);
        for i in 0..tries {
            let right = i + 1 == tries;
            let said = t;
            self.says(t, Voice::Victim, WORD[word]);
            self.mouths(0, t, 0.55, d.int(2, 4) as usize, 0.7 - 0.15 * i as f32);
            let mut r = t + self.secs(d.range(0.70, 0.95));
            if right { pitch = 1.0 }
            self.sees(t + 0.4, self.on(1, Vec3::new(0.0, -h.y * 0.5, -h.z)));
            self.sound(r, "arm.mill.copy.reed", self.on(1, reed), 0.6, if from > 0.0 { pitch } else { 2.0 - pitch });
            self.s.lips(1, r, 0.05, Some(0.5));
            self.s.lips(1, r + 0.5, 0.05, Some(0.0));
            self.says(r, Voice::Second, if right { WORD[word] } else { "word.wrong" });
            self.s.go(self.seat[1], Dof::RX, r, 0.12, 1.4, Ease::Out);
            self.s.go(self.seat[1], Dof::RX, r + 0.3, 0.3, 0.0, Ease::Soft);
            let its = r;
            r += self.secs(0.65);
            if right { self.s.cue(r - 0.4, What::Dread(0.15)); seen.push((said, its, 3, r + self.secs(0.55))); t = r + self.secs(0.35); break; }
            // ---- a screw
            let mut a = self.sew[0];
            a.t = a.t.max(r);
            let turn = self.secs(d.range(0.35, 0.6));
            let was = self.maker_roll(&a);
            self.s.roll(&a, was + from * d.range(60.0, 150.0), turn, Ease::Notch(3));
            self.hum(a.t, turn, "arm.on.mill.copy.screw", self.on(1, reed), 0.3, 1.0 + 0.2 * i as f32);
            self.s.wait(&mut a, turn);
            self.sew[0] = a;
            pitch += (1.0 - pitch) * d.range(0.4, 0.7);
            t = a.t + self.secs(0.2);
            seen.push((said, its, if i == 0 { 1 } else { 2 }, t - 0.08));
            self.sees(t - 0.2, hold.off([0.0, -0.05, 0.0]));
        }
        // ---- in the glass there is only the mouth, and what comes out of it: hers to her side, the other's to the other; and at last the one is the other in a mirror
        let mut v = self.s.dice.fork("tones");
        self.only_the_mouth(first - 0.4, t + self.secs(0.5));
        for (said, its, n, gone) in seen {
            self.tone(0, said, 0.5, gone - said, &mut v);
            self.tone(n, its, 0.45, gone - its, &mut v);
        }
        self.says(t + 0.1, Voice::Staff, "that_is_it");
        // ---- the card goes back where it was
        let mut n = self.nurse;
        n.t = n.t.max(t);
        let t0 = n.t;
        let e = self.secs(0.8);
        self.s.over(&mut n, cards.off([0.0, 0.08, 0.0]), e, Ease::Soft, [0.0, 0.15, 0.0]);
        self.s.roll(&Hand { t: t0, ..n }, 0.0, e, Ease::Soft);
        self.s.to(&mut n, cards, 0.2, Ease::Soft);
        self.s.go(card, Dof::Size, n.t, 0.02, -1.0, Ease::Line);
        self.s.home(&mut n, 0.9);
        self.nurse = n;
        let mut a = self.sew[0];
        a.t = a.t.max(t);
        self.s.to(&mut a, self.on(1, reed + Vec3::new(0.10, 0.08, -0.16)), 0.3, Ease::Out);
        self.sew[0] = a;
        self.lamp("lens", t + 0.3, 0.4, 0.05);
        t + self.secs(0.35)
    }
    /// Lips move, as with so many syllables.
    fn mouths(&mut self, who: u8, t: f32, long: f32, n: usize, wide: f32) {
        if who == 0 && !self.on { return; }
        let one = long / n.max(1) as f32;
        for i in 0..n { self.s.lips(who, t + one * i as f32, one * 0.35, Some(wide * (0.7 + 0.3 * ((i * 7 + 3) % 5) as f32 / 4.0))); self.s.lips(who, t + one * (i as f32 + 0.55), one * 0.35, Some(0.08)); }
        self.s.lips(who, t + long, 0.08, Some(0.0));
    }

    /// 7. Hair, bunch by bunch, quicker and quicker. The ball goes along her own parting meanwhile.
    fn haired(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("hair");
        if !matches!(self.kind, 1 | 2) { return self.stencilled(t); }
        let h = self.big[1];
        // back first, then the sides by turns, the fringe last; which side begins is thrown
        let flip = d.chance(0.5);
        let mut order: Vec<usize> = (0..14).collect();
        if flip { for i in (1..13).step_by(2) { order.swap(i, i + 1); } }
        let spool = self.b(&format!("spool{}", d.below(5)));
        let out = if d.chance(0.45 + 0.3 * self.j.cruel) { d.int(3, 9) as usize } else { 99 };
        for a in &mut self.sew { a.t = a.t.max(t); }
        let mut speed = 0.0f32;
        let seat = self.seat[1];
        // (it has another kind of patience for whoever watches)
        let wakes = d.chance(0.04);
        let t0 = t;
        for (i, k) in order.into_iter().enumerate() {
            let (r, e) = (root(k, h), tip(k, h));
            // whichever is on that side; in the middle by turns
            let w = if r.x > 0.02 { 0 } else if r.x < -0.02 { 1 } else { i & 1 };
            let long = self.secs((1.55 - 0.085 * i as f32).max(0.42));
            let mut a = self.sew[w];
            let way = Vec3::new(r.x * 2.0, 0.4, r.z * 1.6).normalize_or(Vec3::Y);
            // (they do not wait for one another, they only keep out of each other's way)
            let free = self.sew[1 - w].t - long * 0.72;
            a.t = a.t.max(free);
            self.s.point(&a, self.way(1, -way * 0.8 - Vec3::Y * 0.4), long * 0.3);
            self.s.open(&a, 0.5, 0.1, Ease::Out);
            self.s.to(&mut a, self.on(1, r + way * 0.07), long * 0.34, Ease::Snap);
            self.s.to(&mut a, self.on(1, r + way * 0.008), long * 0.10, Ease::Hit);
            self.s.open(&a, 0.05, 0.08, Ease::Hit);
            self.sound(a.t, "arm.mill.copy.needle", self.on(1, r), 0.35, 1.0 + 0.04 * i as f32);
            let from = a.t;
            // it is drawn out of the skull, and off the spool
            let draw = long * 0.46;
            let thing = 9 + k as u8;
            self.grows(thing, from, draw, Ease::Out);
            let bend = self.turned(1) * (Vec3::new(r.x, 0.0, r.z).normalize_or(Vec3::Z) * 0.10);
            self.s.over(&mut a, self.on(1, e + way * 0.03), draw, Ease::Out, bend.into());
            self.s.deed(a.t, Deed::Fit(thing));
            let turns = 0.7 / long;
            if (turns - speed).abs() > 0.05 { self.s.spin(spool, Vec3::Z, from, 0.2, turns); speed = turns; }
            self.hum(from, draw, "arm.on.mill.copy.winder", Spot::On(spool, Vec3::ZERO), 0.25, 0.8 + 0.06 * i as f32);
            if i == out {
                // ---- no. Out with it, and once more
                self.s.wait(&mut a, self.secs(0.35));
                let t = a.t;
                self.s.to(&mut a, self.on(1, r + way * 0.03), 0.3, Ease::Soft);
                self.s.lay(thing, a.t, 0.16, Spot::On(seat, self.middle(1) + r), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
                self.s.size(thing, a.t, 0.16, 0.0, Ease::Hit);
                self.s.go(seat, Dof::RX, a.t, 0.10, -5.0, Ease::Out);
                self.s.go(seat, Dof::RX, a.t + 0.14, 0.35, 0.0, Ease::Soft);
                self.sound(a.t, "arm.mill.copy.root", self.on(1, r), 0.6, 1.0);
                // (and it is she who cries out)
                self.hurts(a.t, 0.10);
                self.blinks(a.t + 0.05, 0.25);
                self.says(a.t + 0.3, Voice::Victim, "hair");
                self.s.wait(&mut a, self.secs(0.4));
                let q = a.t;
                self.grows(thing, q, 0.5, Ease::Out);
                self.s.over(&mut a, self.on(1, e + way * 0.03), 0.5, Ease::Out, bend.into());
                let _ = t;
            }
            self.sew[w] = a;
            // she goes with her eyes wherever the hands are
            if i % 3 == 0 { let at = self.on(1, r); self.sees(from - 0.2, at); }
        }
        let t = self.sew[0].t.max(self.sew[1].t);
        self.s.spin(spool, Vec3::Z, t - 0.2, 0.7, 0.0);
        // ---- meanwhile, on her: the parting, and down both sides, again and again
        let mut x = self.guide.t.max(t0 + 0.2);
        self.guide.t = x;
        let mut k = 0;
        while x < t - self.secs(1.6) {
            let q = if k & 1 == 0 { 1.0 } else { -1.0 };
            let long = self.secs(d.range(0.8, 1.2));
            let (a, b) = match k % 3 { 0 => (self.over(0.0, -0.7), self.over(0.0, 0.5)), 1 => (self.side(q, 0.7, -0.3), self.side(q, -0.7, -0.2)), _ => (self.side(q, 0.7, 0.4), self.side(q, -0.7, 0.45)) };
            self.guide_to(a, 0.0, long * 0.6);
            self.guide_to(b, 0.0, long);
            self.hum(self.guide.t - long, long, "arm.on.mill.copy.pen", self.on(0, b.p), 0.12, 1.2);
            x = self.guide.t;
            k += 1;
        }
        // ---- it is combed, once
        self.maker.t = self.maker.t.max(t - self.secs(1.6));
        let mt = self.maker.t;
        self.turret(mt, BRUSH);
        let mut m = self.maker;
        let q = d.sign();
        let half = h * 0.5;
        self.s.point(&m, self.way(1, Vec3::new(-q * 0.5, -1.0, 0.3)), 0.6);
        let e = self.secs(0.9);
        self.s.to(&mut m, self.on(1, Vec3::new(q * 0.05, half.y + 0.09, -half.z * 0.5)), e, Ease::Soft);
        let down = [Vec3::new(q * (half.x + 0.05), half.y * 0.5, -0.02), Vec3::new(q * (half.x + 0.09), -half.y * 0.7, 0.02)];
        self.s.point(&m, self.way(1, Vec3::new(-q, -0.5, 0.0)), 0.5);
        self.s.to(&mut m, self.on(1, down[0]), self.secs(0.6), Ease::Soft);
        self.sound(m.t, "arm.mill.copy.comb", self.on(1, down[0]), 0.4, 1.0);
        if d.chance(0.5) {
            // it catches
            let mid = down[0].lerp(down[1], 0.45);
            self.s.to(&mut m, self.on(1, mid), 0.25, Ease::Oil);
            self.s.go(seat, Dof::RZ, m.t - 0.1, 0.12, q * -4.0, Ease::Hit);
            self.s.go(seat, Dof::RZ, m.t + 0.25, 0.3, 0.0, Ease::Soft);
            self.sound(m.t, "arm.mill.slip", self.on(1, mid), 0.3, 1.5);
            self.s.wait(&mut m, 0.2);
        }
        self.s.to(&mut m, self.on(1, down[1]), self.secs(0.55), Ease::Oil);
        self.maker = m;
        if wakes { self.wakes_too_soon(t0 + (t - t0) * 0.55); }
        for i in 0..2 { let mut a = self.sew[i]; a.t = a.t.max(t); self.s.home(&mut a, 0.9); self.sew[i] = a; }
        let n = self.home(self.nurse.arm);
        self.idles(2, n, t);
        self.maker.t.max(self.guide.t - 0.6)
    }
    /// A bunch grows out of its root: it is drawn from there as it gets larger, so that the root stays where it is.
    fn grows(&mut self, thing: u8, t: f32, long: f32, e: Ease) {
        self.s.lay(thing, t, long, Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY, e, [0.0; 3]);
        self.s.size(thing, t, long, 1.0, e);
    }
    /// It opens its eyes before anybody has asked it to: they are its own for a while, and it sees its hair being put on.
    fn wakes_too_soon(&mut self, t: f32) {
        self.s.mirrors(1, t, None);
        self.s.lid(1, 0, t, 0.02, Some(0.0));
        self.s.lid(1, 1, t, 0.02, Some(0.0));
        self.s.lid(1, 0, t + 0.3, 0.12, Some(1.2));
        self.s.lid(1, 1, t + 0.45, 0.12, Some(1.2));
        self.s.eyes(1, t + 0.5, Some(self.on(1, Vec3::new(0.8, 0.5, -0.8))));
        self.s.eyes(1, t + 1.5, Some(self.on(1, Vec3::new(-0.8, 0.3, -0.8))));
        self.s.eyes(1, t + 2.6, Some(self.on(0, Vec3::ZERO)));
        self.s.deed(t + 0.4, Deed::Wrong(wrong::SOON));
        self.s.cue(t + 0.5, What::Dread(0.25));
        self.says(t + 1.2, Voice::Victim, "too_soon");
        self.says(t + 2.4, Voice::Staff, "too_soon");
        self.s.lid(1, 0, t + 5.4, 0.4, None);
        self.s.lid(1, 1, t + 5.4, 0.4, None);
        self.s.eyes(1, t + 5.6, None);
        self.s.mirrors(1, t + 5.8, Some(0));
    }
    /// The same beat for whoever has no hair: stripes and a number, through a stencil that two hold and one goes over.
    fn stencilled(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("stencil");
        let h = self.big[1] * 0.5;
        self.maker.t = self.maker.t.max(t);
        self.guide.t = self.guide.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, BRUSH);
        let mut sides = [0usize, 1, 2];
        d.shuffle(&mut sides);
        for (i, k) in sides.into_iter().enumerate() {
            let (c, n, x) = match k { 0 => (Vec3::new(h.x, 0.02, 0.0), Vec3::X, Vec3::Z), 1 => (Vec3::new(0.0, 0.02, h.z), Vec3::Z, Vec3::X), _ => (Vec3::new(-h.x, 0.02, 0.0), Vec3::NEG_X, Vec3::Z) };
            let t0 = self.maker.t;
            for w in 0..2 {
                let q = if w == 0 { 1.0f32 } else { -1.0 };
                let mut a = self.sew[w];
                a.t = a.t.max(t0 - 0.3);
                let p = c + x * q * h.z * 0.7 + n * 0.02 + Vec3::Y * 0.10;
                self.s.point(&a, self.way(1, -n - Vec3::Y * 0.6), 0.4);
                self.s.to(&mut a, self.on(1, p + n * 0.08), self.secs(0.6), Ease::Snap);
                self.s.to(&mut a, self.on(1, p), 0.2, Ease::Hit);
                self.sew[w] = a;
            }
            let mut m = self.maker;
            m.t = m.t.max(self.sew[0].t.max(self.sew[1].t) - self.secs(0.5));
            self.s.point(&m, self.way(1, Self::into(n)), 0.4);
            self.s.to(&mut m, self.on(1, c + n * 0.09 - x * h.z * 0.6), self.secs(0.7), Ease::Soft);
            self.maker = m;
            let hers = match k { 0 => self.side(1.0, 0.1, 0.0), 1 => self.behind(0.0, 0.1), _ => self.side(-1.0, 0.1, 0.0) };
            self.guide_to(hers, 0.0, self.secs(0.8));
            // to and fro, three times, each lower than the last
            let mut m = self.maker;
            m.t = m.t.max(self.guide.t);
            for z in 0..4 {
                let q = if z & 1 == 0 { 1.0 } else { -1.0 };
                let long = self.secs(d.range(0.34, 0.5));
                self.s.fx(m.t, long, Fx::Dust, self.on(1, c + n * 0.05 + x * q * 0.02 - Vec3::Y * (0.04 * z as f32 - 0.04)), (-n).into(), 0.30);
                self.hum(m.t, long, "arm.on.mill.copy.lampgas", self.on(1, c), 0.3, 1.0 + 0.08 * z as f32);
                self.s.to(&mut m, self.on(1, c + n * 0.055 + x * q * h.z * 0.6 - Vec3::Y * (0.045 * z as f32 - 0.05)), long, Ease::Soft);
            }
            self.maker = m;
            for g in (9..23).filter(|g| (g - 9) % 3 == i) { self.s.lay(g as u8, m.t - 0.4, 0.05, Spot::On(self.seat[1], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]); self.s.size(g as u8, m.t - 0.4, 0.05, 1.0, Ease::Line); self.s.deed(m.t, Deed::Fit(g as u8)); }
            for w in 0..2 { let mut a = self.sew[w]; a.t = a.t.max(m.t); self.s.to(&mut a, self.on(1, c + x * (if w == 0 { 1.0 } else { -1.0 }) * h.z * 0.7 + n * 0.16 + Vec3::Y * 0.14), 0.4, Ease::Soft); self.sew[w] = a; }
            self.s.wait(&mut self.guide, 0.2);
        }
        let t = self.maker.t;
        for i in 0..2 { let mut a = self.sew[i]; self.s.home(&mut a, 0.9); self.sew[i] = a; }
        t + self.secs(0.4)
    }

    /// 8. The plate with the face goes on, blank, like a lid. Then it is painted: ground, cheeks, lids, brows; and the mouth last. It gets the one she has just now.
    fn painted(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("paint");
        self.maker.t = self.maker.t.max(t);
        self.guide.t = self.guide.t.max(t);
        let mt = self.maker.t;
        self.turret(mt, CUP);
        // (they look out at her for the last time, from between the teeth and the hair)
        self.sees(t, self.on(1, Vec3::new(0.0, 0.0, -self.big[1].z * 0.5)));
        self.lays_on(8, 1.0, false, &mut d);
        let mt = self.maker.t;
        self.turret(mt, BRUSH);
        let face = |w: &Work, u: f32, v: f32| w.front(u, v);
        let whole = matches!(self.kind, 1 | 2);
        // ---- ground: broad strokes, from the brow down
        self.wets(self.maker.t, 0);
        let coat = |i: usize| (COATS + i) as u8;
        let mut q = d.sign();
        let rows = [0.62f32, 0.22, -0.18, -0.58];
        let from = self.guide.t.max(self.maker.t);
        self.guide.t = from;
        self.maker.t = from;
        for (i, v) in rows.into_iter().enumerate() {
            let long = self.secs(0.42) * d.range(0.85, 1.2);
            let a = face(self, -0.72 * q, v);
            self.both(a, 0.0, if i == 0 { self.secs(0.6) } else { 0.20 }, Ease::Soft);
            let t0 = self.maker.t;
            self.s.size(coat(0), t0, long, (i + 1) as f32 / 4.0, Ease::Line);
            let b = face(self, 0.72 * q, v - 0.06);
            self.both(b, 0.0, long, Ease::Oil);
            self.sound(t0, "arm.mill.copy.brush", self.on(1, a.p), 0.3, 0.9 + 0.05 * i as f32);
            q = -q;
        }
        self.s.deed(self.maker.t, Deed::Fit(coat(0)));
        // ---- cheeks, lids, brows: each side of it, in whatever order
        let mut order = [1usize, 2, 3];
        if d.chance(0.5) { order.swap(0, 1); }
        if d.chance(0.4) { order.swap(1, 2); }
        for c in order {
            self.off_it(d.range(0.05, 0.10));
            self.wets(self.maker.t, if c == 1 { 1 } else { 2 });
            let w = self.secs(d.range(0.12, 0.3));
            self.both_wait(w);
            let t0 = self.maker.t;
            let end = {
                for s in [q, -q] {
                    let strokes: Vec<Place> = match c {
                        1 => (0..5).map(|k| { let a = k as f32 * 1.4; face(self, s * (0.68 + 0.10 * a.cos()), -0.42 + 0.09 * a.sin()) }).collect(),
                        2 => vec![face(self, s * 0.18, 0.12), face(self, s * 0.44, 0.30), face(self, s * 0.76, 0.10), face(self, s * 0.44, -0.14)],
                        _ => vec![face(self, s * 0.20, 0.50), face(self, s * 0.46, 0.60), face(self, s * 0.70, 0.48)],
                    };
                    let n = strokes.len();
                    for (k, p) in strokes.into_iter().enumerate() { let l = self.secs(if k == 0 { 0.32 } else { 0.95 / n as f32 }); self.both(p, 0.0, l, Ease::Soft); }
                    let t = self.maker.t;
                    self.sound(t - 0.3, "arm.mill.copy.brush", self.on(1, Vec3::NEG_Z * 0.2), 0.25, 1.2);
                    if c == 2 && s == q { let i = (s > 0.0) as usize; let mut v = [None; 2]; v[i] = Some(0.0); self.lids(t - 0.5, 0.08, v); v[i] = Some(1.0); self.lids(t + 0.2, 0.15, v); }
                }
                self.maker.t
            };
            self.s.size(coat(c), t0 + 0.2, end - t0 - 0.2, 1.0, Ease::Line);
            self.s.deed(end, Deed::Fit(coat(c)));
        }
        if whole && d.chance(0.4) { self.says(self.maker.t, Voice::Staff, "round_the_crack"); }
        // ---- the mouth
        self.off_it(0.10);
        self.wets(self.maker.t, 3);
        let w = self.secs(0.5 + 1.1 * self.j.cruel);
        self.both_wait(w);
        let what = if self.j.option == MOVED { "told_moved" } else { "mouth" };
        self.says(self.maker.t - w * 0.9, Voice::Staff, what);
        self.sees(self.maker.t - 0.3, Spot::On(self.rig.arms[self.maker.arm].tool, Vec3::NEG_Y * REACH));
        let t0 = self.maker.t;
        for (k, (u, v)) in [(-0.26f32 * q, -0.47f32), (-0.10 * q, -0.43), (0.0, -0.45), (0.10 * q, -0.43), (0.26 * q, -0.47), (0.0, -0.56), (-0.24 * q, -0.49)].into_iter().enumerate() {
            let l = self.secs(if k == 0 { 0.5 } else { 0.26 + 0.22 * self.j.cruel });
            let p = face(self, u, v);
            self.both(p, 0.0, l, Ease::Soft);
        }
        let end = self.maker.t;
        self.s.size(coat(4), t0 + 0.3, end - t0 - 0.3, 1.0, Ease::Line);
        self.s.deed(end, Deed::Fit(coat(4)));
        self.says(end, Voice::Victim, "mouth");
        self.s.cue(end, What::Dread(0.10));
        self.off_it(0.16);
        let w = self.secs(0.5);
        let t = self.both_wait(w);
        self.wets(t, 0);
        let h = [self.home(self.sew[0].arm), self.home(self.sew[1].arm), self.home(self.nurse.arm)];
        for i in 0..3 { self.idles(i, h[i], t); }
        t
    }
    /// Both stand off a little.
    fn off_it(&mut self, far: f32) {
        let at = self.last;
        let e = self.secs(0.25);
        self.both(at, far, e, Ease::Out);
    }
    /// The brush is wet with another colour.
    fn wets(&mut self, t: f32, which: usize) {
        for i in 0..4 { let b = self.b(&format!("wet{i}")); self.s.go(b, Dof::Size, t, 0.03, if i == which { 0.0 } else { -1.0 }, Ease::Line); }
        self.sound(t, "arm.mill.copy.drip", Spot::On(self.b("turret"), Vec3::ZERO), 0.2, 1.0 + 0.1 * which as f32);
    }

    /// 9. The wire. What she remembers leaves her at the nape as a bead, stops for a moment behind a lens, and goes down into the other. She sees it again on the way.
    fn thread(&mut self, t: f32, count: usize) -> f32 {
        let mut d = self.s.dice.fork("thread");
        self.step(t, "thread");
        // ---- the two that do the same fold up. They have nothing more to do
        for w in 0..2 {
            let mut h = if w == 0 { self.guide } else { self.maker };
            h.t = h.t.max(t);
            let e = self.secs(1.5);
            // (the ball hangs between the two of them, where they look at one another)
            if w == 0 { self.s.point(&h, Way::Dir(Vec3::new(-0.45, -0.85, -0.25)), e); self.s.to(&mut h, Spot::at([0.36, 1.62, Z - 0.52]), e, Ease::Soft); } else { self.s.home(&mut h, e); }
            if w == 0 { self.guide = h } else { self.maker = h }
        }
        self.beam(t, self.secs(1.4), 0.10);
        self.lamp("lens", t, 0.4, 0.05);
        self.wipes(t + 0.8);
        self.begun = t + 0.8;
        // ---- hers is hooked in
        self.sees(t + 0.4, Spot::On(self.b("wire.end0"), Vec3::ZERO));
        let bite = self.wires(0, t + 0.1);
        self.hurts(bite, 0.12);
        self.blinks(bite, 0.2);
        self.lamp("gate.lamp", bite + 0.2, 0.2, 1.0);
        self.sound(bite + 0.2, "arm.mill.copy.switch", Spot::at(GATE), 0.4, 1.3);
        self.sees(bite + 0.5, Spot::at(PANE));
        // ---- where it goes: from the one nape, over a reel, through the gate, over the other, into the other nape
        let ends = [self.b("wire.end0"), self.b("wire.end1")];
        let p = [self.place(bite + 0.4, Spot::On(ends[0], Vec3::Y * 0.03)), Vec3::from(reel(1.0)), Vec3::from(GATE), Vec3::from(reel(-1.0)), self.place(bite + 0.4, Spot::On(ends[1], Vec3::Y * 0.03))];
        let reels = [self.b("reel0"), self.b("reel1")];
        let begin = Self::beat(bite + self.secs(1.0));
        self.hum_wire(begin - 0.4, 0.0);
        let mut t = begin;
        // ---- one that is nobody's memory, first of all
        if self.j.option == KNOWS { t = self.woven(t, p, reels, &mut d); }
        self.s.deed(t, Deed::Begin);
        self.says(t - 0.3, Voice::Staff, "begins");
        // ---- which go how
        let cruel = self.j.cruel;
        let slow = { let cold: Vec<usize> = (0..count).filter(|k| self.o.feels[*k] < 0).collect(); if cold.is_empty() { 99 } else { *d.pick(&cold) } };
        let (fast, faster) = (d.below(count.max(1)), d.below(count.max(1)));
        let back = if count > 4 && d.chance(0.35) { d.int(1, count as i32 - 3) as usize } else { 99 };
        let swapped = if count > 6 && d.chance(0.07) { d.int(2, 7) as usize } else { 99 };
        let broken = if count > 5 && d.chance(0.05) { d.int(3, 8) as usize } else { 99 };
        let mut cut = 0;
        let step = self.secs(BEAT * 1.55);
        let mut order: Vec<usize> = (0..count).collect();
        if swapped < 90 && swapped + 1 < count { order.swap(swapped, swapped + 1); self.s.deed(t, Deed::Wrong(wrong::ORDER)); }
        for (i, k) in order.into_iter().enumerate() {
            let feel = self.o.feels[k];
            let up = self.secs(0.62);
            let stay = if k == slow { self.secs(1.6 + 1.6 * cruel) } else if k == fast || k == faster { self.secs(0.5) } else { self.secs(d.range(0.85, 1.25) + 0.25 * feel.unsigned_abs() as f32) };
            let bead = self.b(&format!("memo{k}"));
            let view = self.b(&format!("view{k}"));
            let burns = match feel { 1 => Some(format!("warm{k}")), -1 => Some(format!("cold{k}")), _ => None };
            for n in ["warm", "cold"] { let on = match feel { 1 => n == "warm", -1 => n == "cold", _ => false }; let b = self.b(&format!("{n}{k}")); if !on { self.s.set(b, Dof::Size, -1.0); } }
            // ---- out of her
            let size = 0.75 + 0.45 * d.f();
            self.along(bead, t, 0.01, p[0]);
            self.s.go(bead, Dof::Size, t + 0.01, 0.10, size - 1.0, Ease::Out);
            if let Some(n) = &burns { let n = n.clone(); self.lamp(&n, t, 0.1, 1.0); }
            self.sound(t, "arm.mill.copy.bead", self.on(0, Vec3::Z * 0.2), 0.45, 0.8 + 0.05 * i as f32);
            let m = &mut self.s;
            m.go(self.seat[0], Dof::Z, t, 0.10, -0.006, Ease::Out);
            m.go(self.seat[0], Dof::Z, t + 0.12, 0.3, 0.0, Ease::Soft);
            let a = self.along(bead, t + 0.05, up, p[1]);
            self.turns_reel(reels[0], t + 0.1, up + 0.3, 1.0);
            let a = self.along(bead, a, up * 0.75, p[2]);
            // ---- between the lips of the gate; and it is seen
            for (g, q) in [("gate.a", -1.0f32), ("gate.b", 1.0)] { let g = self.b(g); self.s.go(g, Dof::X, a - 0.12, 0.12, q * 0.016, Ease::Hit); }
            self.sound(a, "arm.mill.copy.gate", Spot::at(GATE), 0.4, 1.0);
            self.s.go(view, Dof::Size, a + 0.06, 0.02, 0.0, Ease::Line);
            self.flickers(view, a + 0.06, &mut d);
            let mut stay = stay;
            // she sees it from behind, the wrong way round; and says it, or hears it said
            self.sees(a - 0.2, Spot::at(PANE));
            self.remembers(i, count, a + 0.12, stay, &mut d);
            if self.on { let f = match feel { 1 => Feeling::Joy, -1 => if d.chance(0.6) { Feeling::Grief } else { Feeling::Pain }, _ => Feeling::Nothing }; if feel != 0 { self.s.shows(0, a + 0.15, stay * 0.9, f, 0.45 + 0.4 * d.f()); } }
            if feel < 0 { self.hurts(a + 0.3, 0.06 + 0.08 * cruel); }
            // ---- whoever likes it plays the coldest once more, and once more
            if k == slow && cruel > 0.45 {
                let times = 1 + (cruel > 0.75) as usize;
                for z in 0..times {
                    let b = a + stay + z as f32 * self.secs(1.5);
                    self.s.go(view, Dof::Size, b - 0.1, 0.02, -1.0, Ease::Line);
                    self.s.go(view, Dof::Size, b + 0.12, 0.02, 0.0, Ease::Line);
                    self.turns_reel(reels[0], b - 0.15, 0.3, -1.0);
                    self.sound(b, "arm.mill.copy.gate", Spot::at(GATE), 0.5, 0.9);
                    self.hurts(b + 0.2, 0.10);
                }
                self.says(a + stay * 0.8, Voice::Staff, "once_more");
                stay += times as f32 * self.secs(1.5);
            }
            let mut out = a + stay;
            // ---- one runs back a hand's breadth, as if it had thought better of it, and comes again
            if i == back { let q = self.along(bead, out, 0.35, Vec3::from(GATE).lerp(p[1], 0.35)); self.turns_reel(reels[0], out, 0.4, -1.0); out = self.along(bead, q + 0.15, 0.4, p[2]) + 0.1; }
            let gone = self.j.option == GENTLE && feel < 0 && cut < 5 && k < 10;
            let lost = i == broken;
            if gone {
                cut += 1;
                out = self.cuts_out(k, bead, out, p, cut);
            } else if lost {
                out = self.breaks(k, bead, out, p, &mut d);
            } else {
                for (g, q) in [("gate.a", -1.0f32), ("gate.b", 1.0)] { let g = self.b(g); self.s.go(g, Dof::X, out - 0.05, 0.12, q * 0.0, Ease::Out); }
                // ---- and down into the other
                let q = self.along(bead, out, up * 0.75, p[3]);
                self.turns_reel(reels[1], out + 0.1, up + 0.4, 1.0);
                let q = self.along(bead, q, up, p[4]);
                self.s.go(bead, Dof::Size, q - 0.04, 0.05, -1.0, Ease::In);
                if let Some(n) = burns { self.lamp(&n, q, 0.1, 0.0); }
                self.s.deed(q, Deed::Bead(k as u8));
                self.sound(q, "arm.mill.copy.bead", self.on(1, Vec3::Z * 0.2), 0.5, 1.3 + 0.05 * i as f32);
                self.s.go(self.seat[1], Dof::Z, q, 0.08, -0.007, Ease::Out);
                self.s.go(self.seat[1], Dof::Z, q + 0.1, 0.4, 0.0, Ease::Soft);
                self.s.power(1, q, 0.05, Some(1.35));
                self.s.power(1, q + 0.08, 0.4, Some(1.0));
            }
            self.s.go(view, Dof::Size, out + 0.12, 0.02, -1.0, Ease::Line);
            // ---- with each, the light over there is a little less cold
            let k1 = (i + 1) as f32 / count as f32;
            self.lamp("lamp.pot", out + up, 0.6, 1.0 - k1);
            self.lamp("lamp.too", out + up, 0.6, k1);
            self.hum_wire(out, k1);
            t = (t + step).max(out - up * 1.2);
        }
        let end = t + self.secs(1.6);
        // (that is as far as it was paid for)
        self.s.end(end);
        let h = [self.home(self.sew[0].arm), self.home(self.sew[1].arm), self.home(self.nurse.arm)];
        for i in 0..3 { self.idles(i, h[i], end - 1.0); }
        end
    }
    /// The note of the wire, that rises with everything that has gone over it.
    fn hum_wire(&mut self, t: f32, k: f32) {
        // (each stretch lasts until the next; the last is cut off by the moment)
        if let Some(h) = self.s.hums.iter_mut().rev().find(|h| h.name == "arm.on.mill.copy.wire") { h.long = (t - h.t).max(0.05); }
        self.s.hums.push(crate::score::Hum { t, long: 6.0, name: "arm.on.mill.copy.wire", at: Spot::at(GATE), loud: [0.35 + 0.25 * k; 2], pitch: [0.8 + 0.7 * k; 2] });
    }
    fn turns_reel(&mut self, b: Id, t: f32, long: f32, way: f32) {
        self.s.spin(b, Vec3::Z, t, 0.10, way * 1.1);
        self.s.spin(b, Vec3::Z, t + long, 0.18, 0.0);
    }
    /// A bead goes along to a place in the room.
    fn along(&mut self, bead: Id, t: f32, long: f32, to: Vec3) -> f32 {
        let o = to - Vec3::from(GATE);
        for (dof, v) in [(Dof::X, o.x), (Dof::Y, o.y), (Dof::Z, o.z)] { self.s.go(bead, dof, t, long, v, Ease::Soft); }
        t + long
    }
    /// A picture comes on as such pictures do: twice not quite.
    fn flickers(&mut self, view: Id, t: f32, d: &mut Dice) {
        for k in 0..d.int(0, 2) { let a = t + 0.07 + 0.09 * k as f32; self.s.go(view, Dof::Size, a, 0.01, -1.0, Ease::Line); self.s.go(view, Dof::Size, a + 0.04, 0.01, 0.0, Ease::Line); }
    }
    /// Who says it: at first only her lips move; then she says it and that mouth moves too; then she begins, and it is the other that finishes; one they say together; and the last it begins.
    fn remembers(&mut self, i: usize, count: usize, t: f32, stay: f32, d: &mut Dice) {
        let long = (stay * 0.8).clamp(0.45, 2.2);
        let n = d.int(3, 6) as usize;
        let k = i + 11 - count.min(11);
        let sort = if count < 8 { match i { 0 => 0, 1 => 1, _ => 2 } } else { match k { 0..=2 => 0, 3..=5 => 1, 6..=8 => 2, 9 => 3, _ => 4 } };
        match sort {
            0 => self.mouths(0, t, long, n, 0.35),
            1 => { self.mouths(0, t, long, n, 0.6); self.mouths(1, t + 0.02, long, n, 0.45); self.says(t, Voice::Victim, "bead.she"); }
            2 => { self.mouths(0, t, long * 0.45, 2, 0.6); self.says(t, Voice::Victim, "bead.begins"); self.mouths(1, t + long * 0.5, long * 0.5, 3, 0.6); self.says(t + long * 0.5, Voice::Second, "bead.ends"); self.s.cue(t + long * 0.5, What::Dread(0.05)); }
            3 => { self.mouths(0, t, long, n, 0.6); self.mouths(1, t, long, n, 0.6); self.says(t, Voice::Victim, "bead.both"); self.says(t, Voice::Second, "bead.both"); }
            _ => { self.mouths(1, t, long * 0.5, 3, 0.6); self.says(t, Voice::Second, "bead.last"); self.mouths(0, t + long * 0.55, long * 0.5, 3, 0.6); self.says(t + long * 0.55, Voice::Victim, "bead.last"); }
        }
    }
    /// A blank one is put on the wire, that says what it is; and a number into its nape.
    fn woven(&mut self, t: f32, p: [Vec3; 5], reels: [Id; 2], d: &mut Dice) -> f32 {
        let bead = self.b(&format!("memo{}", BEADS - 1));
        let view = self.b(&format!("view{}", BEADS - 1));
        // the one that has seen to her holds it into the gate
        let mut n = self.nurse;
        n.t = n.t.max(t - 0.6);
        let gate = Spot::On(bead, Vec3::ZERO);
        self.along(bead, 0.01, 0.01, Vec3::from(GATE) + Vec3::new(0.42, 0.34, 0.02));
        self.s.point(&n, Way::Dir(Vec3::new(-0.8, -0.5, -0.2)), 0.5);
        self.s.to(&mut n, gate, self.secs(0.9), Ease::Snap);
        self.s.go(bead, Dof::Size, n.t - 0.1, 0.05, 0.15, Ease::Out);
        let a = self.along(bead, n.t + 0.1, self.secs(0.9), Vec3::from(GATE));
        n.t = a;
        self.sound(a, "arm.mill.copy.gate", Spot::at(GATE), 0.5, 1.2);
        self.s.open(&n, 0.8, 0.2, Ease::Out);
        self.s.wait(&mut n, 0.2);
        self.s.to(&mut n, Spot::at([0.55, 2.0, -0.15]), 0.5, Ease::Soft);
        self.s.home(&mut n, 0.8);
        self.nurse = n;
        self.s.go(view, Dof::Size, a + 0.05, 0.02, 0.0, Ease::Line);
        self.flickers(view, a + 0.05, d);
        self.says(a + 0.3, Voice::Staff, "you_are_the_second");
        self.sees(a, Spot::at(PANE));
        let stay = self.secs(1.8);
        let q = self.along(bead, a + stay, self.secs(0.5), p[3]);
        self.turns_reel(reels[1], a + stay, 1.2, 1.0);
        let q = self.along(bead, q, self.secs(0.6), p[4]);
        self.s.go(bead, Dof::Size, q - 0.04, 0.05, -1.0, Ease::In);
        self.s.go(view, Dof::Size, a + stay + 0.1, 0.02, -1.0, Ease::Line);
        // ---- a 2
        let mut s = self.sew[1];
        s.t = s.t.max(a);
        let nape = self.behind(-0.10, -0.55);
        let at = self.on(1, Vec3::new(nape.p.x, nape.p.y, self.big[1].z * 0.5 + 0.03));
        self.s.point(&s, self.way(1, Vec3::new(0.2, -0.3, -1.0)), 0.4);
        self.s.to(&mut s, at.off([0.0, 0.03, 0.12]), self.secs(0.8), Ease::Snap);
        self.s.wait(&mut s, 0.3);
        self.s.to(&mut s, at, 0.10, Ease::Hit);
        self.sound(s.t, "arm.mill.copy.stamp", at, 0.8, 1.0);
        self.s.deed(s.t, Deed::Stamp);
        self.s.go(self.seat[1], Dof::RX, s.t, 0.06, -3.5, Ease::Out);
        self.s.go(self.seat[1], Dof::RX, s.t + 0.1, 0.4, 0.0, Ease::Soft);
        self.s.wait(&mut s, 0.25);
        self.s.home(&mut s, 0.9);
        self.sew[1] = s;
        let tick = self.b("ticket1");
        self.s.go(tick, Dof::RY, q, 0.6, 180.0, Ease::Snap);
        q.max(self.sew[1].t - 0.8) + 0.2
    }
    /// The shears are put to it. It is cut out, and let fall into a dish before her, where it goes on glowing; the ends are knotted.
    fn cuts_out(&mut self, k: usize, bead: Id, t: f32, p: [Vec3; 5], nth: i32) -> f32 {
        let (a, b) = (self.b("snips"), self.b("snip2"));
        let mut n = self.nurse;
        n.t = n.t.max(t - self.secs(0.9));
        let on = Spot::On(bead, Vec3::ZERO);
        self.s.point(&n, Way::Dir(Vec3::new(-0.7, -0.35, -0.4)), 0.4);
        self.s.open(&n, 0.7, 0.2, Ease::Out);
        self.s.to(&mut n, on.off([0.10, 0.06, 0.04]), self.secs(0.7), Ease::Snap);
        self.s.to(&mut n, on, 0.2, Ease::Soft);
        self.s.open(&n, 0.10, 0.1, Ease::Hit);
        let t = n.t.max(t);
        n.t = t + 0.1;
        // ---- two blades come up from below
        self.s.go(a, Dof::RZ, t - 0.3, 0.3, 24.0, Ease::Snap);
        self.s.go(b, Dof::RZ, t - 0.3, 0.3, -24.0, Ease::Snap);
        let w = t + 0.12 + 0.3 * self.j.cruel;
        self.s.go(a, Dof::RZ, w, 0.07, 0.0, Ease::Hit);
        self.s.go(b, Dof::RZ, w, 0.07, 0.0, Ease::Hit);
        self.sound(w + 0.06, "arm.mill.copy.snip", Spot::at(GATE), 0.7, 1.0);
        self.s.fx(w + 0.06, 0.12, Fx::Crackle, Spot::at(GATE), [0.0, -1.0, 0.0], 0.5);
        self.s.deed(w + 0.07, Deed::Cut(k as u8));
        self.s.go(a, Dof::RZ, w + 0.4, 0.5, 152.0, Ease::Soft);
        self.s.go(b, Dof::RZ, w + 0.4, 0.5, -152.0, Ease::Soft);
        // the wire springs apart
        for (m, q) in [("wire.mid0", 1.0f32), ("wire.mid1", -1.0)] { let m = self.b(m); self.s.go(m, Dof::Y, w + 0.06, 0.22, -0.05, Ease::Out); self.s.go(m, Dof::X, w + 0.06, 0.2, q * 0.04, Ease::Out); self.s.go(m, Dof::Y, w + 0.9, 0.3, 0.0, Ease::Soft); self.s.go(m, Dof::X, w + 0.9, 0.3, 0.0, Ease::Soft); }
        // ---- down into the dish
        let dish = self.place(w, self.rig.at("dish"));
        let o = Vec3::new((nth as f32 * 2.1).sin() * 0.035, 0.012, (nth as f32 * 2.1).cos() * 0.035);
        self.sees(w + 0.1, on);
        let e = self.secs(0.8);
        let q = self.along(bead, w + 0.12, e, dish + Vec3::new(o.x, 0.16, o.z));
        n.t = n.t.max(q);
        self.s.open(&n, 0.8, 0.12, Ease::Out);
        for (dof, v) in [(Dof::X, dish.x + o.x), (Dof::Y, dish.y + o.y), (Dof::Z, dish.z + o.z)] { self.s.go(bead, dof, q + 0.05, 0.17, v - Vec3::from(GATE)[match dof { Dof::X => 0, Dof::Y => 1, _ => 2 }], Ease::Drop); }
        self.sound(q + 0.22, "arm.mill.copy.coin", self.rig.at("dish"), 0.5, 1.0 + 0.12 * nth as f32);
        if nth == 1 { self.says(q + 0.3, Voice::Victim, "dish"); }
        self.s.wait(&mut n, 0.15);
        // ---- and the ends are knotted
        self.s.to(&mut n, Spot::at(GATE).off([0.03, 0.02, 0.0]), self.secs(0.5), Ease::Snap);
        self.s.roll(&n, 200.0, 0.25, Ease::Soft);
        self.s.wait(&mut n, 0.28);
        self.sound(n.t, "arm.mill.copy.knot", Spot::at(GATE), 0.5, 1.0);
        self.s.roll(&n, 0.0, 0.3, Ease::Soft);
        self.s.to(&mut n, Spot::at([0.42, 1.95, -0.02]), 0.35, Ease::Out);
        for (g, q) in [("gate.a", -1.0f32), ("gate.b", 1.0)] { let g = self.b(g); self.s.go(g, Dof::X, n.t, 0.12, q * 0.0, Ease::Out); }
        self.nurse = n;
        let _ = p;
        n.t
    }
    /// The wire breaks. What was on it rolls away over the floor and is gone, in both of them.
    fn breaks(&mut self, k: usize, bead: Id, t: f32, p: [Vec3; 5], d: &mut Dice) -> f32 {
        for (m, q) in [("wire.mid0", 1.0f32), ("wire.mid1", -1.0)] { let m = self.b(m); self.s.go(m, Dof::Y, t, 0.28, -0.42, Ease::Drop); self.s.go(m, Dof::X, t, 0.3, q * 0.10, Ease::Out); }
        self.sound(t, "arm.mill.copy.snap", Spot::at(GATE), 1.0, 1.0);
        self.s.fx(t, 0.3, Fx::Crackle, Spot::at(GATE), [0.0, -1.0, 0.0], 1.0);
        self.says(t + 0.05, Voice::Victim, "snaps");
        self.says(t + 0.05, Voice::Second, "snaps");
        for w in 0..2u8 { self.s.shows(w, t + 0.02, 0.8, Feeling::Pain, 1.0); }
        self.hurts(t, 0.35);
        // ---- it falls on the table, jumps, rolls to the drain, and is seen for a moment longer down there
        let floor = FLOOR + 0.11;
        let q = self.along_as(bead, t + 0.03, 0.55, Vec3::new(0.10, floor, -0.30), Ease::Drop);
        self.sound(q, "arm.mill.copy.coin", Spot::On(bead, Vec3::ZERO), 0.6, 0.7);
        let q = self.along_as(bead, q, 0.16, Vec3::new(0.16, floor + 0.10, -0.42), Ease::Out);
        let q = self.along_as(bead, q, 0.16, Vec3::new(0.21, floor, -0.52), Ease::Drop);
        let r = self.along_as(bead, q, self.secs(1.6), Vec3::new(0.03, floor - 0.01, Z), Ease::Out);
        self.sees(t + 0.3, Spot::On(bead, Vec3::ZERO));
        self.along_as(bead, r, 0.5, Vec3::new(0.0, floor - 0.30, Z), Ease::Drop);
        self.s.go(bead, Dof::Size, r + 0.4, 0.2, -1.0, Ease::Line);
        for w in ["warm", "cold"] { self.lamp(&format!("{w}{k}"), r + 0.1, 0.4, 0.0); }
        self.s.deed(r, Deed::Wrong(wrong::LOST));
        self.s.deed(r, Deed::Cut(k as u8));
        self.says(r + 0.2, Voice::Staff, "lost");
        // ---- knotted
        let mut n = self.nurse;
        n.t = n.t.max(r - 0.4);
        self.s.point(&n, Way::Dir(Vec3::new(-0.7, -0.35, -0.4)), 0.4);
        self.s.to(&mut n, Spot::at(GATE).off([0.04, 0.02, 0.0]), self.secs(0.8), Ease::Snap);
        for m in ["wire.mid0", "wire.mid1"] { let m = self.b(m); self.s.go(m, Dof::Y, n.t - 0.3, 0.35, 0.0, Ease::Soft); self.s.go(m, Dof::X, n.t - 0.3, 0.35, 0.0, Ease::Soft); }
        self.s.roll(&n, 220.0, 0.3, Ease::Soft);
        self.s.wait(&mut n, 0.4);
        self.sound(n.t, "arm.mill.copy.knot", Spot::at(GATE), 0.5, 1.0);
        self.s.roll(&n, 0.0, 0.3, Ease::Soft);
        self.s.home(&mut n, 0.9);
        for (g, q) in [("gate.a", -1.0f32), ("gate.b", 1.0)] { let g = self.b(g); self.s.go(g, Dof::X, n.t - 0.9, 0.12, q * 0.0, Ease::Out); }
        self.nurse = n;
        let _ = (p, d);
        n.t - 0.5
    }
    fn along_as(&mut self, bead: Id, t: f32, long: f32, to: Vec3, e: Ease) -> f32 {
        let o = to - Vec3::from(GATE);
        // (what falls goes sideways evenly)
        for (dof, v) in [(Dof::X, o.x), (Dof::Z, o.z)] { self.s.go(bead, dof, t, long, v, if e == Ease::Drop { Ease::Line } else { e }); }
        self.s.go(bead, Dof::Y, t, long, o.y, e);
        t + long
    }

    /// 10. The wire falls slack. Everything stops: it is the only moment of its life at which this machine stands still by itself. Then the other one opens its eyes.
    fn wakes(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("moment");
        let t = Self::beat(t);
        for (m, late) in [("wire.mid0", 0.0f32), ("wire.mid1", 0.05)] {
            let m = self.b(m);
            self.s.go(m, Dof::Y, t + late, 0.30, -0.16, Ease::Drop);
            self.s.go(m, Dof::Y, t + late + 0.30, 0.24, -0.13, Ease::Out);
            self.s.go(m, Dof::Y, t + late + 0.54, 0.24, -0.16, Ease::Soft);
        }
        self.sound(t, "arm.mill.copy.give", Spot::at(GATE), 0.5, 1.0);
        // (every sound that goes on ends here)
        for h in &mut self.s.hums { if h.t < t && h.t + h.long > t { h.long = (t + 0.25 - h.t).max(0.05); } }
        self.lamp("gate.lamp", t + 0.1, 0.3, 0.0);
        self.still = t;
        self.step(t, "slack");
        self.not_before(t);
        // ---- nothing. Hers move, and those over there do not
        // (nobody is in a hurry here, however quickly the rest has been done)
        let still = d.range(3.6, 5.0) + 1.4 * self.j.cruel;
        self.sound(t + 0.25, "arm.mill.still", Spot::at(GATE), 1.0, still / 4.5);
        // (and what it does all day it leaves off as well: `heard::rests`)
        for n in ["arm.on.mill.copy.stir", "arm.on.mill.copy.lungs"] { self.s.hum(t, still + 1.2, n, Spot::at(GATE), 0.0, 1.0); }
        let (h0, h1) = (self.big[0] * 0.5, self.big[1] * 0.5);
        let other = eye_seat(self.kind, self.big[1], 1.0).y;
        let across = self.on(1, Vec3::new(0.0, other, -h1.z));
        self.sees(t + 0.4, across);
        let part = t + still * 0.30;
        self.s.mirrors(1, part, None);
        self.s.eyes(1, part, Some(self.on(0, Vec3::new(0.0, 0.02, -h0.z))));
        self.s.lid(1, 0, part, 0.02, Some(1.0));
        self.s.lid(1, 1, part, 0.02, Some(1.0));
        // she tries it: to the side, and back. Nobody comes along
        self.sees(part + 0.3, Spot::at([1.2, 2.2, -2.4]));
        self.sees(part + 0.3 + still * 0.14, across);
        self.blinks(part + 0.4 + still * 0.24, 0.12);
        // the light goes out of them, and the lids come down
        let down = part + still * 0.26;
        self.s.power(1, down, 0.6, Some(0.05));
        self.s.lid(1, 0, down + 0.1, 0.7, Some(0.0));
        self.s.lid(1, 1, down + 0.2, 0.7, Some(0.0));
        let t = t + still;
        // ---- and it opens them
        self.s.power(1, t - 0.12, 0.25, Some(1.25));
        self.s.power(1, t + 0.3, 0.6, Some(1.0));
        let first = d.below(2);
        self.s.lid(1, first, t, 0.22, Some(1.0));
        self.s.lid(1, 1 - first, t + d.range(0.10, 0.45), 0.25, Some(1.1));
        self.step(t, "opens");
        self.s.deed(t, Deed::Copy);
        self.sound(t, "arm.mill.copy_wake", self.on(1, Vec3::ZERO), 0.7, 1.0);
        self.woke = t;
        self.bead(1, t, 0.1, 0);
        self.bead(0, t, 0.1, if self.on { 0 } else { 2 });
        self.s.cue(t, What::Dread(0.30));
        self.s.fight(1, t, 0.4, 0.45);
        // ---- it looks at the ball of bone, which is nearest; then across. It was sitting there, a moment ago
        let ball = Spot::On(self.rig.arms[self.guide.arm].tool, Vec3::NEG_Y * REACH);
        let seen = [ball, Spot::at(PANE), Spot::On(self.rig.arms[self.maker.arm].tool, Vec3::ZERO)][d.weighted(&[1.0, 0.45, 0.25])];
        let mut x = t + 0.3;
        self.looks_at(1, x, seen);
        x += self.secs(d.range(0.8, 1.6));
        self.looks_at(1, x, self.on(0, Vec3::new(0.0, 0.03, -h0.z)));
        self.s.shows(1, x + 0.35, self.secs(1.4), Feeling::Surprise, 0.6);
        x += self.secs(d.range(0.9, 2.2));
        // at the pads: it feels for its own
        let q = d.sign();
        self.looks_at(1, x, self.on(0, Vec3::new(q * h0.x, 0.02, 0.0)));
        x += self.secs(d.range(0.4, 0.8));
        self.looks_at(1, x, self.on(1, Vec3::new(-q * 0.6, -0.1, -0.5)));
        x += self.secs(d.range(0.5, 0.9));
        self.looks_at(1, x, self.on(0, Vec3::new(0.0, 0.03, -h0.z)));
        let knows = x + 0.3;
        self.s.shows(1, knows, self.secs(2.6), if self.j.option == KNOWS { Feeling::Joy } else if self.j.option == GENTLE { Feeling::Joy } else { Feeling::Fear }, if self.j.option == TRUE { 0.8 } else { 0.55 });
        if self.on { self.s.shows(0, knows + 0.5, self.secs(2.4), Feeling::Grief, 0.7); }
        self.s.cue(knows, What::Dread(0.20));
        // ---- who speaks; and then both, at once, the same
        let lead = d.chance(0.55);
        let (a, b) = if lead { (Voice::Second, Voice::Victim) } else { (Voice::Victim, Voice::Second) };
        let who = |v: Voice| if v == Voice::Second { 1u8 } else { 0 };
        let topic = match self.j.option { GENTLE => "wakes.gentle", KNOWS => "wakes.knows", OTHER => "wakes.other", MOVED => "wakes.moved", PART => "wakes.part", _ => WAKES[self.m.class.min(4) as usize] };
        let mut x = knows + self.secs(d.range(0.8, 1.8));
        self.says(x, a, topic);
        self.mouths(who(a), x, 0.9, 4, 0.6);
        x += self.secs(d.range(1.5, 2.2));
        self.says(x, b, topic);
        self.mouths(who(b), x, 0.8, 3, 0.6);
        x += self.secs(d.range(1.3, 2.0));
        for i in 0..d.int(1, 3) {
            // together. They stop; and begin again, together
            let n = d.int(2, 3) as usize;
            self.says(x, Voice::Victim, "together");
            self.says(x, Voice::Second, "together");
            for w in 0..2 { self.mouths(w, x, 0.42, n, 0.55); }
            self.steps(x + 0.7);
            x += self.secs(d.range(0.9, 1.3)) + 0.1 * i as f32;
        }
        self.s.meet(&mut [&mut self.guide, &mut self.maker]);
        self.not_before(x);
        x
    }
    /// The copy looks somewhere of itself.
    fn looks_at(&mut self, w: u8, t: f32, at: Spot) {
        self.s.eyes(w, t, Some(at));
        self.s.sees(w, t + 0.12, Some(at));
    }
    /// Both of them blink, by the same dice.
    fn steps(&mut self, t: f32) {
        self.blinks(t, 0.08);
        for e in 0..2 { self.s.lid(1, e, t, 0.06, Some(0.0)); self.s.lid(1, e, t + 0.14, 0.10, Some(1.0)); }
    }

    /// 11. The pads let go. For some seconds nobody comes. Both are turned to whoever stands there, and look at them.
    fn after(&mut self, t: f32) -> f32 {
        let mut d = self.s.dice.fork("after");
        self.step(t, "after");
        for (w, long) in [(0usize, 1.4f32), (1, 1.2)] { let mut h = if w == 0 { self.guide } else { self.maker }; h.t = h.t.max(t); self.s.home(&mut h, self.q * long); if w == 0 { self.guide = h } else { self.maker = h } }
        self.beam(t, self.secs(1.3), 0.0);
        let first = d.below(2);
        let t = self.unhooks(t, &mut d);
        // ---- the pads, one after the other
        let e = self.secs(0.6);
        let p = self.pads(t, e, if first == 0 { [36.0, 0.0] } else { [0.0, 36.0] }, Ease::Soft);
        self.sound(t, "arm.mill.copy.felt", self.on(0, Vec3::ZERO), 0.4, 1.1);
        let p = self.pads(p + d.range(0.1, 0.5), e, [36.0; 2], Ease::Soft);
        // ---- nobody comes
        let wait = self.secs(d.range(2.0, 5.5) + 2.0 * self.j.cruel);
        self.sees(p + 0.3, self.on(1, Vec3::NEG_Z * 0.2));
        let mut x = p + 0.6;
        while x < p + wait - 0.4 {
            // they cannot leave off looking; and each notices when the other has looked away
            let who = d.below(2) as u8;
            let away = [Spot::at([0.4, 1.9, -2.8]), Spot::at([-0.4, 1.7, -2.8]), Spot::at(PANE), Spot::at([0.0, 0.3, Z])][d.below(4)];
            let to = d.range(0.5, 1.1);
            if who == 0 { self.sees(x, away); self.sees(x + to, self.on(1, Vec3::NEG_Z * 0.2)); } else { self.looks_at(1, x, away); self.looks_at(1, x + to, self.on(0, Vec3::NEG_Z * 0.2)); }
            if d.chance(0.6) { self.steps(x + to + 0.3); }
            x += to + d.range(0.7, 1.4);
        }
        let t = p + wait;
        // ---- they are held out, side by side, with open fingers. Whichever is taken first is the answer
        let mut last = t;
        for w in if first == 0 { [0usize, 1] } else { [1, 0] } {
            let a = last;
            let long = self.secs(1.3);
            self.hum(a, long, "arm.on.mill.copy.ringgear", Spot::On(self.seat[w], Vec3::ZERO), 0.25, 1.6);
            let to = if w == 0 { OFFERED[0] } else { -OFFERED[0] };
            let q = self.turns(w, a, long, to, Ease::Oil);
            self.s.go(self.seat[w], Dof::RX, a + 0.3, long, OFFERED[1], Ease::Soft);
            let mut f = [0usize, 1, 2];
            d.shuffle(&mut f);
            for (i, k) in f.into_iter().enumerate() { let e = self.throat[w].finger(&mut self.s, k, q + 0.2 * i as f32, 0.24, WIDE, Ease::Snap); self.sound(e, "arm.mill.head.finger", Spot::On(self.seat[w], Vec3::ZERO), 0.4, 0.8 + 0.1 * i as f32); }
            last = a + self.secs(d.range(0.5, 1.1));
        }
        let you = Spot::At(self.you());
        self.sees(last + 0.6, you);
        self.looks_at(1, last + 0.75, you);
        let t = last + self.secs(1.6);
        self.s.deed(t, Deed::Serve(0));
        self.steps(t + 0.4);
        self.says(t + 0.2, Voice::Staff, "which_one");
        // (and that is how they stay)
        self.s.end(t + self.secs(2.5));
        t
    }
    /// The wire is taken out of both, and hangs as it hung.
    fn unhooks(&mut self, t: f32, d: &mut Dice) -> f32 {
        let mut end = t;
        for (w, n) in if d.chance(0.5) { [(0usize, "wire.end0"), (1, "wire.end1")] } else { [(1, "wire.end1"), (0, "wire.end0")] } {
            let b = self.b(n);
            let a = end + d.range(0.0, 0.3);
            let out = self.turned(w) * Vec3::new(0.0, 0.03, 0.14);
            let at = [Dof::X, Dof::Y, Dof::Z].map(|f| self.s.now(b, f, a));
            for (i, f) in [Dof::X, Dof::Y, Dof::Z].into_iter().enumerate() { self.s.go(b, f, a, 0.22, at[i] + out[i], Ease::Out); self.s.go(b, f, a + 0.3, 1.0, 0.0, Ease::Soft); }
            self.s.go(b, Dof::RY, a + 0.3, 1.0, 0.0, Ease::Soft);
            self.sound(a, "arm.mill.head.draw", Spot::On(b, Vec3::ZERO), 0.4, 1.0 + 0.2 * w as f32);
            self.s.fx(a + 0.05, 0.4, Fx::Oil, Spot::On(b, Vec3::ZERO), [0.0, -1.0, 0.0], 0.3);
            end = a + 0.35;
        }
        for m in ["wire.mid0", "wire.mid1"] { let m = self.b(m); self.s.go(m, Dof::Y, end + 0.6, 0.6, 0.0, Ease::Soft); }
        end
    }

    /// What it does by itself all the while, so that it can leave off doing it: it breathes, and a line goes over the glass.
    fn lives(&mut self) {
        let end = self.s.long;
        let (still, woke) = if self.still > 0.0 { (self.still, self.woke + 6.0) } else { (end, end) };
        let mut d = self.s.dice.fork("lives");
        let (l, r, pane, sweep) = (self.b("rib.l"), self.b("rib.r"), self.b("pane"), self.b("sweep"));
        let mut t = 0.0;
        let mut out = true;
        while t < end - 0.5 {
            if t > still - 0.3 && t < woke { t = woke; continue; }
            let long = d.range(1.8, 2.6) * if out { 1.0 } else { 1.25 };
            let v = if out { d.range(1.2, 2.0) } else { -d.range(0.6, 1.2) };
            let long = if t < still { long.min(still - t) } else { long };
            for (b, q) in [(l, 1.0f32), (r, -1.0)] { self.s.go(b, Dof::RY, t, long, q * v, Ease::Soft); self.s.go(b, Dof::Y, t, long, v * 0.004, Ease::Soft); }
            self.s.go(pane, Dof::Y, t, long, v * 0.003, Ease::Soft);
            self.s.go(pane, Dof::RX, t, long, d.range(-1.0, 1.0), Ease::Soft);
            t += long + if out { 0.1 } else { d.range(0.2, 0.9) };
            out = !out;
        }
        // (it is wiped away when there is something to be seen)
        let last = if self.begun > 0.0 { self.begun } else { end };
        let mut t = 0.0;
        while t < last { self.s.go(sweep, Dof::Y, t, 0.01, 0.22, Ease::Line); self.s.go(sweep, Dof::Y, t + 0.02, 3.2, -0.22, Ease::Line); t += 3.3; }
        if self.begun > 0.0 { self.s.go(sweep, Dof::Size, last, 0.02, -1.0, Ease::Line); }
    }
    /// The eyes that lie on the drum look somewhere, or at nothing.
    fn tray_looks(&mut self) {
        let mut v = std::mem::take(&mut self.glances);
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // (at the moment itself they lie still like everything else; and of two that want them at once the later one has them)
        let (still, woke) = if self.still > 0.0 { (self.still - 0.5, self.woke + 0.4) } else { (f32::MAX, f32::MAX) };
        let end = self.s.long;
        v.retain(|g| g.0 < end - 0.6 && !(still..woke).contains(&g.0));
        for i in 0..v.len() {
            if v.get(i + 1).is_some_and(|n| n.0 - v[i].0 < 0.5) { continue; }
            self.tray_look(v[i].0, v[i].1);
        }
    }
    fn tray_look(&mut self, t: f32, at: Option<Vec3>) {
        let drum = self.b("drum");
        let q = Quat::from_rotation_y(self.s.now(drum, Dof::RY, t + 0.4).to_radians());
        for i in 0..PAIRS * 2 {
            let from = Vec3::from(DRUM) + q * eye_place(i);
            let d = at.map_or(Vec3::Y, |a| q.inverse() * (a - from).normalize_or(Vec3::Y));
            let d = if d.y < 0.5 { let f = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::Z); f * 0.866 + Vec3::Y * 0.5 } else { d };
            let e = self.b(&format!("eye{i}"));
            let late = 0.05 * ((i * 3) % 8) as f32;
            self.s.go(e, Dof::RX, t + late, 0.22, d.z.asin().to_degrees(), Ease::Snap);
            self.s.go(e, Dof::RZ, t + late, 0.22, (-d.x).atan2(d.y).to_degrees(), Ease::Snap);
        }
    }

    // ------------------------------------------------------------------------------------------ what can be asked for

    /// `true`, `gentle`, `knows`, `part`, `moved`: one and the same way, that ends sooner, or otherwise.
    fn whole(&mut self) {
        let part = self.j.option == PART;
        let stop = if part { self.o.stop } else { 4 };
        let t = self.seated();
        self.step(t, "traced");
        let t = self.traced(t);
        let t = if part { t } else { self.step(t, "lit"); self.lit_through(t) };
        self.step(t, "drawn");
        let t = self.drawn(t);
        self.step(t, "eyes");
        let mut t = self.looks(t);
        if stop >= 2 { self.step(t, "plates"); t = self.shelled(t); self.step(t, "word"); t = self.speaks(t); }
        if stop >= 3 { self.step(t, "hair"); t = self.haired(t); }
        if stop >= 4 { self.step(t, "painted"); t = self.painted(t); }
        let t = self.thread(t, if part { stop as usize * 2 + 1 } else { 11 });
        let t = self.wakes(t);
        match self.j.option {
            MOVED => self.goes_home(t),
            GENTLE => { let t = self.tips_the_dish(t); self.after(t); }
            _ => { self.after(t); }
        }
    }
    /// The dish is tipped, and what was in it goes down the drain. She sees that it goes on glowing for as long as one can see it.
    fn tips_the_dish(&mut self, t: f32) -> f32 {
        let dish = self.b("dish");
        let cut: Vec<usize> = (0..10).filter(|k| self.o.feels[*k] < 0).take(5).collect();
        if cut.is_empty() { return t; }
        self.sees(t, self.rig.at("dish"));
        self.says(t + 0.2, Voice::Second, "whats_the_matter");
        let a = self.s.go(dish, Dof::RZ, t + 0.6, self.secs(1.1), 74.0, Ease::Oil);
        let floor = FLOOR + 0.10;
        for (i, k) in cut.iter().enumerate() {
            let bead = self.b(&format!("memo{k}"));
            let t = a - 0.3 + 0.12 * i as f32;
            let from = self.place(t - 0.5, Spot::On(bead, Vec3::ZERO));
            self.along_as(bead, t, 0.42, Vec3::new(from.x * 0.5 - 0.02 * i as f32, floor, Z + 0.05 * (i as f32 - 2.0)), Ease::Drop);
            self.sound(t + 0.42, "arm.mill.copy.coin", Spot::On(bead, Vec3::ZERO), 0.35, 0.8 + 0.1 * i as f32);
            self.along_as(bead, t + 0.42, self.secs(0.9), Vec3::new(0.02, floor - 0.02, Z), Ease::Out);
            let q = self.along_as(bead, t + 0.42 + self.secs(0.9), 0.4, Vec3::new(0.0, floor - 0.32, Z), Ease::Drop);
            self.s.go(bead, Dof::Size, q, 0.3, -1.0, Ease::Line);
            self.lamp(&format!("cold{k}"), q, 0.4, 0.0);
        }
        let t = a + self.secs(1.9);
        self.s.go(dish, Dof::RZ, t, 0.7, 0.0, Ease::Soft);
        self.says(t - 0.6, Voice::Victim, "drain");
        t + 0.3
    }

    /// `moved`: what they ask for who want to have the same one, in a new head. The new one is turned to them, and while it says their name the other is put out behind it.
    fn goes_home(&mut self, t: f32) {
        let mut d = self.s.dice.fork("moved");
        for w in 0..2 { let mut h = if w == 0 { self.guide } else { self.maker }; h.t = h.t.max(t); self.s.home(&mut h, 1.2); if w == 0 { self.guide = h } else { self.maker = h } }
        self.beam(t, 1.2, 0.0);
        let t = self.unhooks(t, &mut d);
        let table = self.b("table");
        // ---- a quarter of a turn: the one comes to the front, the other goes into the dark
        let long = self.secs(3.0);
        self.hum(t, long, "arm.on.mill.copy.ringgear", Spot::On(table, Vec3::ZERO), 0.6, 1.0);
        let a = self.s.go(table, Dof::RY, t, long, -90.0, Ease::Oil);
        self.sound(a, "arm.mill.latch", Spot::On(table, Vec3::ZERO), 0.7, 0.8);
        // (facing out: that is not where it was looking)
        self.s.go(self.seat[1], Dof::RY, t, long, 90.0 + TURNED, Ease::Oil);
        self.s.go(self.seat[0], Dof::RY, t, long, 90.0 - TURNED, Ease::Oil);
        self.table = -90.0;
        self.yaw = [90.0 - TURNED, 90.0 + TURNED];
        self.lamp("lamp.her", t + long * 0.3, 1.0, 0.18);
        self.lamp("lamp.too", t + long * 0.3, 1.0, 1.0);
        let you = Spot::At(self.you());
        self.looks_at(1, t + long * 0.6, you);
        // she sees the back of a head that she knows
        self.sees(t + long * 0.5, self.on(1, Vec3::Z * 0.2));
        self.says(a + 0.2, Voice::Staff, "there");
        let words = self.secs(d.range(1.2, 2.6));
        self.says(a + words * 0.5, Voice::Victim, "eleven_seconds");
        // ---- behind it something opens
        let (la, lb) = (self.b("lid.a"), self.b("lid.b"));
        let o = a + self.secs(0.5);
        self.s.go(la, Dof::RX, o, self.secs(1.3), 82.0, Ease::Stalk);
        self.s.go(lb, Dof::RX, o + 0.15, self.secs(1.3), -82.0, Ease::Stalk);
        self.sound(o, "arm.mill.copy.flapdown", Spot::On(la, Vec3::ZERO), 0.4, 1.0);
        self.pads(a, 0.6, [36.0; 2], Ease::Soft);
        // ---- it says their name. And at that word
        let name = a + words + self.secs(2.6);
        self.says(name, Voice::Second, "their_name");
        self.mouths(1, name, 0.7, 3, 0.6);
        self.s.shows(1, name, self.secs(3.0), Feeling::Joy, 0.8);
        let off = name + 0.15;
        self.sees(off - 1.0, you);
        self.s.shows(0, off - 0.8, 0.8, Feeling::Fear, 0.8);
        self.s.power(0, off, 0.10, Some(0.0));
        self.s.power(0, off + 3.0, 0.1, Some(0.0));
        self.lids(off + 0.05, 0.5, [Some(0.30), Some(0.45)]);
        self.s.fight(0, off, 0.2, 0.0);
        self.s.deed(off, Deed::Quiet);
        self.bead(0, off, 0.05, 2);
        self.sound(off, "arm.mill.copy.last", self.on(0, Vec3::ZERO), 0.35, 1.0);
        self.lamp("lamp.her", off, 0.2, 0.05);
        // ---- the fingers let go, the seat tips, and it is gone. One hears it for a while
        let mut x = off + self.secs(0.9);
        for i in 0..2 { self.throat[0].end(&mut self.s, i, x + 0.1 * i as f32, 0.4, [0.0, -0.12, 0.08], 50.0, Ease::Out); }
        self.throat[0].plug(&mut self.s, x, 0.4, -0.07, Ease::Oil);
        for i in 0..3 { self.throat[0].finger(&mut self.s, i, x + 0.1 * i as f32, 0.2, WIDE, Ease::Out); }
        x += self.secs(0.6);
        let seat = self.seat[0];
        let b = self.s.go(seat, Dof::RX, x, self.secs(0.9), 74.0, Ease::In);
        self.s.go(seat, Dof::Z, x, self.secs(0.9), 0.10, Ease::In);
        let mouth = self.rig.at("out.1");
        let c = self.s.perch(0, b - 0.06, 0.34, mouth.off([0.0, 0.04, -0.10]), Quat::from_rotation_x(-1.5), Ease::Drop);
        self.sound(c, "arm.mill.copy.swallow", mouth, 0.7, 1.0);
        self.s.perch(0, c, 0.5, mouth.off([0.0, -0.75, 0.42]), Quat::from_rotation_x(-2.6), Ease::Drop);
        for i in 0..5 { self.sound(c + 0.35 + 0.42 * i as f32, "arm.mill.copy.chute", mouth.off([0.0, -0.8, 0.4]), 0.55 - 0.09 * i as f32, 0.95 - 0.06 * i as f32); }
        self.s.deed(c + 0.5, Deed::Pass(1));
        self.s.go(la, Dof::RX, c + 0.7, 0.5, 0.0, Ease::Snap);
        self.s.go(lb, Dof::RX, c + 0.7, 0.5, 0.0, Ease::Snap);
        self.sound(c + 1.1, "arm.mill.copy.flapdown", Spot::On(la, Vec3::ZERO), 0.5, 0.9);
        self.s.go(seat, Dof::RX, c + 1.2, 1.2, 0.0, Ease::Soft);
        self.s.go(seat, Dof::Z, c + 1.2, 1.2, 0.0, Ease::Soft);
        // ---- it has heard something, and does not know what
        self.looks_at(1, c + 0.7, Spot::at([0.7, 1.7, 0.4]));
        self.looks_at(1, c + 1.9, you);
        self.says(c + 2.2, Voice::Second, "what_was_that");
        self.says(c + 3.6, Voice::Staff, "nothing");
        for i in 0..3 { self.throat[1].finger(&mut self.s, i, c + 3.0 + 0.2 * i as f32, 0.24, WIDE, Ease::Snap); }
        self.s.deed(c + 4.0, Deed::Serve(0));
        self.s.end(c + self.secs(5.5));
    }

    /// `other`: into a head of another make. There is one lying there. The ball goes over her, and the tool finds nothing where her lip is.
    fn other(&mut self) {
        let mut d = self.s.dice.fork("other");
        let t = self.seated();
        let seat = self.seat[1];
        // ---- the neck comes up out of the pot with nobody on it
        self.lamp("lamp.pot", t, 1.0, 1.0);
        let pot = Spot::at([-X, BRIM, Z]);
        self.sees(t, pot);
        let swell = self.b("swell");
        self.s.go(swell, Dof::Size, t, 0.8, 0.3, Ease::Soft);
        self.s.go(swell, Dof::Size, t + 0.9, 0.2, -1.0, Ease::Out);
        self.sound(t + 0.9, "arm.mill.copy.pot", pot, 0.6, 1.0);
        self.s.fx(t + 0.9, 3.0, Fx::Oil, Spot::On(seat, Vec3::new(0.0, -0.05, -0.10)), [0.0, -1.0, 0.0], 0.9);
        let a = self.s.go(seat, Dof::Y, t + 0.7, self.secs(3.0), 0.0, Ease::Oil);
        self.yaw[1] = -LOOK;
        self.s.go(seat, Dof::RY, t + 0.7, self.secs(3.0), -LOOK, Ease::Soft);
        let pb = self.b("pot");
        self.s.go(pb, Dof::Y, a, self.secs(1.3), -SINKS, Ease::Oil);
        self.s.go(self.b("oil"), Dof::Y, a, self.secs(1.3), -0.03, Ease::Soft);
        self.nobody(t + 0.7);
        // ---- the empty one lies on the drum, whole, with its face up; two hands bring it, as one carries something asleep
        let drum = self.b("drum");
        let c = self.middle(1);
        let (from, lie) = self.asleep();
        self.s.power(1, 0.0, 0.0, Some(0.0));
        for e in 0..2 { self.s.lid(1, e, 0.0, 0.0, Some(0.35)); }
        let came = self.brings(t, 0.0, self.secs(1.0));
        let mut got = came;
        for w in 0..2 {
            let q = if w == 0 { 1.0f32 } else { -1.0 };
            let mut h = self.sew[w];
            h.t = h.t.max(t + 0.3);
            let at = Spot::Thing(0, c + Vec3::new(q * self.big[1].x * 0.5, 0.0, 0.02));
            self.s.point(&h, Way::Dir(Vec3::new(-q * 0.5, -0.9, 0.3)), 0.5);
            self.s.open(&h, 0.8, 0.3, Ease::Out);
            self.s.to(&mut h, at.off([q * 0.08, 0.10, 0.0]), self.secs(1.2), Ease::Snap);
            self.s.to(&mut h, at, 0.3, Ease::Soft);
            self.s.open(&h, 0.1, 0.15, Ease::Hit);
            self.s.wait(&mut h, 0.2);
            self.sew[w] = h;
            got = got.max(h.t);
        }
        let got = got.max(a - self.secs(0.8));
        let up = self.secs(0.8);
        let fly = self.secs(2.2);
        let ring = Spot::On(seat, Vec3::Y * 0.10);
        for i in 0..PIECES as u8 + 5 {
            self.s.lay(i, got, up, Spot::On(drum, from + Vec3::Y * 0.26), lie, Ease::Soft, [0.0; 3]);
            self.s.lay(i, got + up, fly, ring, Quat::from_rotation_z(0.05), Ease::Soft, [0.0, 0.30, -0.10]);
            self.s.lay(i, got + up + fly + 0.2, 0.35, Spot::On(seat, Vec3::ZERO), Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        }
        let on = got + up + fly + 0.55;
        for w in 0..2 { let mut h = self.sew[w]; let q = if w == 0 { 1.0f32 } else { -1.0 }; self.s.point(&Hand { t: got + up, ..h }, self.way(1, Vec3::new(-q * 0.6, -0.8, 0.0)), fly); h.t = on + 0.3; self.s.open(&h, 0.8, 0.2, Ease::Out); self.s.home(&mut h, 1.0); self.sew[w] = h; }
        self.somebody(on);
        self.sees(got + up, self.on(1, Vec3::ZERO));
        self.sound(on, "arm.mill.head.key", Spot::On(seat, Vec3::ZERO), 0.7, 0.9);
        self.s.deed(on, Deed::Fit(0));
        self.says(got + up + fly * 0.6, Voice::Victim, "another");
        let g = grip(&Mind { size: self.big[1], class: self.kind, ..self.m });
        for i in 0..3 { let e = self.throat[1].finger(&mut self.s, i, on + 0.15 + 0.2 * i as f32, 0.2, g[i], Ease::Hit); self.sound(e, "arm.mill.head.finger", Spot::On(seat, Vec3::ZERO), 0.4, 0.8 + 0.1 * i as f32); }
        self.guide.t = self.guide.t.max(on - self.secs(0.8));
        self.maker.t = self.maker.t.max(on - self.secs(0.8));
        // ---- it is measured for it. The hand over there does what this one does, on a face that is not the same
        self.step(on + self.secs(0.3), "traced");
        let t = self.traced(on + self.secs(0.3));
        self.says(t - 1.2, Voice::Staff, "does_not_match");
        // the tool feels about for a lip, and there is none; so it draws a line where one would be
        let mt = self.maker.t;
        self.turret(mt, BRUSH);
        self.wets(self.maker.t, 3);
        let q = d.sign();
        for (k, (u, v)) in [(-0.26f32 * q, -0.47f32), (0.0, -0.43), (0.26 * q, -0.47), (0.0, -0.55), (-0.26 * q, -0.47)].into_iter().enumerate() { let p = self.front(u, v); let l = self.secs(if k == 0 { 0.8 } else { 0.42 }); self.both(p, 0.0, l, Ease::Soft); }
        self.sound(self.maker.t, "arm.mill.copy.brush", self.on(1, Vec3::NEG_Z * 0.2), 0.3, 1.0);
        self.s.deed(self.maker.t, Deed::Fit(COATS as u8 + 4));
        self.off_it(0.14);
        self.s.power(1, self.maker.t, 0.2, Some(0.25));
        let t = self.wires(1, self.maker.t);
        let t = self.thread(t + 0.4, 11);
        for e in 0..2 { self.s.lid(1, e, t - 0.5, 0.2, Some(0.35)); }
        let t = self.wakes(t);
        // ---- it looks for its face, with its eyes, and does not find it. The drum has a glass for that
        let (arm, glass) = (self.b("mirror"), self.b("mirror.glass"));
        self.looks_at(1, t, self.on(1, Vec3::new(0.0, -0.6, -0.4)));
        self.looks_at(1, t + 0.7, self.on(1, Vec3::new(0.7, -0.2, -0.5)));
        self.says(t + 0.5, Voice::Second, "mirror");
        let mut b = self.brings(t + 0.6, self.drum + HANDY + 150.0, self.secs(1.0));
        b = self.s.go(arm, Dof::RX, b - 0.3, self.secs(1.1), 0.0, Ease::Stalk);
        self.s.go(glass, Dof::RY, b - 0.8, 0.7, d.range(-14.0, 14.0), Ease::Soft);
        self.looks_at(1, b - 0.3, Spot::On(glass, Vec3::new(0.0, -0.24, 0.0)));
        self.s.shows(1, b + 0.6, self.secs(2.2), Feeling::Surprise, 0.8);
        self.s.shows(1, b + 0.6 + self.secs(2.2), self.secs(2.0), Feeling::Grief, 0.8);
        self.sees(b, self.on(1, Vec3::NEG_Z * 0.15));
        self.says(b + self.secs(1.8), Voice::Second, "not_mine");
        self.says(b + self.secs(3.4), Voice::Victim, "not_mine");
        let e = b + self.secs(4.6);
        self.s.go(arm, Dof::RX, e, self.secs(1.0), -84.0, Ease::Soft);
        self.after(e + 0.3);
    }

    /// `voice`: nobody comes out of the pot. A box does, the size of a fist, and is taught nine sentences. She hears them for ever.
    fn voice(&mut self) {
        let mut d = self.s.dice.fork("voice");
        let t = self.seated();
        let seat = self.seat[1];
        let boxed = self.b("box");
        for i in 0..3u8 { self.s.size(i, -0.02, 0.01, 0.0, Ease::Line); }
        self.s.go(boxed, Dof::Size, 0.01, 0.01, 0.0, Ease::Line);
        self.s.go(self.b("box.lamp"), Dof::Size, 0.01, 0.01, 0.0, Ease::Line);
        // ---- one waits for a face. It is a box
        let pot = Spot::at([-X, BRIM, Z]);
        self.lamp("lamp.pot", t, 1.0, 1.0);
        self.sees(t, pot);
        let swell = self.b("swell");
        self.s.go(swell, Dof::Size, t + 0.2, 1.0, 0.7, Ease::Soft);
        self.s.go(swell, Dof::Size, t + 1.4, 0.15, -1.0, Ease::Out);
        self.sound(t + 1.4, "arm.mill.copy.tear", pot, 0.6, 1.4);
        self.s.fx(t + 1.4, self.secs(4.0), Fx::Oil, Spot::On(boxed, Vec3::Y * 0.05), [0.0, -1.0, 0.0], 0.9);
        self.yaw[1] = -LOOK;
        self.s.go(seat, Dof::RY, t + 0.5, 1.0, -LOOK, Ease::Line);
        let a = self.s.go(seat, Dof::Y, t + 1.1, self.secs(3.2), 0.0, Ease::Oil);
        self.s.go(self.b("pot"), Dof::Y, a, self.secs(1.3), -SINKS, Ease::Oil);
        self.s.go(self.b("oil"), Dof::Y, a, self.secs(1.3), -0.03, Ease::Soft);
        self.somebody(a);
        self.says(a - 0.8, Voice::Victim, "only_a_box");
        // ---- the needle, three places only: what moves a mouth
        let t = self.throat_only(a - self.secs(1.0), &mut d);
        // ---- nine sentences: hers, as she says them at work
        self.step(t, "word");
        let grille = Spot::On(boxed, Vec3::new(0.0, 0.09, -0.05));
        let mut h = self.sew[0];
        h.t = h.t.max(t);
        self.s.point(&h, self.way(1, Vec3::new(-0.5, -1.0, 0.1)), 0.5);
        self.s.to(&mut h, Spot::On(boxed, Vec3::new(0.040, 0.186, 0.0)), self.secs(0.9), Ease::Snap);
        let mut x = h.t.max(t);
        let mut m = self.maker;
        m.t = m.t.max(t - 1.0);
        self.maker = m;
        self.turret(m.t, LENS);
        let mut m = self.maker;
        self.s.point(&m, Way::To(grille), 0.6);
        self.s.to(&mut m, grille.off([0.0, 0.06, -0.30]), self.secs(1.2), Ease::Soft);
        self.lamp("lens", m.t - 0.4, 0.3, 0.45);
        self.maker = m;
        let reeds = self.lit("box.lamp");
        let mut pitch = 0.62;
        // (in the glass there is a mouth, and what comes out of it, to this side and to that)
        self.begun = x - 0.6;
        let lip = self.b("draw6");
        self.s.go(lip, Dof::Size, x - 0.5, 0.01, 0.0, Ease::Line);
        let mut v = self.s.dice.fork("tones");
        for i in 0..9 {
            let quick = 1.0 - 0.055 * i as f32;
            // she says it
            let say = self.secs(d.range(0.9, 1.4)) * quick;
            self.says(x, Voice::Victim, "sentence");
            self.mouths(0, x, say, d.int(4, 7) as usize, 0.6);
            self.sees(x, if i % 3 == 2 { Spot::At(self.you()) } else { grille });
            // and it says it
            let r = x + say + self.secs(0.25) * quick;
            if i >= 3 { pitch = 1.0 } else { pitch += (1.0 - pitch) * 0.55 }
            self.sound(r, "arm.mill.copy.reed", grille, 0.6, pitch);
            self.says(r, Voice::Second, "sentence");
            self.s.lamp(reeds, r, 0.04, 1.0);
            self.s.lamp(reeds, r + say * 0.9, 0.1, 0.15);
            self.s.go(boxed, Dof::Y, r, 0.05, 0.003, Ease::Out);
            self.s.go(boxed, Dof::Y, r + 0.08, 0.1, 0.0, Ease::Soft);
            let mut n = r + say + self.secs(0.2) * quick;
            if i < 3 {
                let mut q = h;
                q.t = q.t.max(n);
                let turn = self.secs(0.4);
                let was = self.maker_roll(&q);
                self.s.roll(&q, was + d.range(60.0, 140.0), turn, Ease::Notch(3));
                self.hum(q.t, turn, "arm.on.mill.copy.screw", grille, 0.3, 1.2);
                self.s.wait(&mut q, turn);
                h = q;
                n = q.t + 0.1;
            }
            self.tone(0, x, say, n - x - 0.06, &mut v);
            self.tone(if i == 0 { 1 } else if i < 3 { 2 } else { 3 }, r, say, n - r - 0.06, &mut v);
            self.s.deed(r + say, Deed::Bead(i as u8));
            if i == 5 { self.s.shows(0, r, say, Feeling::Grief, 0.6); }
            x = n;
        }
        self.s.lamp(reeds, x, 0.1, 1.0);
        self.sew[0] = h;
        // ---- she says something that is not one of the nine. It says nothing
        self.says(x + 0.4, Voice::Victim, "answer_me");
        self.mouths(0, x + 0.4, 0.8, 4, 0.5);
        self.sees(x + 0.4, grille);
        let e = x + self.secs(3.2);
        // (and that side of the glass stays dark)
        self.tone(0, x + 0.4, 0.8, e - x - 0.9, &mut v);
        self.s.go(lip, Dof::Size, e, 0.01, -1.0, Ease::Line);
        self.s.lamp(reeds, e - 0.8, 0.2, 0.15);
        let mut h = self.sew[0];
        h.t = h.t.max(e - 0.4);
        self.s.home(&mut h, 0.9);
        self.sew[0] = h;
        for w in 0..2 { let mut h = if w == 0 { self.guide } else { self.maker }; h.t = h.t.max(e - 0.4); self.s.home(&mut h, 1.0); if w == 0 { self.guide = h } else { self.maker = h } }
        self.lamp("lens", e - 0.4, 0.3, 0.05);
        self.beam(e - 0.3, 1.0, 0.0);
        // ---- the pads open. The box is held out to whoever ordered it
        self.pads(e, 0.7, [36.0; 2], Ease::Soft);
        self.turns(1, e + 0.2, self.secs(1.2), -OFFERED[0], Ease::Oil);
        self.turns(0, e + 0.6, self.secs(1.2), OFFERED[0], Ease::Oil);
        let q = e + self.secs(1.8);
        self.sound(q, "arm.mill.copy.reed", grille, 0.5, 1.0);
        self.says(q, Voice::Second, "sentence");
        self.s.deed(q, Deed::Serve(1));
        self.s.end(q + self.secs(2.2));
    }
    /// Three contacts, for a voice.
    fn throat_only(&mut self, t: f32, d: &mut Dice) -> f32 {
        let mut n = self.nurse;
        n.t = n.t.max(t);
        let rod = self.b("rod");
        self.s.go(rod, Dof::RX, n.t, 0.45, 0.0, Ease::Snap);
        self.s.open(&n, 0.0, 0.3, Ease::Snap);
        let arc = self.lit("rod.arc");
        for (i, p) in [self.front(-0.40, -0.62), self.front(0.40, -0.62), self.front(0.0, -0.84)].into_iter().enumerate() {
            self.s.point(&n, self.way(0, Self::into(p.n)), 0.3);
            self.s.to(&mut n, self.on(0, p.p + p.n * 0.11), self.secs(if i == 0 { 1.0 } else { 0.4 }), Ease::Stalk);
            self.s.to(&mut n, self.on(0, p.p + p.n * 0.054), 0.10, Ease::Hit);
            let t = n.t;
            self.s.go(self.b("rod.arc"), Dof::Size, t, 0.02, 0.0, Ease::Line);
            self.s.lamp(arc, t, 0.02, 1.0);
            self.s.fx(t, 0.14, Fx::Crackle, self.on(0, p.p), [0.0, 0.2, -1.0], 0.5);
            self.sound(t, "arm.mill.copy.relay", self.on(0, p.p), 0.45, 0.9 + 0.1 * i as f32);
            self.hurts(t, 0.05 + 0.10 * self.j.cruel);
            let hold = self.secs(0.5);
            for z in 0..3 { self.s.lips(0, t + z as f32 * hold / 3.0, 0.05, Some(if z % 2 == 0 { 0.8 } else { 0.1 })); }
            self.s.lips(0, t + hold, 0.08, Some(0.0));
            self.scribbles(t + 0.1, hold, 12.0);
            self.s.wait(&mut n, hold);
            self.s.lamp(arc, n.t, 0.03, 0.0);
            self.s.go(self.b("rod.arc"), Dof::Size, n.t, 0.02, -1.0, Ease::Line);
            self.s.to(&mut n, self.on(0, p.p + p.n * 0.11), 0.15, Ease::Out);
        }
        self.s.go(rod, Dof::RX, n.t, 0.4, 158.0, Ease::Snap);
        let t = n.t;
        self.s.home(&mut n, 1.0);
        self.nurse = n;
        let _ = d;
        t + 0.2
    }

    /// `turn`: the light goes out, the table goes round, the light comes on. Two tickets are hung up as they please. Nobody can say any more which is which but the two, and nobody asks them.
    fn round(&mut self) {
        let mut d = self.s.dice.fork("round");
        // (both sit there as they were left)
        let table = self.b("table");
        self.s.set(table, Dof::RY, 0.0);
        self.s.set(self.seat[1], Dof::Y, 0.0);
        self.s.set(self.b("pot"), Dof::Y, -SINKS);
        for w in 0..2 {
            self.throat[w].mine(&mut self.s);
            let g = grip(&self.m);
            for i in 0..3 { self.throat[w].finger(&mut self.s, i, 0.0, 0.0, WIDE, Ease::Line); self.throat[w].finger(&mut self.s, i, 0.4 + 0.15 * i as f32, 0.2, g[i], Ease::Hit); }
            self.bead(w, 0.0, 0.0, 0);
            self.s.perch(w as u8, 0.0, 0.0, Spot::On(self.seat[w], Vec3::ZERO), Quat::IDENTITY, Ease::Line);
            self.s.fight(w as u8, 0.0, 0.1, 0.4);
            self.s.set(self.seat[w], Dof::RY, if w == 0 { OFFERED[0] } else { -OFFERED[0] });
        }
        self.lamp("lamp.pot", 0.0, 0.0, 0.0);
        self.lamp("lamp.too", 0.0, 0.0, 1.0);
        self.lamp("lamp.her", 0.0, 0.0, 1.0);
        self.s.sees(0, 0.0, Some(self.on(1, Vec3::NEG_Z * 0.2)));
        self.looks_at(1, 0.0, self.on(0, Vec3::NEG_Z * 0.2));
        self.says(0.5, Voice::Staff, "turn");
        // ---- out, one after the other; the last thing one sees is two pairs of eyes
        let t = self.secs(d.range(1.2, 2.0));
        let mut k = ["lamp.her", "lamp.too"];
        if d.chance(0.5) { k.swap(0, 1); }
        self.lamp(k[0], t, 0.08, 0.0);
        self.lamp(k[1], t + 0.35, 0.08, 0.0);
        self.sound(t, "arm.mill.copy.switch", Spot::at([0.0, 2.0, -1.4]), 0.7, 1.0);
        self.sound(t + 0.35, "arm.mill.copy.switch", Spot::at([0.0, 2.0, -1.4]), 0.7, 0.9);
        for w in 0..2u8 { let a = t + 0.9 + 0.4 * w as f32; self.s.power(w, a, 0.05, Some(1.0)); self.s.power(w, a + 0.4, 0.3, Some(0.0)); for e in 0..2 { self.s.lid(w, e, a, 0.05, Some(1.0)); self.s.lid(w, e, a + 0.4, 0.3, Some(0.0)); } self.bead(w as usize, a, 0.2, 3); }
        // ---- once and a half, or twice. One hears it, and nothing else
        let twice = d.chance(0.5);
        let to = if twice { 720.0 } else { 540.0 } * d.sign();
        let a = t + 1.9;
        let long = self.secs(5.6);
        self.hum(a, long, "arm.on.mill.copy.ringgear", Spot::On(table, Vec3::ZERO), 0.7, 1.1);
        let b = self.s.go(table, Dof::RY, a, long, to, Ease::Oil);
        self.sound(b, "arm.mill.latch", Spot::On(table, Vec3::ZERO), 0.7, 0.8);
        // (and once more back, a little, so that whoever has counted has counted wrong)
        let b = if d.chance(0.4) { let q = self.s.go(table, Dof::RY, b + 0.4, 1.3, to - 180.0 * to.signum(), Ease::Oil); self.s.go(table, Dof::RY, q + 0.3, 1.3, to, Ease::Oil) } else { b };
        // the seats stand as they ought to from the front, whichever is on which side now
        // ---- the tickets are hung up as somebody pleases
        for (i, n) in ["ticket0", "ticket1"].into_iter().enumerate() {
            let k = self.b(n);
            let other = d.chance(0.5);
            self.s.go(k, Dof::RY, b - 1.2 + 0.2 * i as f32, 0.8, if (i == 1) != other { 180.0 } else { 0.0 }, Ease::Snap);
        }
        let on = b + self.secs(0.8);
        self.lamp("lamp.her", on, 0.06, 1.0);
        self.lamp("lamp.too", on + 0.25, 0.06, 1.0);
        self.sound(on, "arm.mill.copy.switch", Spot::at([0.0, 2.0, -1.4]), 0.8, 1.0);
        let you = Spot::At(self.you());
        for w in 0..2u8 {
            self.s.power(w, on, 0.1, Some(1.0));
            for e in 0..2 { self.s.lid(w, e, on + 0.1, 0.15, Some(1.0)); }
            self.bead(w as usize, on, 0.1, 0);
            self.looks_at(w, on + 0.2, you);
            self.looks_at(w, on + self.secs(1.6), self.on(1 - w as usize, Vec3::NEG_Z * 0.2));
        }
        self.says(on + 0.8, Voice::Victim, "i_am");
        self.says(on + 0.8, Voice::Second, "i_am");
        self.says(on + self.secs(2.4), Voice::Staff, "take_one");
        self.s.deed(on + 0.5, Deed::Serve(2));
        self.s.end(on + self.secs(3.4));
    }
}

const _: P3 = GATE;

#[cfg(test)]
mod tests {
    use super::*;

    /// What stands on the form comes back out of one number as it went in.
    #[test]
    fn an_order_can_be_written_as_one_number() {
        for n in 0..200u32 {
            let o = Order { stop: (n % 4) as u8 + 1, was: n % 3 == 0, feels: std::array::from_fn(|i| ((n * 7 + i as u32 * 5) / 3 % 3) as i8 - 1) };
            let m = o.much();
            assert!(m >= 4.0 && m < 2f32.powi(24), "{m}");
            assert_eq!(Order::read(m, &mut Dice::new(1)), o);
        }
    }
    fn job(option: u8, seed: u64) -> Job {
        Job { option, seed, has: 1, tall: 1.6, grade: 4, awake: true, cruel: seed as f32 / 7.0, much: 0.5, mind: Mind { there: true, on: true, class: 2, fear: 0.3, size: Vec3::new(0.36, 0.38, 0.37), ..Default::default() }, ..Default::default() }
    }
    /// Whatever has been asked for, all that is owed is done, once, in the right order: there is somebody before there is anything to remember, and it wakes last.
    #[test]
    fn nobody_wakes_before_there_is_somebody() {
        let rig = MAKE.rig(&Spec::default());
        for option in [TRUE, GENTLE, KNOWS, OTHER, PART, MOVED] {
            for seed in 0..12 {
                let s = score(&rig, &Spec::default(), &job(option, seed));
                let at = |f: &dyn Fn(Deed) -> bool| s.cues.iter().filter(|c| matches!(c.what, What::Deed(d) if f(d))).map(|c| c.t).collect::<Vec<_>>();
                let (begin, copy) = (at(&|d| d == Deed::Begin), at(&|d| d == Deed::Copy));
                assert!(begin.len() == 1 && copy.len() == 1, "{option} {seed}: {} begin, {} wake", begin.len(), copy.len());
                let beads = at(&|d| matches!(d, Deed::Bead(_) | Deed::Cut(_)));
                let want = if option == PART { Order::read(0.5, &mut Dice::new(0)).stop as usize * 2 + 1 } else { 11 };
                assert_eq!(beads.len(), want, "{option} {seed}");
                assert!(beads.iter().all(|t| *t > begin[0] && *t < copy[0]), "{option} {seed}: a memory is late");
                assert!(option == MOVED || at(&|d| d == Deed::Quiet).is_empty(), "{option} {seed}: nobody was to be put out");
                assert!((60.0..215.0).contains(&s.long), "{option} {seed}: it takes {:.0} s", s.long);
            }
        }
    }
    /// At the moment itself nothing moves but the two of them: no arm, no wheel, no drum, and nothing is heard.
    #[test]
    fn once_in_its_life_it_stands_still() {
        let rig = MAKE.rig(&Spec::default());
        for seed in 0..6 {
            let s = score(&rig, &Spec::default(), &job(TRUE, seed));
            let copy = s.cues.iter().find(|c| c.what == What::Deed(Deed::Copy)).expect("it wakes").t;
            let at = |t: f32| { let mut p = rig.still(); s.pose(&mut p, t); rig.solve(&p, &[]) };
            let (a, b) = (at(copy - 1.6), at(copy - 0.2));
            for (i, (x, y)) in a.bones.iter().zip(&b.bones).enumerate() {
                let n = &rig.bones[i].name;
                if n.starts_with("rib") || n == "pane" || n == "sweep" { continue; }
                assert!(x.translation.distance(y.translation) < 0.004, "{seed}: {n} moves");
            }
            assert!(s.hums.iter().all(|h| h.t + h.long < copy - 1.2 || h.t > copy || h.loud[0] == 0.0), "{seed}: something goes on humming");
        }
    }
    /// Four of a kind differ in what one sees: how long they take, in what order it goes over her, what is done twice.
    #[test]
    fn no_two_are_alike() {
        let rig = MAKE.rig(&Spec::default());
        let v: Vec<Score> = (0..6).map(|i| score(&rig, &Spec::default(), &job(TRUE, 40 + i))).collect();
        for i in 0..v.len() { for k in i + 1..v.len() {
            assert!((v[i].long - v[k].long).abs() > 0.05, "{i} and {k} take as long");
            let kind = |s: &Score| s.cues.iter().take(120).map(|c| format!("{:?}", c.what)).collect::<Vec<_>>();
            assert!(kind(&v[i]) != kind(&v[k]), "{i} and {k} are the same");
        } }
    }
}
