//! Whoever is in the machine, as the machine sees them: where their joints are at this moment, and what is still on them.
//!
//! The game fills in a [`Body`] from the real pose of the real android ([`Body::at`] is a joint, x towards their right hand, y up along them, z
//! behind them: they look along -z). A machine says how it holds them ([`Held`]): where their seat is, which of their joints are pinned
//! and where. The game bends them accordingly, and they pull against it.
//!
//! [`Figure`] bends somebody without the game, for pictures and tests: a stand-in made of boxes, or a real android that has been written
//! to a file (`doll.rs`).

use crate::kit::across;
use glam::{Affine3A, Mat3, Quat, Vec3};

macro_rules! joints {
    ($($(#[$doc:meta])* $id:ident),*) => {
        /// A joint, or a place that machines want to know of. `L` is their own left, at -x.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum J { $($(#[$doc])* $id),* }
        impl J { pub const ALL: &'static [J] = &[$(J::$id),*]; }
    };
}
joints! {
    /** the bottom of the spine */ Seat, Chest, Neck, /** the middle of the head */ Head, /** between the eyes, on the skin */ Face,
    ShoulderL, ElbowL, WristL, HandL, ShoulderR, ElbowR, WristR, HandR,
    HipL, KneeL, AnkleL, HipR, KneeR, AnkleR
}
pub const NJ: usize = J::ALL.len();

/// What can be taken off somebody, as the game numbers it (`droid::Seat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Part { Head, Torso, ArmL, ArmR, LegL, LegR }
impl Part {
    pub const ALL: [Part; 6] = [Part::Head, Part::Torso, Part::ArmL, Part::ArmR, Part::LegL, Part::LegR];
    pub const LIMBS: [Part; 4] = [Part::ArmL, Part::ArmR, Part::LegL, Part::LegR];
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }
    /// The joint it is on by.
    pub const fn root(self) -> J {
        match self { Part::Head => J::Neck, Part::Torso => J::Chest, Part::ArmL => J::ShoulderL, Part::ArmR => J::ShoulderR, Part::LegL => J::HipL, Part::LegR => J::HipR }
    }
    /// Half way along it, and its far end.
    pub const fn mid(self) -> J {
        match self { Part::Head => J::Head, Part::Torso => J::Chest, Part::ArmL => J::ElbowL, Part::ArmR => J::ElbowR, Part::LegL => J::KneeL, Part::LegR => J::KneeR }
    }
    pub const fn end(self) -> J {
        match self { Part::Head => J::Face, Part::Torso => J::Seat, Part::ArmL => J::WristL, Part::ArmR => J::WristR, Part::LegL => J::AnkleL, Part::LegR => J::AnkleR }
    }
    /// -1 on their left, 1 on their right, 0 in the middle.
    pub const fn side(self) -> f32 {
        match self { Part::ArmL | Part::LegL => -1.0, Part::ArmR | Part::LegR => 1.0, _ => 0.0 }
    }
    pub const fn arm(self) -> bool {
        matches!(self, Part::ArmL | Part::ArmR)
    }
    /// What it is a part of, by its joint.
    pub const fn of(j: J) -> Part {
        match j {
            J::Seat | J::Chest => Part::Torso, J::Neck | J::Head | J::Face => Part::Head,
            J::ShoulderL | J::ElbowL | J::WristL | J::HandL => Part::ArmL, J::ShoulderR | J::ElbowR | J::WristR | J::HandR => Part::ArmR,
            J::HipL | J::KneeL | J::AnkleL => Part::LegL, J::HipR | J::KneeR | J::AnkleR => Part::LegR,
        }
    }
}
pub const WHOLE: u8 = 63;

#[derive(Clone, Debug)]
pub struct Body {
    pub at: [Affine3A; NJ],
    /// which parts are on (`Part::bit`)
    pub has: u8,
    /// how tall they stand whole, in metres
    pub tall: f32,
}
impl Default for Body {
    fn default() -> Body {
        Figure::new(1.7).pose(&Held { seat: Affine3A::from_translation(Vec3::Y * 0.8), ..Default::default() }, 0.0)
    }
}
impl Body {
    pub fn at(&self, j: J) -> Affine3A {
        self.at[j as usize]
    }
    pub fn pos(&self, j: J) -> Vec3 {
        self.at[j as usize].translation.into()
    }
    pub fn has(&self, p: Part) -> bool {
        self.has & p.bit() != 0
    }
}

/// How a machine holds somebody at a moment.
#[derive(Clone, Debug, Default)]
pub struct Held {
    /// where the bottom of their spine is, and which way they sit: y up along the back, -z where they look
    pub seat: Affine3A,
    /// joints that are held fast: where, and how fast, 0..1
    pub pins: Vec<(J, Vec3, f32)>,
    /// how much life is left in what is not held: 0 hangs like washing .. 1 fights
    pub fight: f32,
    /// what they cannot help looking at
    pub sees: Option<Vec3>,
    /// how far they have been folded up, 0..1: for whatever presses
    pub fold: f32,
    /// what is being done to the shape of them just now (`squash.rs`)
    pub crush: Option<Crush>,
    /// `seat` is the end of their neck and not the bottom of their spine: a head by itself
    pub neck: bool,
    /// they have been pressed long ago, and are a block, half as wide as this; `seat` is its middle, and their face looks out in front. 0: they are not
    pub block: f32,
    /// what is being done to their face
    pub mask: Mask,
    /// they are nobody, but a casting in the shape of the first of those in it, as far as these parts go (`Part::bit`), and so hot, 0 cold .. 1 white; below nought nothing has
    /// been poured yet, and nothing is to be seen ([`crate::score::Score::casting`])
    pub iron: Option<(u8, f32)>,
    /// how far their hands are shut, left and right, 0 open .. 1 a fist; `None`: as they like
    pub fist: [Option<f32>; 2],
    /// parts in which nothing hears them any more (`Part::bit`): those hang, whatever the rest of them does
    pub numb: u8,
    /// how high the floor is that they have under their feet, if there is one: a foot that is pinned close to it stands on it, flat; any other hangs
    pub floor: Option<f32>,
}

/// A feeling that is put on a face from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feeling { Joy, Fear, Grief, Anger, Pain, Surprise, Nothing }
/// What a machine does to a face: hooks at the lids, wires at the corners of the mouth, current. Whatever is `None` is left to whoever it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mask {
    /// how far the lids are open, 0 .. 1.2, theirs left and right
    pub lid: [Option<f32>; 2],
    /// the corners of the mouth, -1 .. 1
    pub smile: Option<f32>,
    /// how brightly the eyes burn: 1 as always, 2 white, 0 out
    pub power: Option<f32>,
    pub gaze: Option<Vec3>,
    pub show: Option<(Feeling, f32)>,
    /// the lips move with something somebody else says
    pub lips: Option<f32>,
    /// eyes and lids do whatever those of somebody else in it do (which of them, as they are handed to the machine)
    pub like: Option<u8>,
    /// a lamp behind the skull: how much of what is inside shows through the shell, 0 .. 1
    pub through: Option<f32>,
}

/// Walls, jaws or heat at a moment: how much of somebody's shape they have taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crush {
    /// the middle of the chamber, and which way it stands
    pub room: Affine3A,
    /// half the size of the chamber when it began, and half the way between its walls now
    pub from: Vec3,
    pub now: Vec3,
    /// how far whatever is in it has been driven into the corners, 0..1
    pub fill: f32,
    /// jaws and rolls: above this height of the chamber they stand open, so many metres wider for every metre up; below it nothing is left that could be seen
    pub nip: Option<(f32, f32)>,
    /// how hot, 0..1, and up to which height of the chamber it has run
    pub heat: f32,
    pub line: f32,
    /// rolls: whatever has gone through is still there below them, as flat as they stand (jaws eat it)
    pub through: bool,
    /// and they have teeth: it hangs down in ribbons so broad, metres; nought for none
    pub torn: f32,
}

/// Where somebody's joints are when they stand with their arms down, in metres, feet at nought.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub tall: f32,
    pub at: [Vec3; NJ],
}
impl Build {
    /// An ordinary one, so tall.
    pub fn of(tall: f32) -> Build {
        let t = tall / 1.65;
        let mut at = [Vec3::ZERO; NJ];
        let mut set = |j: J, x: f32, y: f32, z: f32| at[j as usize] = Vec3::new(x, y, z) * t;
        set(J::Seat, 0.0, 0.772, 0.006);
        set(J::Chest, 0.0, 1.034, 0.010);
        set(J::Neck, 0.0, 1.208, 0.012);
        set(J::Head, 0.0, 1.45, 0.012);
        set(J::Face, 0.0, 1.45, -0.165);
        for (s, a, l) in [(-1.0, [J::ShoulderL, J::ElbowL, J::WristL, J::HandL], [J::HipL, J::KneeL, J::AnkleL]), (1.0, [J::ShoulderR, J::ElbowR, J::WristR, J::HandR], [J::HipR, J::KneeR, J::AnkleR])] {
            for (j, y) in a.into_iter().zip([1.153, 0.903, 0.694, 0.627]) { set(j, s * 0.206, y, 0.0); }
            for (j, y) in l.into_iter().zip([0.735, 0.355, 0.081]) { set(j, s * 0.106, y, 0.0); }
        }
        Build { tall, at }
    }
    pub fn pos(&self, j: J) -> Vec3 {
        self.at[j as usize]
    }
    pub fn from(&self, a: J, b: J) -> Vec3 {
        self.pos(b) - self.pos(a)
    }
    pub fn long(&self, a: J, b: J) -> f32 {
        self.from(a, b).length()
    }
}

/// Somebody who is bent the way a machine holds them.
#[derive(Clone, Debug)]
pub struct Figure {
    pub build: Build,
    pub has: u8,
}
impl Figure {
    pub fn new(tall: f32) -> Figure {
        Figure { build: Build::of(tall), has: WHOLE }
    }
    /// Bend them.
    pub fn pose(&self, h: &Held, now: f32) -> Body {
        if h.block > 0.0 {
            let mut at = [h.seat; NJ];
            at[J::Face as usize] = h.seat * Affine3A::from_translation(Vec3::NEG_Z * h.block);
            return Body { at, has: self.has, tall: h.block * 2.0 };
        }
        if h.neck {
            // (only a head: it looks about, and that is all it does)
            let mut b = self.piece(Part::Head).moved(h.seat);
            let (up, n) = (h.seat.transform_vector3(Vec3::Y).normalize_or(Vec3::Y), b.pos(J::Neck));
            let back = h.seat.transform_vector3(Vec3::Z).normalize_or(Vec3::Z);
            if let Some(s) = h.sees {
                let d = (s - n).normalize_or(-back);
                let turn = Quat::from_rotation_arc((-back - up * (-back).dot(up)).normalize_or(-back), (d - up * d.dot(up)).normalize_or(-back));
                let (ax, a) = turn.to_axis_angle();
                let q = Affine3A::from_quat(Quat::from_axis_angle(ax, a.clamp(-0.6, 0.6) * h.fight.min(1.0)));
                let m = Affine3A::from_translation(n) * q * Affine3A::from_translation(-n);
                for j in [J::Head, J::Face] { b.at[j as usize] = m * b.at[j as usize]; }
            }
            return b;
        }
        let b = &self.build;
        let t = b.tall / 1.65;
        let mut out = Body { at: [Affine3A::IDENTITY; NJ], has: self.has, tall: b.tall };
        let pin = |j: J| h.pins.iter().find(|p| p.0 == j).map(|p| (p.1, p.2));
        let seat = h.seat;
        let stir = |k: u64, r: f32| crate::dice::stir(now * r, k) * h.fight;
        let lives = |p: Part| if h.numb & p.bit() != 0 { 0.0 } else { 1.0 };
        // the spine leans to where the chest is held, and writhes a little by itself
        let up = seat.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        let seat_at = Vec3::from(seat.translation);
        let want = pin(J::Chest).map(|(p, w)| ((p - seat_at).normalize_or(up), w)).unwrap_or((up, 0.0));
        let up = (up.lerp(want.0, want.1) + seat.transform_vector3(Vec3::X) * stir(1, 1.7) * 0.10).normalize_or(Vec3::Y);
        let back = { let z = seat.transform_vector3(Vec3::Z); (z - up * z.dot(up)).normalize_or(across(up).0) };
        let right = up.cross(back);
        let spine = Mat3::from_cols(right, up, back);
        // (folded, the chest goes down on the knees and the chin on the chest)
        let bent = Mat3::from_axis_angle(right, -1.9 * h.fold) * spine;
        out.at[J::Seat as usize] = Affine3A::from_mat3_translation(spine, seat_at);
        let chest_at = seat_at + Mat3::from_axis_angle(right, -1.1 * h.fold) * spine * b.from(J::Seat, J::Chest);
        out.at[J::Chest as usize] = Affine3A::from_mat3_translation(bent, chest_at);
        let chest = out.at(J::Chest);
        let neck = chest.transform_point3(b.from(J::Chest, J::Neck));
        // the head turns to what it cannot help looking at
        let (cu, cb) = (bent * Vec3::Y, bent * Vec3::Z);
        let look = h.sees.map(|s| (s - neck).normalize_or(-cb)).unwrap_or(-cb);
        // (as far as a neck goes round: what is right behind them they do not turn to, or they would have their face now on this side and now on that)
        let behind = ((look.dot(-cb) + 0.85) / 0.60).clamp(0.0, 1.0);
        let fwd = (-cb).lerp(look, 0.80 * (h.fight * 3.0).min(1.0) * behind * behind * (3.0 - 2.0 * behind)).normalize_or(-cb);
        let hup = (cu - fwd * cu.dot(fwd)).normalize_or(cu);
        // (whoever has no strength left lets it hang, and that comes over them by and by)
        let hup = (hup + right * stir(2, 2.3) * 0.2 - cb * 0.7 * (1.0 - h.fight / 0.10).clamp(0.0, 1.0)).normalize_or(cu);
        let hz = -(fwd - hup * fwd.dot(hup)).normalize_or(-cb);
        let hm = Mat3::from_cols(hup.cross(hz), hup, hz);
        out.at[J::Neck as usize] = Affine3A::from_mat3_translation(bent, neck);
        out.at[J::Head as usize] = Affine3A::from_mat3_translation(hm, neck + hm * b.from(J::Neck, J::Head));
        out.at[J::Face as usize] = Affine3A::from_mat3_translation(hm, neck + hm * b.from(J::Neck, J::Face));
        let down = Vec3::NEG_Y;
        for (s, sh, el, wr, ha, seed) in [(-1.0, J::ShoulderL, J::ElbowL, J::WristL, J::HandL, 11), (1.0, J::ShoulderR, J::ElbowR, J::WristR, J::HandR, 21)] {
            let root = chest.transform_point3(b.from(J::Chest, sh));
            let (u, f) = (b.long(sh, el), b.long(el, wr));
            let hangs = (down + right * s * 0.12).normalize();
            let l = lives(Part::of(sh));
            let free = root + (hangs + Vec3::new(stir(seed, 2.1), stir(seed + 1, 1.8) * 0.8 + h.fight * 0.25, stir(seed + 2, 2.4)) * 0.75 * l).normalize() * (u + f) * (0.93 + 0.06 * (1.0 - l));
            let free = free.lerp(chest.transform_point3(Vec3::new(s * 0.10, -0.12, -0.28) * t), h.fold);
            let end = pin(wr).map(|(p, w)| free.lerp(p, w)).unwrap_or(free);
            let (e, w) = two(root, end, u, f, back + right * s * 0.4 - up * 0.2);
            let e = pin(el).map(|(p, k)| root + (e.lerp(p, k) - root).normalize_or(hangs) * u).unwrap_or(e);
            limb(&mut out, [sh, el, wr], [root, e, w], back);
            let m = out.at(wr);
            out.at[ha as usize] = m * Affine3A::from_translation(Vec3::new(0.0, -b.long(wr, ha), 0.0));
        }
        for (s, hi, kn, an, seed) in [(-1.0, J::HipL, J::KneeL, J::AnkleL, 31), (1.0, J::HipR, J::KneeR, J::AnkleR, 41)] {
            let root = seat_at + spine * b.from(J::Seat, hi);
            let (u, f) = (b.long(hi, kn), b.long(kn, an));
            let hangs = (down * 0.9 - up * 0.25 + right * s * 0.05).normalize();
            let l = lives(Part::of(hi));
            let free = root + (hangs + Vec3::new(stir(seed, 1.9), stir(seed + 1, 1.5) * 0.7 + h.fight * 0.2, stir(seed + 2, 2.2)) * 0.6 * l).normalize() * (u + f) * (0.95 + 0.04 * (1.0 - l));
            let free = free.lerp(seat_at + spine * Vec3::new(s * 0.09, -0.02, -0.30) * t, h.fold);
            let end = pin(an).map(|(p, w)| free.lerp(p, w)).unwrap_or(free);
            let (k, a) = two(root, end, u, f, -back + right * s * 0.2 + up * h.fold);
            let k = pin(kn).map(|(p, w)| root + (k.lerp(p, w) - root).normalize_or(hangs) * u).unwrap_or(k);
            limb(&mut out, [hi, kn, an], [root, k, a], back);
        }
        out
    }

    /// Boxes for a picture, for whoever has no better body.
    pub fn boxes(&self, b: &Body) -> Vec<Vert4> {
        let t = self.build.tall;
        let mut v = vec![];
        let mut bar = |p: Vec3, q: Vec3, w: f32, d: f32, c: [u8; 3], side: Vec3| {
            let y = (q - p).normalize_or(Vec3::Y);
            let x = (side - y * side.dot(y)).normalize_or(across(y).0);
            boxy(&mut v, Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), (p + q) * 0.5), Vec3::new(w, (q - p).length(), d), c);
        };
        const SHELL: [u8; 3] = [214, 209, 203];
        const JOINT: [u8; 3] = [52, 49, 50];
        const CLOTH: [u8; 3] = [62, 84, 128];
        let x = b.at(J::Chest).transform_vector3(Vec3::X);
        if self.has & Part::Torso.bit() != 0 {
            let up = b.at(J::Seat).transform_vector3(Vec3::Y);
            bar(b.pos(J::Seat) - up * 0.04 * t, b.pos(J::Seat) + up * 0.075 * t, 0.17 * t, 0.115 * t, CLOTH, x);
            bar(b.pos(J::Seat) + up * 0.075 * t, b.pos(J::Chest) - up * 0.06 * t, 0.125 * t, 0.09 * t, JOINT, x);
            bar(b.pos(J::Chest) - up * 0.06 * t, b.pos(J::Neck) - up * 0.01 * t, 0.195 * t, 0.125 * t, CLOTH, x);
        }
        if self.has & Part::Head.bit() != 0 {
            let h = b.at(J::Head);
            let (up, hx) = (h.transform_vector3(Vec3::Y), h.transform_vector3(Vec3::X));
            bar(b.pos(J::Neck) - up * 0.01 * t, b.pos(J::Neck) + up * 0.05 * t, 0.045 * t, 0.045 * t, JOINT, x);
            bar(b.pos(J::Head) - up * 0.085 * t, b.pos(J::Head) + up * 0.09 * t, 0.165 * t, 0.165 * t, SHELL, hx);
            let f = h.transform_vector3(Vec3::NEG_Z);
            for s in [-1.0, 1.0] {
                let c = b.pos(J::Head) + f * 0.0845 * t + hx * s * 0.04 * t;
                bar(c - up * 0.018 * t, c + up * 0.018 * t, 0.034 * t, 0.006 * t, [120, 226, 255], hx);
            }
            bar(b.pos(J::Head) + up * 0.06 * t - f * 0.03 * t, b.pos(J::Head) + up * 0.108 * t - f * 0.03 * t, 0.18 * t, 0.12 * t, [150, 74, 38], hx);
        }
        for p in Part::LIMBS {
            if self.has & p.bit() == 0 {
                continue;
            }
            let w = if p.arm() { 0.050 } else { 0.066 };
            let (a, m, e) = (b.pos(p.root()), b.pos(p.mid()), b.pos(p.end()));
            bar(a.lerp(m, 0.03), a.lerp(m, 0.90), w * t, w * t, SHELL, x);
            bar(a.lerp(m, 0.88), m.lerp(e, 0.10), w * 0.72 * t, w * 0.72 * t, JOINT, x);
            bar(m.lerp(e, 0.10), e, w * 0.86 * t, w * 0.86 * t, SHELL, x);
            let d = (e - m).normalize_or(Vec3::NEG_Y);
            if p.arm() {
                bar(e, e + d * 0.07 * t, w * 0.8 * t, w * 0.45 * t, JOINT, x);
            } else {
                let f = b.at(J::Seat).transform_vector3(Vec3::NEG_Z);
                let f = (f - d * f.dot(d)).normalize_or(across(d).0);
                bar(e + d * 0.02 * t - f * 0.03 * t, e + d * 0.02 * t + f * 0.09 * t, w * 0.9 * t, 0.045 * t, [44, 58, 96], x);
            }
        }
        v
    }
    /// One part of them by itself, as it hangs, about the joint it was on by.
    pub fn piece(&self, p: Part) -> Body {
        let f = Figure { build: self.build, has: p.bit() };
        // (a head by itself does not hang: whatever has it holds it upright)
        let mut b = f.pose(&Held { seat: Affine3A::from_translation(self.build.pos(J::Seat)), fight: if p == Part::Head { 0.05 } else { 0.0 }, ..Default::default() }, 0.0);
        let back = b.at(p.root()).inverse();
        b.at.iter_mut().for_each(|a| *a = back * *a);
        b
    }
}
impl Body {
    /// All of them somewhere else.
    pub fn moved(&self, x: Affine3A) -> Body {
        let mut b = self.clone();
        b.at.iter_mut().for_each(|a| *a = x * *a);
        b
    }
}

/// A corner of something that only pictures know: with a colour of its own.
#[derive(Clone, Copy, Debug)]
pub struct Vert4 {
    pub p: Vec3,
    pub n: Vec3,
    pub c: [u8; 3],
}
/// Six faces, two triangles to each.
pub fn boxy(v: &mut Vec<Vert4>, x: Affine3A, s: Vec3, c: [u8; 3]) {
    for (n, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::NEG_X, Vec3::Z, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::NEG_Y, Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::NEG_Z, Vec3::Y, Vec3::X)] {
        let q = |i: f32, j: f32| x.transform_point3((n + a * i + b * j) * s * 0.5);
        let m = x.transform_vector3(n).normalize_or(n);
        for p in [q(-1., -1.), q(1., -1.), q(1., 1.), q(-1., -1.), q(1., 1.), q(-1., 1.)] {
            v.push(Vert4 { p, n: m, c });
        }
    }
}

/// Two bones between a root and an end: where the middle joint comes to lie, and where the end does.
pub fn two(root: Vec3, end: Vec3, a: f32, b: f32, pole: Vec3) -> (Vec3, Vec3) {
    // (whoever has no arm there reaches for nothing)
    if a + b < 0.01 { return (root, root); }
    let d = end - root;
    let l = d.length().clamp((a - b).abs() + 0.004, a + b - 0.002);
    let d = d.normalize_or(Vec3::NEG_Y);
    let p = (pole - d * pole.dot(d)).normalize_or(across(d).0);
    let c = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0);
    let s = (1.0 - c * c).max(0.0).sqrt();
    (root + (d * c + p * s) * a, root + d * l)
}
/// The directions of a limb: y runs up along it, z behind.
fn limb(out: &mut Body, j: [J; 3], p: [Vec3; 3], back: Vec3) {
    let m = |a: Vec3, b: Vec3| { let y = (a - b).normalize_or(Vec3::Y); let z = (back - y * back.dot(y)).normalize_or(across(y).0); Mat3::from_cols(y.cross(z), y, z) };
    out.at[j[0] as usize] = Affine3A::from_mat3_translation(m(p[0], p[1]), p[0]);
    out.at[j[1] as usize] = Affine3A::from_mat3_translation(m(p[1], p[2]), p[1]);
    out.at[j[2] as usize] = Affine3A::from_mat3_translation(m(p[1], p[2]), p[2]);
}
/// For whoever wants somebody turned: about an upright axis, so many degrees.
pub fn facing(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever is pinned by the wrists has them there, as far as their arms are long enough; and nobody's bones grow.
    #[test]
    fn pins_hold_and_bones_do_not_stretch() {
        let f = Figure::new(1.7);
        let seat = Affine3A::from_translation(Vec3::new(0.3, 1.4, -0.2));
        for i in 0..40 {
            let t = i as f32 * 0.13;
            let want = [Vec3::new(-0.22, 2.05, -0.3), Vec3::new(0.82, 2.02, -0.3)];
            let b = f.pose(&Held { seat, pins: vec![(J::WristL, want[0], 1.0), (J::WristR, want[1], 1.0)], fight: 1.0, ..Default::default() }, t);
            assert!((b.pos(J::WristL) - want[0]).length() < 0.06, "{t}: {:?}", b.pos(J::WristL));
            for (x, y) in [(J::ShoulderL, J::ElbowL), (J::ElbowR, J::WristR), (J::HipL, J::KneeL), (J::KneeR, J::AnkleR)] {
                assert!((b.pos(x).distance(b.pos(y)) - f.build.long(x, y)).abs() < 0.004, "{t}: {x:?} to {y:?}");
            }
        }
    }
    /// Their left is at -x when they look along -z.
    #[test]
    fn left_is_left() {
        let b = Figure::new(1.7).pose(&Held { seat: Affine3A::from_translation(Vec3::Y), ..Default::default() }, 0.0);
        assert!(b.pos(J::ShoulderL).x < 0.0 && b.pos(J::HipR).x > 0.0 && b.pos(J::Face).z < b.pos(J::Head).z);
        assert!(b.at(J::Chest).transform_vector3(Vec3::X).x > 0.9);
    }
}
