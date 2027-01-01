//! Somebody who has been pressed, and is still that somebody.
//!
//! What comes out of a press is a block or a plate; what has run and set again is a lump. The head is in there, and whoever is in the head: they hear,
//! they look out of the one side of it that has their face in it, and they can be spoken to. Trunk and limbs are in there as well ([`Pressed`]); they
//! are no longer something it has on, so nothing about it goes anywhere, and everything that is true of a head by itself is true of a cube with a face:
//! it can be carried, set down, sold, and left behind. An android factory can cut it open again ([`Droid::cut_open`]). Not much of what it gets back is
//! any use.
//!
//! What it looks like is made out of what they looked like: the same parts, the same clothes, folded, pushed in upon one another ([`packed`]) and
//! driven into the mould (`bloom_mill::squash`, `bloom_mill::bale`). It follows from what is written here and is not kept anywhere; and it is worked out
//! before the walls begin to move ([`Ready`]), so that nobody ever sees one thing changed for another.

use super::code::Cast;
use super::form::{self, Figure, Loose};
use super::{Class, Droid, Id, Limb, Lump, Seat};
use crate::body::build::{PersonLook, PersonMesh};
use crate::body::face::FACE;
use crate::body::drape::{COLS, ROWS};
use crate::body::mesh::Surf;
use crate::body::paint::ATLAS;
use crate::body::shape::{Shape, PX};
use crate::body::skeleton::*;
use crate::color::Canvas;
use crate::rng::{hash, splitmix, Rng};
use bloom_mill::bale::{self, Bale, Form, Grain, Skin};
use bloom_mill::body::Crush;
use bloom_mill::squash::{self, Far, Press};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3, Vec3A};
use serde::{Deserialize, Serialize};

/// Into what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum How {
    /// folded, and pressed three ways
    Cube,
    /// between rolls, or under a hammer: as thick as a thumb, and as long as they were
    Plate,
    /// run together from below, and set again
    Slag,
    /// torn lengthwise. (There is nobody in that.)
    Strips,
}
impl How {
    pub const ALL: [How; 4] = [How::Cube, How::Plate, How::Slag, How::Strips];
    /// In one word, for whoever asks for one by it.
    pub fn word(self) -> &'static str {
        ["cube", "plate", "slag", "strips"][self as usize]
    }
    pub fn by_name(n: &str) -> Option<How> {
        How::ALL.into_iter().find(|h| h.word() == n)
    }
    /// "a cube", "a plate".
    pub fn name(self) -> &'static str {
        ["a cube", "a plate", "a lump of slag", "a heap of strips"][self as usize]
    }
    /// What has been done to them: "has been pressed into a cube".
    pub fn done(self) -> &'static str {
        ["pressed into a cube", "rolled out into a plate", "half melted, and set again", "torn into strips"][self as usize]
    }
    /// How somebody is who is in one, for whoever asks: "in a cube, awake".
    pub fn inside(self) -> &'static str {
        ["in a cube", "rolled out flat", "half melted", "in strips"][self as usize]
    }
    /// What is left of them.
    pub fn left(self) -> &'static str {
        ["what is left is a cube, and there is a face in it", "what is left is a plate, and there is a face in it", "what is left stands in a lump of slag, and looks round", "there is nobody left"][self as usize]
    }
    /// What a thing is called that has been pressed: "cube that was a Clementine body and three of its limbs".
    pub(super) fn label(self, l: &Lump) -> String {
        let (n, of) = (l.on.iter().flatten().count(), l.limb.model().name);
        let what = self.word();
        match (l.limb.seat, n) {
            (Seat::Head, _) => format!("{what} with a {of} face in it"),
            (Seat::Torso, 0) => format!("{what} that was a {of} body"),
            (Seat::Torso, n) => format!("{what} that was a {of} body and {} of its limbs", ["one", "two", "three", "all"][n.min(4) - 1]),
            (s, 0) => format!("{what} that was a {of} {}", s.kind()),
            _ => format!("{what} of arms and legs"),
        }
    }
    /// What it is worth as scrap, against what the parts were.
    pub(super) fn worth(self) -> f32 {
        [0.16, 0.12, 0.08, 0.10][self as usize]
    }
}

/// What has become of a body. The parts that have gone into it are where they were when they were still on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pressed {
    pub how: How,
    /// how large it is: across, up and from front to back, as its face looks out in front; metres
    pub size: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torso: Option<Limb>,
    #[serde(default)]
    pub limbs: [Option<Limb>; 4],
    /// how it lay in there, and how it broke
    pub seed: u32,
    pub when: f64,
    #[serde(default)]
    pub by: Id,
    /// how far up it has run, 0 .. 1
    #[serde(default, skip_serializing_if = "nought")]
    pub much: f32,
    /// the number on the plate of zinc it has been wired with
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot: Option<u32>,
}
fn nought(v: &f32) -> bool {
    *v == 0.0
}

impl Pressed {
    /// Everything that is in it besides the head.
    pub fn parts(&self) -> impl Iterator<Item = (Seat, &Limb)> {
        self.torso.iter().map(|l| (Seat::Torso, l)).chain(Seat::LIMBS.into_iter().zip(&self.limbs).filter_map(|(s, l)| Some((s, l.as_ref()?))))
    }
    pub fn mass(&self) -> f32 {
        self.parts().map(|(_, l)| l.mass()).sum()
    }
    pub fn worth(&self) -> f32 {
        self.parts().map(|(_, l)| l.worth()).sum::<f32>() * self.how.worth()
    }
    /// Something loose was in the mould as well, and is in the block now, wherever there was nothing of its own. False, if the books have no room for it.
    pub fn takes_in(&mut self, l: &Lump) -> bool {
        if l.pressed.is_some() || l.limb.seat == Seat::Head {
            return false;
        }
        if l.limb.seat == Seat::Torso {
            let free = self.torso.is_none() && self.limbs.iter().all(|q| q.is_none());
            if free {
                (self.torso, self.limbs) = (Some(l.limb), l.on);
            }
            return free;
        }
        let place = |s: Seat, own: bool| if own { s == l.limb.seat } else { l.limb.seat.goes(s) };
        let Some(i) = [true, false].into_iter().find_map(|own| (0..4).find(|i| self.limbs[*i].is_none() && place(Seat::LIMBS[*i], own))) else { return false };
        self.limbs[i] = Some(l.limb);
        // (a head by itself was a good deal smaller)
        let own = mould_for(self.parts().map(|(_, l)| l));
        if self.how == How::Cube && self.torso.is_none() && own > self.size[0] {
            self.size = [own; 3];
        }
        true
    }
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.by);
        self.torso.iter_mut().chain(self.limbs.iter_mut().flatten()).for_each(|l| l.rename(re));
    }
    /// Changes when it has to be drawn again.
    pub fn key(&self) -> u64 {
        let size = self.size.iter().fold(self.how as u64 + 1, |k, v| splitmix(k ^ v.to_bits() as u64));
        let own = splitmix(size ^ (self.seed as u64) << 8 ^ (self.much.to_bits() as u64) << 32 ^ self.lot.map_or(0, |l| l as u64 + 1).rotate_left(17));
        self.parts().fold(own, |k, (s, l)| splitmix(k.rotate_left(9) ^ l.key() ^ (s as u64) << 60))
    }
    pub fn size(&self) -> Vec3 {
        self.size.into()
    }
    /// How large it is, in words: "a cube fifty centimetres each way".
    pub fn about(&self) -> String {
        let cm = |v: f32| (v * 20.0).round() as i32 * 5;
        match self.how {
            How::Cube if self.size[0] == self.size[1] && self.size[1] == self.size[2] => format!("a cube, {} centimetres each way", cm(self.size[0])),
            How::Cube => format!("a block, {} centimetres wide, {} high and {} deep", cm(self.size[0]), cm(self.size[1]), cm(self.size[2])),
            How::Plate => format!("a plate, {} centimetres long and as thick as a thumb", cm(self.size[1])),
            _ => format!("run from the feet up and set again, with {} centimetres of it left standing", cm(self.size[1])),
        }
    }
    /// The same for whoever is in there: "you are ..".
    pub fn you(&self) -> String {
        match self.how {
            How::Cube => format!("a cube now, {} centimetres each way: they folded you up and pressed your own body round you. Your face is in one side of it, and you see out of that; nothing else of you can move, and your voice comes out small", (self.size[0] * 20.0).round() as i32 * 5),
            How::Plate => "a plate now, as thick as a thumb: they rolled your own body out with you in it. Your face is near the top of it, and you see out of that; nothing else of you can move, and your voice comes out thin".into(),
            _ => "what still stands in a lump of slag: you ran, from the feet up, and it had not got as far as your face when it stopped. Nothing of you below that can move".into(),
        }
    }
    /// How much of what goes on about it comes through to whoever is in there.
    pub fn lets_in(&self) -> f32 {
        if self.how == How::Cube { 0.55 } else { 0.7 }
    }
    /// And how much of their voice comes out.
    pub fn lets_out(&self) -> f32 {
        if self.how == How::Cube { 0.45 } else { 0.6 }
    }
    /// What there is to be got out of it, by whoever has the saws for that: every part broken, or not far from it. (What is thick has fared a little better.)
    pub fn ruins(&self) -> Vec<(Seat, Limb)> {
        let mut dice = Rng::new(hash(self.seed as u64, &[0x0BE4]));
        // (without a trunk there is nothing for the rest to hang on by)
        self.parts().filter(|_| self.torso.is_some()).map(|(s, l)| {
            (s, Limb { grade: (dice.f32() < if s == Seat::Torso { 0.72 } else { 0.38 }) as u8, wear: 0, holes: l.holes.saturating_add(3).min(9), off: l.off.saturating_add(1), ..*l })
        }).collect()
    }
    /// What of theirs is in there, for whoever wants to know: "with both arms and one leg".
    pub fn holds(&self) -> String {
        let n = |a: usize, b: usize| self.limbs[a].is_some() as usize + self.limbs[b].is_some() as usize;
        let say = |n: usize, w: &str, ws: &str| match n { 0 => format!("no {ws}"), 1 => format!("one {w}"), _ => format!("both {ws}") };
        match (self.torso.is_some(), n(0, 1), n(2, 3)) {
            (false, 0, 0) => "nothing but the head".into(),
            (false, a, l) => format!("the head, {} and {} that were lying about, and no trunk", say(a, "arm", "arms"), say(l, "leg", "legs")),
            (true, 0, 0) => "the trunk, and no limbs".into(),
            (true, 2, 2) => "all of it".into(),
            (true, a, l) => format!("the trunk, {} and {}", say(a, "arm", "arms"), say(l, "leg", "legs")),
        }
    }
}

/// How large a cube somebody makes who weighs so much, metres.
pub fn mould(kilos: f32) -> f32 {
    squash::cube(kilos)
}
/// And how large one of pieces is. (Arms and legs without anybody lie closer than anybody does.)
fn mould_for<'a>(v: impl Iterator<Item = &'a Limb>) -> f32 {
    let (kilos, trunk) = v.fold((0.0, false), |(k, t), l| (k + l.mass(), t || l.seat == Seat::Torso));
    mould(if trunk { kilos } else { kilos * 0.30 })
}
/// As thick as a plate is.
pub const THIN: f32 = 0.025;
/// How large somebody will be who goes into a press just so: across, up, and from front to back, metres. (`Droid::press` says what the numbers are.)
pub fn size_of(f: &Figure, how: How, room: Vec3, much: f32, seed: u32) -> Vec3 {
    let kilos: f32 = f.head.iter().chain(&f.torso).chain(f.limbs.iter().flatten()).map(|l| l.mass()).sum();
    match how {
        How::Cube => {
            // (whoever would rattle in it is pressed as small as they go. How much room there is counts for that, and not how long it is: a bar is no larger than a cube)
            let own = mould(kilos);
            if room.min_element() > 0.0 && (room.x * room.y * room.z).cbrt() < own * 1.6 { room } else { Vec3::splat(own) }
        }
        How::Plate | How::Strips => spread(f, seed, if room.min_element() > 0.0 { room.min_element() } else { THIN }),
        How::Slag => ran(f, much),
    }
}
/// What a press of any kind makes of whoever is in it, by how it will stand in the end (`bloom_mill::score::Score::in_the_end`): into what, how large the mould is or how thick
/// the plate, metres, and how far up they will have run. The simulation goes by this, and whoever draws it.
pub fn what_comes_out(c: &Crush) -> (How, Vec3, f32) {
    let (room, least) = (c.now * 2.0, 2.0 * c.now.min_element());
    if c.heat > 0.05 {
        (How::Slag, Vec3::ZERO, ((c.line + c.from.y) / (2.0 * c.from.y).max(0.1)).clamp(0.05, 0.9))
    } else if c.nip.is_some() {
        (if c.through && c.torn <= 0.0 { How::Plate } else { How::Strips }, Vec3::splat(least), 0.0)
    } else if least < 0.1 {
        (How::Plate, Vec3::splat(least), 0.0)
    } else {
        (How::Cube, room, 0.0)
    }
}
/// The box that a block fills as it lies there, from its middle, for whatever walks into it or comes to stand on it: as high as it goes, and to either side as far as it
/// does on the whole, however it is turned.
pub fn box_of(size: Vec3, turn: Quat, mid: Vec3) -> [f32; 6] {
    let on = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| turn * a);
    let up: f32 = (0..3).map(|i| (on[i].y * size[i]).abs() * 0.5).sum();
    let [x, z] = [Vec3::X, Vec3::Z].map(|d| (0..3).map(|i| on[i].dot(d).powi(2) * size[i] * 0.5).sum::<f32>());
    [mid.x - x, mid.y - up, mid.z - z, mid.x + x, mid.y + up, mid.z + z]
}
/// How whoever is in a press will lie in there and break, out of the number of the job and their own: the same for whoever presses them and for whoever draws it.
pub fn seed_of(job: u64, id: Id) -> u32 {
    hash(job, &[id as i64, 0x9E55]) as u32
}

impl Droid {
    /// Pressed, rolled out or half melted, whatever is left of it. `room`: how large the mould was, across, up and from front to back, or how thick the plate is, metres
    /// (nought: as is usual); `much`: how far up it has run. It is still whoever it was. A cube can still be rolled out, a plate can be rolled again if that makes it thinner, and a
    /// plate can run: then it is that. False, if that is what it is already.
    pub fn press(&mut self, how: How, room: Vec3, much: f32, seed: u32, when: f64, by: Id) -> bool {
        let thin = room.min_element();
        let thinner = |q: &Pressed| how == How::Plate && thin > 0.0 && thin + 0.002 < q.size.into_iter().fold(f32::MAX, f32::min);
        if how == How::Strips || self.pressed.as_ref().is_some_and(|q| q.how == how && !thinner(q)) {
            return false;
        }
        if let Some(q) = self.pressed.take() {
            (self.torso, self.limbs) = (q.torso, q.limbs);
        }
        let size = size_of(&Figure::of(self, Cast::plain(), 1.0), how, room, much, seed);
        // (what each has become to it is left as it was: they are still its own, and in there with it)
        let (torso, limbs) = (self.torso.take(), std::mem::take(&mut self.limbs));
        self.pressed = Some(Box::new(Pressed { how, size: size.into(), torso, limbs, seed, when, by, much: if how == How::Slag { much } else { 0.0 }, lot: None }));
        true
    }
    /// An android factory has had it open. It has its parts back where they were, for what they are worth: each is broken, or not far from it, and the head has not
    /// come through it altogether either. Says what has come back.
    pub fn cut_open(&mut self) -> Vec<Seat> {
        let Some(q) = self.pressed.take() else { return vec![] };
        let out = q.ruins();
        for (s, l) in &out {
            match s.hook() { Some(i) => self.limbs[i] = Some(*l), None => self.torso = Some(*l) }
        }
        if self.head.grade > 1 {
            (self.head.grade, self.head.wear) = (self.head.grade - 1, 0);
        }
        out.into_iter().map(|(s, _)| s).collect()
    }
    /// What it is in, if that is not a body.
    pub fn block(&self) -> Option<&Pressed> {
        self.pressed.as_deref()
    }
    /// What there is in a slot for whoever has it in their hands: the head, and whatever has been pressed round that.
    pub fn ticket(&self) -> Lump {
        let Some(q) = &self.pressed else { return Lump::from(self.head) };
        let mut on = q.parts().map(|(_, l)| *l);
        Lump { limb: self.head, on: [on.next(), on.next(), on.next(), on.next()], pressed: Some(q.how) }
    }
}
impl Lump {
    /// So many pieces with nobody in them, pressed together: the heaviest of them, with as many of the others as there is room for in the books.
    pub fn pressed(v: &[Lump], how: How) -> Option<Lump> {
        let mut all: Vec<Limb> = v.iter().flat_map(|l| l.all().copied()).collect();
        all.sort_by(|a, b| b.mass().total_cmp(&a.mass()));
        let mut it = all.into_iter();
        Some(Lump { limb: it.next()?, on: [it.next(), it.next(), it.next(), it.next()], pressed: Some(how) })
    }
}

// ---------------------------------------------------------------------------------------------- how they lie in there

fn euler(v: [f32; 3]) -> Quat {
    Quat::from_rotation_y(-v[1].to_radians()) * Quat::from_rotation_x(-v[0].to_radians()) * Quat::from_rotation_z(-v[2].to_radians())
}
fn rx(d: f32) -> Quat {
    Quat::from_rotation_x(d.to_radians())
}
fn ry(d: f32) -> Quat {
    Quat::from_rotation_y(d.to_radians())
}
fn rz(d: f32) -> Quat {
    Quat::from_rotation_z(d.to_radians())
}
/// Folded up as small as somebody goes: knees to the chest, and the face looking out in front. What the arms do, and which way the head hangs, is by
/// the seed.
pub fn fold(seed: u32) -> Pose {
    let mut p = Pose::default();
    let mut r = Rng::new(seed as u64 ^ 0xF01D);
    let mut set = |b: B, q: Quat| p.rot[b.i()] = q;
    let (lean, tilt) = (r.range(-1.0, 1.0), r.range(-1.0, 1.0));
    set(B::Pelvis, euler([-6.0, 0.0, 0.0]));
    set(B::Spine, euler([60.0, 0.0, 4.0 * lean]));
    set(B::Chest, euler([60.0, 0.0, 5.0 * lean]));
    set(B::Neck, euler([-59.0, 0.0, 0.0]));
    set(B::Head, euler([-56.0, 0.0, 0.0]) * rz(tilt * tilt * tilt * 24.0));
    // one of them, now and then, has got a hand out: beside the face, or over the head
    let (out, which) = (r.f32(), if r.f32() < 0.5 { -1.0 } else { 1.0 });
    for s in [-1.0f32, 1.0] {
        let j = |r: &mut Rng, k: f32| r.range(-k, k);
        let [t, k, f, _] = B::leg(s);
        set(t, rz(s * (4.0 + j(&mut r, 5.0))) * rx(135.0 + j(&mut r, 5.0)));
        set(k, rx(-155.0 + j(&mut r, 3.0)));
        set(f, rx(26.0 + j(&mut r, 12.0)));
        let [_, u, e, h, g, th] = B::arm(s);
        let (a, b, c) = if s == which && out < 0.34 {
            (rz(s * 34.0) * rx(120.0), ry(s * 20.0) * rx(118.0), ry(s * -80.0) * rx(20.0))
        } else if s == which && out < 0.52 {
            (rz(s * 60.0) * rx(172.0), ry(s * 40.0) * rx(112.0), rx(24.0))
        } else {
            (rz(s * (28.0 + j(&mut r, 6.0))) * rx(97.0 + j(&mut r, 9.0)), ry(s * (60.0 + j(&mut r, 14.0))) * rx(150.0), Quat::IDENTITY)
        };
        set(u, a);
        set(e, b);
        set(h, c);
        set(g, rz(-s * r.range(-6.0, 28.0)));
        set(th, rz(-s * r.range(-17.0, 17.0)));
    }
    p
}
/// The same with what hangs from the hips: a skirt goes along with the legs, over the lap and down before the shins, and what is behind goes under the
/// seat.
fn ball(rest: &Rest, s: &Shape, seed: u32) -> Frames {
    let mut fr = Frames::solve(rest, &fold(seed));
    if s.drape.is_none() {
        return fr;
    }
    let t = |v: f32| v * s.s;
    let leg = |s: f32| B::leg(s).map(|b| fr.pos(b));
    let (l, r, q) = (leg(-1.0), leg(1.0), fr.0[B::Pelvis.i()]);
    for c in 0..COLS {
        for w in 1..=ROWS {
            let k = B::knot(c, w);
            let top = rest.at(B::knot(c, 1));
            let seam = Vec3::new(top.x * 0.86, rest.at(B::Spine).y, top.z * 0.80);
            let long = seam.y - rest.at(k).y;
            let v = (0.5 + seam.x / (rest.at(B::ThighR).x * 2.0).max(1.0)).clamp(0.0, 1.0);
            let at = |i: usize| l[i].lerp(r[i], v);
            let side = Vec3::X * (seam.x - seam.x.clamp(-t(3.0), t(3.0))) * 0.55;
            let d = |y: f32, z: f32| side + Vec3::new(0.0, t(y), t(z));
            let pin = q.transform_point3(seam - rest.at(B::Pelvis));
            let way = if seam.z < t(0.4) { [pin, at(0) + d(1.6, -1.6), at(1) + d(2.4, -0.8), at(2) + d(-0.4, -2.8)] } else { [pin, at(0) + d(-1.8, 3.4), at(0) + d(-3.6, -1.6), at(2) + d(-2.2, 0.0)] };
            let (mut i, mut gone) = (0, 0.0);
            while i < 2 && gone + way[i].distance(way[i + 1]) < long {
                gone += way[i].distance(way[i + 1]);
                i += 1;
            }
            let down = (way[i + 1] - way[i]).normalize_or(Vec3::NEG_Y);
            let x = (Vec3::X - down * down.x).normalize_or(Vec3::Z);
            fr.0[k.i()] = Affine3A::from_mat3_translation(Mat3::from_cols(x, -down, x.cross(-down)), way[i] + down * (long - gone).min(t(16.0)));
        }
    }
    fr
}
/// Which bones go with the head, and stay with it.
fn of_head(b: usize) -> bool {
    b == B::Neck.i() || b == B::Head.i() || b == B::Ahoge.i()
}
fn hair(b: usize) -> bool {
    (B::Tail1.i()..=B::LockR2.i()).contains(&b)
}
/// The bone that has most of a corner.
fn holds(s: &Surf, i: usize) -> usize {
    s.bone[i][(0..4).max_by(|a, b| s.wgt[i][*a].total_cmp(&s.wgt[i][*b])).unwrap_or(0)] as usize
}
/// Folded, and the joints given way: every piece of them has been pushed in upon the others until all of it would nearly go into a block so large
/// (metres), and the face looks out in front.
pub fn packed(p: &PersonMesh, seed: u32, size: Vec3) -> Frames {
    let mut fr = ball(&p.rest, &p.shape, seed);
    let mut m: Vec<Affine3A> = (0..NB).map(|i| fr.skin(&p.rest, i)).collect();
    // ---- (whoever has a muzzle has their eyes above it: the head is turned until those look out)
    let way = |m: &Affine3A| p.face.idx.chunks_exact(3).fold(Vec3::ZERO, |a, t| {
        let v = [0, 1, 2].map(|k| m.transform_point3(Vec3::from(p.face.pos[t[k] as usize]) * PX));
        a + (v[2] - v[0]).cross(v[1] - v[0])
    });
    let mut looks = way(&m[B::Head.i()]);
    // (some have a face that is wound the other way, or goes all round them: of those it is known that it was in front when they stood)
    if way(&Affine3A::IDENTITY).normalize_or(Vec3::ZERO).dot(Vec3::NEG_Z) < 0.2 { looks = m[B::Head.i()].transform_vector3(Vec3::NEG_Z); }
    if looks.length() > 1e-3 {
        let (axis, a) = Quat::from_rotation_arc(looks.normalize(), Vec3::NEG_Z).to_axis_angle();
        if a > 0.30 {
            let c = fr.pos(B::Head) + Vec3::Y * p.shape.head_h * 0.5;
            let t = Affine3A::from_translation(c) * Affine3A::from_quat(Quat::from_axis_angle(axis, a.min(1.2))) * Affine3A::from_translation(-c);
            for i in (0..NB).filter(|i| of_head(*i) || hair(*i)) {
                fr.0[i] = t * fr.0[i];
                m[i] = fr.skin(&p.rest, i);
            }
        }
    }
    // ---- how much room there is of each bone's own, as it lies now
    let mut own = [(Vec3::MAX, Vec3::MIN); NB];
    let mut look = (Vec3::MAX, Vec3::MIN);
    let (mut mid, mut all) = (Vec3::ZERO, 0.0);
    for (k, s) in [&p.body, &p.face].into_iter().enumerate() {
        for i in s.idx.iter().map(|i| *i as usize) {
            let b = holds(s, i);
            let q = m[b].transform_point3(Vec3::from(s.pos[i]) * PX);
            own[b] = (own[b].0.min(q), own[b].1.max(q));
            if k == 1 {
                look = (look.0.min(q), look.1.max(q));
            }
            if [B::Pelvis.i(), B::Spine.i(), B::Chest.i()].contains(&b) {
                (mid, all) = (mid + q, all + 1.0);
            }
        }
    }
    let there: Vec<usize> = (0..NB).filter(|i| own[*i].0.x <= own[*i].1.x).collect();
    if there.is_empty() {
        return fr;
    }
    let mid = if all > 0.0 { mid / all } else { there.iter().map(|i| (own[*i].0 + own[*i].1) * 0.5).sum::<Vec3>() / there.len() as f32 };
    let anchor = |i: usize| -> Vec3 { if of_head(i) { fr.pos(B::Head) } else { fr.0[i].translation.into() } };
    // ---- how far in each way they have to be pushed for that
    let room = size * PX * 1.28;
    let k = Vec3::from_array([0, 1, 2].map(|a| {
        let wide = |k: f32| {
            let (lo, hi) = there.iter().map(|i| { let by = (mid[a] - anchor(*i)[a]) * (1.0 - k); (own[*i].0[a] + by, own[*i].1[a] + by) }).fold((f32::MAX, f32::MIN), |(l, h), (a, b)| (l.min(a), h.max(b)));
            hi - lo
        };
        if wide(1.0) <= room[a] {
            return 1.0;
        }
        let (mut lo, mut hi) = (0.25f32, 1.0f32);
        for _ in 0..12 {
            let m = (lo + hi) * 0.5;
            if wide(m) > room[a] { hi = m } else { lo = m }
        }
        lo
    }));
    let mut by: Vec<Vec3> = (0..NB).map(|i| (mid - anchor(i)) * (Vec3::ONE - k)).collect();
    // ---- an arm or a leg is squeezed out at the side now and then, and comes to lie along it
    let mut r = Rng::new(seed as u64 ^ 0x1EA5);
    let reach = |v: &mut dyn Iterator<Item = usize>, by: &[Vec3]| v.map(|i| (own[i].0 + by[i], own[i].1 + by[i])).fold((Vec3::MAX, Vec3::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let (low, top) = reach(&mut there.iter().copied(), &by);
    for s in Seat::LIMBS {
        let bones: Vec<usize> = if s.arm() { B::arm(s.side())[1..].iter().map(|b| b.i()).collect() } else { B::leg(s.side()).iter().map(|b| b.i()).collect() };
        let go = r.f32() < if s.arm() { 0.62 } else { 0.34 };
        let (u, v, w) = (r.range(-0.24, 0.14), r.range(-0.10, 0.16), r.range(0.3, 1.2));
        if !go || !bones.iter().any(|i| there.contains(i)) {
            continue;
        }
        let (lo, hi) = reach(&mut bones.iter().copied().filter(|i| there.contains(i)), &by);
        let (c, to) = ((lo + hi) * 0.5, (low + top) * 0.5 + Vec3::new(0.0, u, v) * size * PX);
        let far = p.shape.s;
        let d = Vec3::new(if s.side() < 0.0 { low.x - lo.x - w } else { top.x - hi.x + w }, (to.y - c.y).clamp(-11.0 * far, 11.0 * far), (to.z - c.z).clamp(-9.0 * far, 9.0 * far));
        for i in bones {
            by[i] += d;
        }
    }
    // ---- and whatever has come before the face goes back behind it
    let mut head = by[B::Head.i()];
    if look.0.x < look.1.x {
        let (lo, hi) = (look.0 + head, look.1 + head);
        let rim = (hi - lo) * 0.12;
        let near = (0..p.body.pos.len()).filter_map(|i| {
            let b = holds(&p.body, i);
            let q = (!of_head(b) && !hair(b)).then(|| m[b].transform_point3(Vec3::from(p.body.pos[i]) * PX) + by[b])?;
            (q.x > lo.x + rim.x && q.x < hi.x - rim.x && q.y > lo.y + rim.y && q.y < hi.y - rim.y).then_some(q.z)
        }).fold(f32::MAX, f32::min);
        head.z -= (lo.z - near + 0.4).clamp(0.0, size.z * PX * 0.30);
    }
    for i in 0..NB {
        fr.0[i].translation += Vec3A::from(if of_head(i) { head } else { by[i] });
    }
    fr
}
/// An arm or a leg by itself, thrown in with others: bent at its one joint, more or less, and all of it in one plane. The hand is flat against the wall, or the sole of the foot: the
/// wall is where x points.
fn bent(rest: &Rest, seat: Seat, seed: u32) -> Frames {
    let mut q = Pose::default();
    let mut r = Rng::new(seed as u64 ^ 0xBE57);
    let (out, far) = if seat.arm() {
        let [_, _, e, h, g, th] = B::arm(seat.side());
        q.rot[e.i()] = rx(r.range(95.0, 150.0));
        q.rot[h.i()] = rx(r.range(-50.0, 30.0));
        q.rot[g.i()] = rz(-seat.side() * r.range(-14.0, 10.0));
        q.rot[th.i()] = rx(r.range(-40.0, 10.0));
        ([h, g, th], 5.5)
    } else {
        let [_, k, f, t] = B::leg(seat.side());
        let knee = rx(-r.range(95.0, 152.0));
        q.rot[k.i()] = knee;
        q.rot[f.i()] = knee.inverse() * rx(r.range(-180.0, 180.0)) * rz(90.0);
        ([f, f, t], 6.0)
    };
    let mut fr = Frames::solve(rest, &q);
    let k = (rest.at(out[0]) - rest.at(if seat.arm() { B::arm(seat.side())[2] } else { B::leg(seat.side())[1] })).length() / 8.0;
    for b in [Some(out[0]), Some(out[1]).filter(|b| *b != out[0]), Some(out[2])].into_iter().flatten() {
        fr.0[b.i()].translation.x += far * k.clamp(0.5, 2.5) * 0.4;
    }
    fr
}
/// Laid out flat, as somebody lies who has been smoothed out before the rolls: the arms a little out, or one of them over the head.
pub fn laid(rest: &Rest, seed: u32) -> Frames {
    let mut q = Pose::default();
    let mut r = Rng::new(seed as u64 ^ 0xF1A7);
    let mut set = |b: B, v: Quat| q.rot[b.i()] = v;
    let up = r.f32() < 0.35;
    set(B::Spine, rz(r.range(-6.0, 6.0)));
    set(B::Chest, rz(r.range(-5.0, 5.0)));
    set(B::Head, rz(r.range(-16.0, 16.0)));
    for s in [-1.0f32, 1.0] {
        let [_, u, e, h, g, th] = B::arm(s);
        if up && (s < 0.0) == (seed & 1 == 0) || r.f32() < 0.12 {
            set(u, rz(s * r.range(130.0, 160.0)));
            set(e, rz(-s * r.range(-20.0, 60.0)));
        } else {
            set(u, rz(s * r.range(18.0, 52.0)));
            set(e, rz(s * r.range(-30.0, 40.0)));
        }
        set(h, rz(s * r.range(-25.0, 25.0)));
        set(g, rz(-s * r.range(-14.0, 4.0)));
        set(th, rz(s * r.range(0.0, 30.0)));
        let [t, k, f, _] = B::leg(s);
        set(t, rz(s * r.range(6.0, 24.0)) * rx(r.range(0.0, 6.0)));
        set(k, rz(s * r.range(-10.0, 12.0)) * rx(-r.range(0.0, 8.0)));
        set(f, rz(s * r.range(10.0, 40.0)) * rx(-62.0));
    }
    Frames::solve(rest, &q)
}
/// Hung over the fire, and let down into it: the head on one side, the arms down.
pub fn sunk(rest: &Rest, seed: u32) -> Frames {
    let mut q = Pose::default();
    let mut r = Rng::new(seed as u64 ^ 0x5A66);
    let mut set = |b: B, v: Quat| q.rot[b.i()] = v;
    let lean = r.range(-1.0, 1.0);
    set(B::Spine, euler([8.0, 0.0, 6.0 * lean]));
    set(B::Chest, euler([10.0, 6.0 * lean, 5.0 * lean]));
    set(B::Neck, euler([4.0, 0.0, -3.0 * lean]));
    set(B::Head, euler([r.range(-16.0, 4.0), r.range(-18.0, 18.0), -12.0 * lean]));
    for s in [-1.0f32, 1.0] {
        let [_, u, e, _, g, _] = B::arm(s);
        set(u, rz(s * r.range(8.0, 34.0)) * rx(r.range(-14.0, 40.0)));
        set(e, rx(r.range(10.0, 70.0)));
        set(g, rz(-s * r.range(-10.0, 30.0)));
        let [t, k, _, _] = B::leg(s);
        set(t, rz(s * r.range(2.0, 10.0)) * rx(r.range(-4.0, 16.0)));
        set(k, rx(-r.range(4.0, 26.0)));
    }
    Frames::solve(rest, &q)
}
/// What there is of somebody whom nothing has happened to yet: the parts that are in it, on them again.
fn whole(f: &Figure, q: &Pressed) -> Figure {
    // (what was only lying about there has never been on it: `among`)
    Figure { torso: q.torso, limbs: if q.torso.is_some() { q.limbs } else { [None; 4] }, pressed: None, ..f.clone() }
}
/// How large a plate somebody makes: as wide and as long as they lie there, and more, for what was thick has gone somewhere.
fn spread(f: &Figure, seed: u32, thin: f32) -> Vec3 {
    let s = f.shape();
    let rest = Rest::new(&s);
    let fr = laid(&rest, seed);
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
    let mut at = |b: B, r: f32| { let p = fr.pos(b).truncate(); (lo, hi) = (lo.min(p - r), hi.max(p + r)) };
    if f.torso.is_some() {
        for b in [B::Pelvis, B::Chest] { at(b, s.shoulder_x.max(3.0 * s.s)); }
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        if f.limbs[i].is_some() { for b in &B::arm(side)[1..4] { at(*b, 2.6 * s.s); } }
        if f.limbs[2 + i].is_some() { for b in &B::leg(side)[..4] { at(*b, 2.8 * s.s); } }
    }
    if f.head.is_some() {
        let c = fr.0[B::Head.i()].transform_point3(Vec3::Y * s.head_h * 0.5).truncate();
        let r = Vec2::new(s.head_w, s.head_h) * 0.55;
        (lo, hi) = (lo.min(c - r), hi.max(c + r));
    }
    let d = (hi - lo).max(Vec2::splat(2.0)) / PX;
    Vec3::new(d.x * (1.0 + squash::BULGE), d.y * 1.05, thin)
}
/// And how large what is left of somebody who has run so far up.
fn ran(f: &Figure, much: f32) -> Vec3 {
    let s = f.shape();
    let tall = s.h / PX;
    let wide = (s.shoulder_x.max(s.hip_x) * 2.0 / PX).max(s.head_w / PX);
    Vec3::new(wide * 1.7, (tall * (1.0 - much) + squash::DEEP).max(0.15), wide * 1.4)
}

// ---------------------------------------------------------------------------------------------- what is made of them

/// So long may an edge be of something that is to be bent into a block half so large, metres.
fn grain(half: f32) -> f32 {
    0.030 + 0.045 * half
}
/// A surface as whoever presses takes it: where its corners are with every bone moved so, in metres.
fn skin(s: &Surf, c: &Canvas, m: &[Affine3A]) -> Skin {
    Skin {
        pos: (0..s.pos.len()).map(|i| (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_point3(Vec3::from(s.pos[i]) * PX) / PX * s.wgt[i][k]).sum()).collect(),
        uv: s.uv.iter().map(|u| Vec2::from(*u)).collect(),
        tint: s.col.clone(),
        idx: s.idx.clone(),
        w: c.w,
        h: c.h,
        px: c.px.clone(),
    }
}
/// The same surface with the corners it got when it was cut finer: each lies half way between two others, and goes with whatever moves those.
fn cut(s: &Surf, fine: &Skin, from: &[[u32; 2]]) -> Surf {
    let mut s = s.clone();
    for [a, b] in from {
        let (a, b) = (*a as usize, *b as usize);
        let half = |x: Vec3, y: Vec3| (x + y) * 0.5;
        s.pos.push(half(s.pos[a].into(), s.pos[b].into()).into());
        s.nrm.push(half(s.nrm[a].into(), s.nrm[b].into()).normalize_or(Vec3::Y).into());
        s.uv.push(((Vec2::from(s.uv[a]) + Vec2::from(s.uv[b])) * 0.5).into());
        s.col.push(s.col[a]);
        // (the four bones that have most of it)
        let mut w: Vec<(u8, f32)> = vec![];
        for i in [a, b] {
            for k in 0..4 {
                if s.wgt[i][k] <= 0.0 {
                    continue;
                }
                match w.iter_mut().find(|q| q.0 == s.bone[i][k]) { Some(q) => q.1 += s.wgt[i][k], None => w.push((s.bone[i][k], s.wgt[i][k])) }
            }
        }
        w.sort_by(|a, b| b.1.total_cmp(&a.1));
        w.resize(4, (0, 0.0));
        let all: f32 = w.iter().map(|q| q.1).sum::<f32>().max(1e-6);
        s.bone.push([0, 1, 2, 3].map(|k| w[k].0));
        s.wgt.push([0, 1, 2, 3].map(|k| w[k].1 / all));
    }
    s.idx = fine.idx.clone();
    s
}

/// Everything a press has to know of somebody before it begins. It is worked out once, by whoever has time for it: how they will lie when they have been
/// folded, what their own skin has to be cut into so that it can be bent, and what they will be when it is over.
#[derive(Clone)]
pub struct Ready {
    pub how: How,
    pub body: Surf,
    pub face: Surf,
    /// where each of their bones is when they lie as they are to be pressed: texels, as `Animator::frames`
    pub lying: Frames,
    /// and the middle of them then, metres
    pub mid: Vec3,
    pub far: Far,
    pub seed: u64,
    pub bale: Bale,
}
impl Ready {
    /// `size` as it will come out ([`Pressed::size`]), `much` how far up they will have run.
    pub fn of(p: &PersonMesh, how: How, size: Vec3, much: f32, seed: u32, lot: Option<u32>) -> Ready {
        let lying = match how { How::Cube => packed(p, seed, size), How::Slag => sunk(&p.rest, seed), _ => laid(&p.rest, seed) };
        let mut r = Ready::lying(p, how, size, much, seed, lot, lying);
        // (whoever is in a block looks out of the front of it, and not up at whatever has been set down on them. Now and then a head sits so high over all the rest, or so far off at one side, that its
        // face comes out under the lid: then it is pushed down and forward in among the rest until one sees it from in front. Nobody else is touched)
        let mut best = if how == How::Cube && !p.face.idx.is_empty() { r.bale.looks_out() } else { 1.0 };
        let mut lying = r.lying.clone();
        for _ in 0..6 {
            if best >= 0.34 { break; }
            let q = r.bale.face.pos.iter().fold(Vec3::ZERO, |a, p| a + *p) / r.bale.face.pos.len() as f32 / r.bale.room;
            let by = Vec3A::from(Vec3::new(q.x * -0.30, q.y * -0.30, -0.10) * size * PX);
            for i in (0..NB).filter(|i| of_head(*i) || hair(*i)) { lying.0[i].translation += by; }
            let n = Ready::lying(p, how, size, much, seed, lot, lying.clone());
            let sees = n.bale.looks_out();
            if sees > best { (best, r) = (sees, n); }
        }
        r
    }
    fn lying(p: &PersonMesh, how: How, size: Vec3, much: f32, seed: u32, lot: Option<u32>, lying: Frames) -> Ready {
        let half = size * 0.5;
        let m: Vec<Affine3A> = (0..NB).map(|i| lying.skin(&p.rest, i)).collect();
        let empty = Canvas::new(1, 1);
        let mut s = [skin(&p.body, &p.atlas, &m), skin(&p.face, &empty, &m)];
        let (mid, _) = squash::room(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
        s.iter_mut().for_each(|s| s.pos.iter_mut().for_each(|p| *p -= mid));
        let long = match how { How::Cube => grain(half.max_element()), How::Slag => 0.05, _ => 0.06 };
        let [a, b] = s.map(|s| s.finer(long));
        let (body, face) = (cut(&p.body, &a.0, &a.1), cut(&p.face, &b.0, &b.1));
        let s = [a.0, b.0];
        let far = measured(&s).into(match how { How::Cube => half, How::Slag => Vec3::splat(9.0), _ => Vec3::new(9.0, 9.0, half.z) });
        let seed = seed as u64;
        // (jaws and teeth leave nothing that would be worth knowing before: only that there is something to bend)
        let bale = if how == How::Slag { slag(&s, &far, much, seed) } else if how == How::Strips { Bale::default() } else {
            let form = if how == How::Cube { Form::Block } else { Form::Plate };
            let g = Grain { wires: if lot.is_some() && how == How::Cube { 2 } else { 0 }, number: lot, ..Grain::of(seed, form) };
            // (the face is not painted here, so there is nothing of it to be seen through)
            let living = !s[1].idx.is_empty();
            bale::bale(if living { &s[..] } else { &s[..1] }, living, &Press::shut(&far, seed), form, &g)
        };
        Ready { how, body, face, lying, mid, far, seed, bale }
    }
}
fn measured(s: &[Skin]) -> Far {
    Far::weighed(s.iter().flat_map(|s| {
        s.idx.chunks_exact(3).flat_map(|t| {
            let v = [0, 1, 2].map(|k| s.pos[t[k] as usize]);
            let a = (v[1] - v[0]).cross(v[2] - v[0]).length() / 3.0;
            v.map(|v| (v, a))
        })
    }))
}
/// Somebody who has run up to there, and set again: their own skin where it has got to, scorched and black where it has run.
fn slag(s: &[Skin], far: &Far, much: f32, seed: u64) -> Bale {
    let half = far.half;
    let p = Press { line: half.y * (2.0 * much - 1.0), heat: 1.0, ..Press::on(far, Vec3::new(half.x + 0.5, half.y, half.z + 0.5), 0.0, seed) };
    let done: Vec<Skin> = s.iter().map(|s| {
        let pos: Vec<Vec3> = s.pos.iter().map(|q| p.inside(*q)).collect();
        let tint = s.pos.iter().zip(&s.tint).map(|(q, t)| {
            // (as `press_burns` has it, gone cold)
            let n = bloom_mill::dice::soft(q.x * 21.0 + q.y * 9.0, q.z * 21.0 - q.y * 13.0, seed);
            let warm = ((p.line - q.y) * 4.0 + 0.6).clamp(0.0, 1.0);
            let (a, b) = (smooth(0.05, 0.40, warm), smooth(0.35, 0.85, warm + 0.25 * n - 0.12));
            let c = [0.42f32, 0.24, 0.14].map(|k| 1.0 + (k - 1.0) * a);
            [0, 1, 2, 3].map(|i| if i == 3 { t[3] } else { (t[i] as f32 * (c[i] * (1.0 - b) + 0.016 * (0.4 + 1.4 * n) * b)).max(2.0 * b) as u8 })
        }).collect();
        Skin { pos, tint, ..s.clone() }
    }).collect();
    let mut v = done.into_iter();
    Bale { body: v.next().unwrap_or_default(), face: v.next().unwrap_or_default(), room: half, ..Bale::default() }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Something finished as a surface, so far up from the ground, all of it fast to the one bone there is. Which way each corner looks is worked out anew.
fn surf(s: &Skin, up: Vec3) -> Surf {
    let mut n = vec![Vec3::ZERO; s.pos.len()];
    for t in s.idx.chunks_exact(3) {
        let v = [0, 1, 2].map(|k| s.pos[t[k] as usize]);
        let f = (v[2] - v[0]).cross(v[1] - v[0]);
        t.iter().for_each(|i| n[*i as usize] += f);
    }
    Surf {
        pos: s.pos.iter().map(|p| (*p + up).into()).collect(),
        nrm: n.iter().map(|n| n.normalize_or(Vec3::Y).into()).collect(),
        uv: s.uv.iter().map(|u| (*u).into()).collect(),
        col: s.tint.clone(),
        bone: vec![[B::Head as u8, 0, 0, 0]; s.pos.len()],
        wgt: vec![[1.0, 0.0, 0.0, 0.0]; s.pos.len()],
        idx: s.idx.clone(),
    }
}
fn sheet(s: &Skin) -> Canvas {
    Canvas { w: s.w, h: s.h, px: s.px.clone() }
}
/// Somebody who has been pressed, as `body::build::build` gives everybody: their middle over the ground they stand on, their face in front, and living.
pub fn build(p: &PersonLook, f: &Figure, q: &Pressed) -> PersonMesh {
    let was = form::build(p, &whole(f, q));
    let lay_about = q.torso.is_none() && q.how != How::Slag && q.limbs.iter().any(|l| l.is_some());
    let bale = if lay_about { among(&was, q) } else { Ready::of(&was, q.how, q.size(), q.much, q.seed, q.lot).bale };
    let shape = f.shape();
    // (what has run stands on what it has run to)
    let up = Vec3::Y * if q.how == How::Cube { q.size[1] * 0.5 } else { bale.room.y };
    let atlas = if q.how == How::Slag { was.atlas } else { sheet(&bale.body) };
    PersonMesh { body: surf(&bale.body, up), face: surf(&bale.face, up), atlas, look: was.look, rest: Rest::new(&shape), shape }
}
/// The outline of somebody who is a block: all of it is head, it has no neck to stand on, and its eyes are wherever they have got to. (That is told by what sort of head it
/// is: a round one goes in among the others, and a square one stays on top.)
pub(super) fn outline(head: Shape, class: Class, q: &Pressed) -> Shape {
    let s = q.size() * PX;
    let eyes = match q.how { How::Cube => s.y * if matches!(class, Class::Nandroid | Class::Fembot) { 0.60 } else { 0.86 }, How::Plate => s.y - head.head_h * 0.62, _ => (s.y - head.head_h * 0.55).max(s.y * 0.4) };
    let mut h = head.only_head();
    (h.head_w, h.head_d, h.h, h.chin, h.neck_r, h.block) = (s.x, s.z, s.y, 0.0, s.x.min(s.z) * 0.5, Some(eyes));
    h
}
/// A piece with nobody using it, as it was on the body it was made for, with everything that moves it.
fn piece(l: &Lump) -> PersonMesh {
    let f = Figure::lump(&Lump { pressed: None, ..*l });
    let m = form::make(&f, None, l.limb.seed as u64);
    PersonMesh { body: m.body.finish(form::FACET, 1.0 / PX, Vec2::splat(ATLAS as f32)), face: m.face.finish(form::FACET, 1.0 / PX, Vec2::splat(FACE as f32)), atlas: m.atlas, look: form::face_of(&f, l.limb.seed as u64), rest: m.rest, shape: m.shape }
}

/// Pieces as they lie in a mould before it shuts, `side` wide: one in the middle and the others round it, each along one of the sides, so that one sees what it was; and whoever looks out, in front.
/// `who`: somebody whose head has got in there with them; their face comes last, and is not painted, for it lives.
fn thrown(v: &[Lump], who: Option<&PersonMesh>, cube: bool, side: f32, seed: u32) -> Vec<Skin> {
    let mut dice = Rng::new(hash(seed as u64, &[0xB175]));
    let mut order: Vec<&Lump> = v.iter().collect();
    // (whoever looks out goes in last, and the heaviest first)
    let first = |l: &Lump| if l.limb.seat == Seat::Head { -1.0 } else { l.mass() };
    order.sort_by(|a, b| first(b).total_cmp(&first(a)));
    let mut s: Vec<Skin> = vec![];
    let n = order.len() + who.is_some() as usize;
    let pieces = order.into_iter().map(|l| (piece(l), l.limb.seat, seed ^ l.limb.seed, false)).chain(who.map(|p| (p.clone(), Seat::Head, seed, true)));
    for (i, (p, seat, own, lives)) in pieces.enumerate() {
        let limb = seat.arm() || seat.leg();
        let fr = if cube && limb { bent(&p.rest, seat, own) } else if cube { packed(&p, own, Vec3::splat(side * 1.1)) } else { laid(&p.rest, own) };
        let m: Vec<Affine3A> = (0..NB).map(|i| fr.skin(&p.rest, i)).collect();
        let mut one = vec![skin(&p.body, &p.atlas, &m)];
        if !p.face.idx.is_empty() {
            one.push(skin(&p.face, &if lives { Canvas::new(1, 1) } else { crate::body::face::paint(&p.look, &Default::default()) }, &m));
        }
        let (mid, half) = squash::room(one.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
        let near = |d: &mut Rng, k: f32| Vec3::new(d.range(-k, k), d.range(-k, k), d.range(-k, k));
        let (turn, to) = if seat == Seat::Head {
            (Quat::from_rotation_z(dice.range(-0.4, 0.4)), if n > 1 { near(&mut dice, 0.10) * side + Vec3::NEG_Z * if cube { side * 0.46 } else { 0.10 } } else { Vec3::ZERO })
        } else if cube && limb {
            // (what is in front is behind whoever looks out)
            let way = [Vec3::NEG_Z, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::Z, Vec3::NEG_Y][(i + if who.is_some() { 1 } else { (seed % 2) as usize }) % 6];
            let a = near(&mut dice, 9.0);
            let q = Quat::from_axis_angle(way, dice.range(0.0, 6.28)) * Quat::from_rotation_arc(Vec3::X, way) * euler(a.into());
            (q, (way * (0.40 - 0.13 * (i / 6) as f32) + near(&mut dice, 0.08)) * side)
        } else if cube {
            let a = near(&mut dice, 16.0);
            let q = Quat::from_rotation_y(dice.below(4) as f32 * 1.5708) * Quat::from_rotation_z(dice.below(4) as f32 * 1.5708) * euler(a.into());
            let way = [Vec3::ZERO, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::Z, Vec3::NEG_Y][if i == 0 { 0 } else { 1 + (i - 1 + (seed % 6) as usize) % 6 }];
            (q, (way * (0.42 + 0.10 * (i / 7) as f32) + near(&mut dice, 0.10)) * side)
        } else {
            let a = i as f32 * 2.4 + dice.range(0.0, 0.8);
            let out = if i == 0 { 0.0 } else { 0.30 * (i as f32).sqrt() * half.max_element().max(0.2) };
            (Quat::from_rotation_z(dice.range(-3.1, 3.1)), Vec3::new(a.cos() * out, a.sin() * out, 0.02 * i as f32))
        };
        for mut o in one {
            o.pos.iter_mut().for_each(|p| *p = turn * (*p - mid) + to);
            s.push(o.finer(if cube { grain(side * 0.5) } else { 0.06 }).0);
        }
    }
    let (mid, _) = squash::room(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
    s.iter_mut().for_each(|s| s.pos.iter_mut().for_each(|p| *p -= mid));
    s
}
/// What a mould makes of that, so large (half, metres).
fn shut_on(s: &[Skin], living: bool, half: Vec3, cube: bool, seed: u32, lot: Option<u32>) -> Bale {
    let form = if cube { Form::Block } else { Form::Plate };
    let far = measured(s).into(if cube { half } else { Vec3::new(9.0, 9.0, half.z) });
    let g = Grain::of(seed as u64, form);
    // (there is no face to know them by, and so it has to be the rest: they have not broken quite so small)
    let g = Grain { wires: if lot.is_some() && cube { 2 } else { 0 }, number: lot, plate: g.plate * 1.2, shards: g.shards * 0.4, seams: g.seams * 0.7, ..g };
    bale::bale(s, living, &Press::shut(&far, seed as u64), form, &g)
}
/// Somebody of whom there was only a head, and what was lying about in the mould with it: arms and legs of whomever, all in one block, and in one side of that somebody who looks out.
fn among(head: &PersonMesh, q: &Pressed) -> Bale {
    let (cube, v) = (q.how == How::Cube, q.limbs.iter().flatten().map(|l| Lump::from(*l)).collect::<Vec<_>>());
    let s = thrown(&v, Some(head), cube, q.size[0], q.seed);
    shut_on(&s, true, q.size() * 0.5, cube, q.seed, q.lot)
}
/// Pieces with nobody in them, pressed together: a trunk and what is on it, five arms, whatever there was. `side`: how wide the mould is, or how thick the plate,
/// metres (0: as is usual, by their weight). A head among them looks out in front, whether anybody is in it or not.
pub fn of_parts(v: &[Lump], how: How, side: f32, seed: u32, lot: Option<u32>) -> Loose {
    let cube = how == How::Cube;
    let side = if side > 0.0 { side } else if cube { mould_for(v.iter().flat_map(|l| l.all())) } else { THIN };
    let b = shut_on(&thrown(v, None, cube, side, seed), false, Vec3::splat(side * 0.5), cube, seed, lot);
    let body = if how == How::Strips { bale::strips(&b, seed as u64) } else { b.body };
    let (mid, half) = squash::room(body.idx.iter().map(|i| body.pos[*i as usize]));
    Loose { body: surf(&body, -mid), face: Surf::default(), atlas: sheet(&body), mien: Canvas::filled(1, 1, crate::color::Rgb::BLACK), lo: -half, hi: half, mid: Vec3::ZERO, root: Affine3A::IDENTITY }
}
/// A thing by itself that has been pressed (`Lump::pressed`): each of its parts is only one of those that are in it.
pub(super) fn loose(l: &Lump, how: How) -> Loose {
    // (a trunk and its limbs were one thing when they went in)
    let together = l.limb.seat == Seat::Torso && l.on.iter().enumerate().all(|(i, q)| q.is_none_or(|q| q.seat.goes(Seat::LIMBS[i])));
    let v: Vec<Lump> = if together { vec![Lump { pressed: None, ..*l }] } else { l.all().map(|q| Lump::from(*q)).collect() };
    of_parts(&v, how, 0.0, l.limb.seed, None)
}
/// Half the room such a thing takes up, metres: near enough, and asked many times a second.
pub(crate) fn bulk(l: &Lump, how: How) -> Vec3 {
    let kilos = l.mass();
    match how {
        How::Cube => Vec3::splat(mould_for(l.all()) * 0.5),
        How::Plate => {
            let (lo, hi) = Lump { pressed: None, ..*l }.bulk();
            let s = (hi - lo) * 0.6;
            Vec3::new(s.x.max(0.1), s.y.max(0.1), THIN * 0.5)
        }
        _ => Vec3::new(0.40, 0.11, 0.30) * (kilos / 40.0).cbrt().clamp(0.4, 2.2),
    }
}

#[cfg(test)]
mod tests {
    use super::super::book;
    use super::*;
    use crate::body::shape::Condition;
    use crate::body::wardrobe::{Garment, Outfit, Pattern};

    fn look(d: &Droid) -> PersonLook {
        let mut outfit = Outfit::default();
        if d.class() == Class::Nandroid {
            outfit.put(Garment::named("nanuniform", 0x4A66C4, 0xF2F0EC, Pattern::Solid, 1));
        }
        PersonLook { pheno: d.model().build.person(0.0), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit, seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(std::sync::Arc::new(Figure::of(d, Cast::plain(), 1.0))), cuckoo: None }
    }
    fn one(c: Class, model: u8, seed: u64) -> Droid {
        let mut d = Droid::new(c, model, &mut Rng::new(seed));
        d.head.soul = 77;
        d
    }
    fn drawn(d: &Droid) -> PersonMesh {
        crate::body::build::build(&look(d))
    }
    fn span<'a>(p: impl Iterator<Item = &'a [f32; 3]>) -> (Vec3, Vec3) {
        p.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))))
    }
    /// How much of a face is behind a hole in the painting of the front of its block, of all there is of it. (Some of them have hardly more than a slit to see through.)
    fn seen(p: &PersonMesh) -> f32 {
        // (the front is the first picture on the sheet)
        let front: Vec<Vec2> = (0..p.body.pos.len()).filter(|i| p.body.nrm[*i][2] < -0.8).map(|i| Vec2::from(p.body.uv[i]) * Vec2::new(p.atlas.w as f32, p.atlas.h as f32)).collect();
        let (lo, hi) = front.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let (mut all, mut gone) = (0, 0);
        for y in lo.y as i32..hi.y as i32 {
            for x in lo.x as i32..hi.x as i32 {
                all += 1;
                gone += (p.atlas.px[(y * p.atlas.w + x) as usize][3] < 128) as i32;
            }
        }
        let (a, b) = span(p.body.pos.iter());
        let front = gone as f32 / all.max(1) as f32 * (b.x - a.x) * (b.y - a.y);
        let whole: f32 = p.face.idx.chunks_exact(3).map(|t| { let v = [0, 1, 2].map(|k| Vec3::from(p.face.pos[t[k] as usize]).truncate()); ((v[1] - v[0]).perp_dot(v[2] - v[0]) * 0.5).abs() }).sum();
        front / whole.max(1e-5)
    }

    /// Every model of every class goes into the mould that is made for its weight and fills it: nothing stands out of it, it stands on the ground, and whoever it is looks
    /// out in front.
    #[test]
    fn every_model_fits_its_mould() {
        let t = std::time::Instant::now();
        let mut least = (1.0f32, String::new());
        for c in Class::ALL {
            for m in 0..book::models(c).len() as u8 {
                let mut d = one(c, m, 40 + m as u64);
                let kilos = d.mass();
                assert!(d.press(How::Cube, Vec3::ZERO, 0.0, m as u32 * 7 + 1, 1.0, 0));
                let side = mould(kilos);
                let p = drawn(&d);
                let (lo, hi) = span(p.body.pos.iter());
                let name = format!("{} {}", c.name(), d.model().name);
                assert!(lo.x > -side * 0.5 - 1e-3 && hi.x < side * 0.5 + 1e-3 && lo.z > -side * 0.5 - 1e-3 && hi.z < side * 0.5 + 1e-3 && lo.y > -1e-3 && hi.y < side + 1e-3, "{name}: {lo} .. {hi} in a mould of {side}");
                assert!((hi - lo).min_element() > side * 0.93, "{name} rattles in it: {:?} in {side}", hi - lo);
                let (a, b) = span(p.face.idx.iter().map(|i| &p.face.pos[*i as usize]));
                // (some have a face that goes round to the ears, and a cage before it: it is in front all the same. How much of it one sees is asked below)
                // (a face lies two centimetres and a bit behind the wall, however small the block is: in one of twenty that is a good part of the way)
                assert!(a.y > 0.0 && b.y < side && a.z < (side * -0.40).max(side * -0.5 + 0.03), "{name}: its face is at {a} .. {b} in a mould of {side}");
                let s = seen(&p);
                if s < least.0 { least = (s, name.clone()); }
                assert!(s > 0.30, "{name}: one sees {:.1} % of its face", s * 100.0);
                assert!(p.body.idx.len() / 3 <= 5200 && p.atlas.w * p.atlas.h <= 420 * 280, "{name}: {} triangles, {} x {}", p.body.idx.len() / 3, p.atlas.w, p.atlas.h);
                assert!((p.shape.h / PX - side).abs() < 1e-3 && p.shape.block.is_some());
            }
        }
        eprintln!("{:.1} s; the least of a face: {} with {:.1} %", t.elapsed().as_secs_f32(), least.1, least.0 * 100.0);
    }

    /// Whatever way a face has been made, the head under it is turned so that it looks out in front when they are folded: also of those whose face is wound the other way, or goes all round them.
    #[test]
    fn folded_they_look_ahead() {
        for c in Class::ALL {
            for m in 0..book::models(c).len() as u8 {
                let p = drawn(&one(c, m, 40 + m as u64));
                let fr = packed(&p, m as u32 * 7 + 1, Vec3::splat(0.6));
                let ahead = fr.skin(&p.rest, B::Head.i()).transform_vector3(Vec3::NEG_Z);
                assert!(ahead.dot(Vec3::NEG_Z) > 0.8, "{} {}: folded it looks {ahead:.2}", c.name(), book::models(c)[m as usize].name);
            }
        }
    }

    /// Some are folded so that their head comes to lie high over all the rest of them, or off at one side: they look out of the front of their block as well, and not up at the lid.
    #[test]
    fn whoever_is_in_a_block_looks_out_of_the_front_of_it() {
        for (name, seed) in [("Palisade", 85), ("Bulwark", 61), ("Burro", 58), ("Samovar", 9400), ("Bead", 92), ("Bead", 408), ("Bead", 9703)] {
            let (c, m) = Class::ALL.into_iter().flat_map(|c| (0..book::models(c).len() as u8).map(move |m| (c, m))).find(|q| book::models(q.0)[q.1 as usize].name == name).expect("there is one of that name");
            let mut d = one(c, m, 40 + m as u64);
            assert!(d.press(How::Cube, Vec3::ZERO, 0.0, seed, 1.0, 0));
            let s = seen(&drawn(&d));
            assert!(s > 0.33, "{name}, {seed}: one sees {:.1} % of its face", s * 100.0);
        }
    }

    /// Two go into one mould, one over the other, and each of them is half of the block that comes out of it: as wide as that, and half as high, with a face in front. They
    /// stand on one another like two bricks.
    #[test]
    fn two_in_one_mould() {
        for (c, m) in [(Class::Nandroid, 2), (Class::Basic, 1), (Class::Fembot, 5), (Class::Labor, 0)] {
            let mut d = one(c, m, 3);
            let room = Vec3::new(0.75, 0.375, 0.75);
            assert!(d.press(How::Cube, room, 0.0, 11, 1.0, 0) && d.describe().contains("a block"), "{}", d.describe());
            let p = drawn(&d);
            let (lo, hi) = span(p.body.pos.iter());
            assert!((lo - Vec3::new(-0.375, 0.0, -0.375)).abs().max_element() < 0.03 && (hi - Vec3::new(0.375, 0.375, 0.375)).abs().max_element() < 0.03, "{lo} .. {hi}");
            assert!(seen(&p) > 0.30, "{}: {:.3}", c.name(), seen(&p));
        }
    }

    /// The cube of somebody without legs has none in it, and of whoever was only a head there is only the head; what is in it is what was put into it, and that comes
    /// back when it is cut open: broken, or as good as.
    #[test]
    fn what_is_in_it_is_what_went_in() {
        for lose in [&[][..], &[Seat::LegL, Seat::LegR], &[Seat::ArmL, Seat::ArmR, Seat::LegR], &[Seat::Torso]] {
            for how in [How::Cube, How::Plate, How::Slag] {
                let mut d = one(Class::Basic, 2, 9);
                lose.iter().for_each(|s| { d.take(*s); });
                let (was, mass) = (d.clone(), d.mass());
                assert!(d.press(how, Vec3::ZERO, 0.4, 5, 3.0, 12));
                let q = d.pressed.clone().expect("just now");
                assert!(q.torso == was.torso && q.limbs == was.limbs && (d.mass() - mass).abs() < 1e-3 && d.key() != was.key() && d.head == was.head);
                assert!(d.go() == super::super::Go::Not && d.worth() < was.worth() + 1e-3 && d.able().sight < was.able().sight);
                let p = drawn(&d);
                assert!(!p.body.idx.is_empty() && !p.face.idx.is_empty());
                // ---- nothing in it was ever moved by a bone of a limb that was not there
                let w = whole(&Figure::of(&d, Cast::plain(), 1.0), &q);
                let r = Ready::of(&form::build(&look(&was), &w), how, q.size(), q.much, q.seed, None);
                for s in lose.iter().filter(|s| **s != Seat::Torso) {
                    assert!(r.body.idx.iter().all(|i| !crate::body::build::descends(B::from_index(holds(&r.body, *i as usize)), s.bone())), "{how:?}: there is a {} in it", s.name());
                }
                // ---- and out again
                let back = d.cut_open();
                assert_eq!(back.len(), was.all().count() - 1);
                assert!(d.pressed.is_none() && d.cut_open().is_empty() && d.head.grade + 1 == was.head.grade && d.own == was.own);
                for s in &Seat::ALL[1..] {
                    assert!(match (d.limb(*s), was.limb(*s)) { (Some(a), Some(b)) => a.grade <= 1 && a.seed == b.seed && a.first == b.first, (None, None) => true, _ => false }, "{}", s.name());
                }
            }
        }
    }

    /// Whoever is only a head by the time they go in, and does not go in alone: arms and legs that belonged to others are in one block with them, and they look out of it. A trunk
    /// would have been taken in with everything that is on it; and nothing of all that is theirs when somebody cuts it open.
    #[test]
    fn a_head_goes_in_with_what_was_lying_about() {
        let mut d = one(Class::Nandroid, 3, 5);
        let own = d.take(Seat::Torso).expect("it has one");
        let mut v: Vec<Lump> = [(Class::Basic, Seat::ArmL), (Class::Labor, Seat::ArmL), (Class::Fembot, Seat::LegR), (Class::Basic, Seat::LegL)].into_iter().map(|(c, s)| Lump::from(*one(c, 0, 7).limb(s).expect("it has one"))).collect();
        assert!(d.press(How::Cube, Vec3::splat(0.5), 0.0, 4, 1.0, 0));
        let q = d.pressed.as_deref_mut().expect("just now");
        assert!(q.size[0] < 0.3 && q.holds() == "nothing but the head", "alone in a large one it is pressed as small as it goes: {:?}", q.size);
        assert!(v.iter().all(|l| q.takes_in(l)) && q.limbs.iter().all(|l| l.is_some()) && !q.takes_in(&v[0]) && !q.takes_in(&own));
        assert_eq!(q.holds(), "the head, both arms and both legs that were lying about, and no trunk");
        let (p, side) = (drawn(&d), d.block().expect("just now").size[0]);
        let (lo, hi) = span(p.body.pos.iter());
        assert!((0.3..0.5).contains(&side) && lo.y > -1e-3 && hi.y < side + 1e-3 && (hi - lo).min_element() > side * 0.93 && !p.face.idx.is_empty() && seen(&p) > 0.30, "{lo} .. {hi} in {side}, {:.2}", seen(&p));
        assert!(d.cut_open().is_empty() && d.torso.is_none() && d.limbs == [None; 4]);
        // (and somebody with a trunk who had lost an arm has got one)
        let mut d = one(Class::Basic, 1, 8);
        d.take(Seat::ArmR);
        assert!(d.press(How::Cube, Vec3::ZERO, 0.0, 4, 1.0, 0));
        let q = d.pressed.as_deref_mut().expect("just now");
        assert!(q.takes_in(&v.remove(0)) && !q.takes_in(&v[0]) && q.holds() == "all of it");
    }

    /// There is no socket left in a block: nothing goes on it, it goes on nothing, and it says why. It cannot be made what it is already; but a cube can still be rolled out, and what is in
    /// it is what was in it before.
    #[test]
    fn nothing_goes_on_a_cube() {
        let (mut d, mut other) = (one(Class::Nandroid, 0, 3), one(Class::Basic, 0, 4));
        let arm = other.take(Seat::ArmL).expect("it has one");
        d.take(Seat::ArmL);
        assert!(d.would(&arm, Seat::ArmL).is_ok());
        assert!(d.press(How::Cube, Vec3::splat(0.5), 0.0, 1, 1.0, 0) && !d.press(How::Cube, Vec3::ZERO, 0.0, 1, 1.0, 0) && !d.clone().press(How::Strips, Vec3::ZERO, 0.0, 1, 1.0, 0));
        for s in Seat::ALL {
            assert!(matches!(d.would(&arm, s), Err(super::super::Wont::Pressed)));
        }
        let cube = Lump::pressed(&[arm, Lump::from(*other.limb(Seat::LegR).expect("it has one"))], How::Cube).expect("there is something");
        assert!(matches!(other.would(&cube, Seat::ArmL), Err(super::super::Wont::Pressed)) && cube.all().count() == 2 && cube.worth() < arm.worth());
        let (mut flat, was) = (d.clone(), d.pressed.clone().expect("just now"));
        assert!(flat.press(How::Plate, Vec3::ZERO, 0.0, 2, 5.0, 3) && flat.pressed.as_ref().is_some_and(|q| q.how == How::Plate && q.torso == was.torso && q.limbs == was.limbs && q.size[2] < 0.05 && q.size[1] > 1.0));
        assert!(d.describe().contains("a cube") && d.describe().contains(d.model().name) && !d.describe().contains("only a"), "{}", d.describe());
    }

    /// A bar is rolled into a plate, and that goes through the next pair of rolls as well: thinner each time, and never thicker again; and what is in it is what was in it before.
    #[test]
    fn a_plate_can_be_made_a_thinner_one() {
        let mut d = one(Class::Nandroid, 0, 3);
        assert!(d.press(How::Cube, Vec3::new(0.30, 1.20, 0.30), 0.0, 1, 1.0, 0));
        let was = d.pressed.clone().expect("just now");
        for (i, thick) in [0.16f32, 0.11, 0.075, 0.05, 0.03].into_iter().enumerate() {
            assert!(d.press(How::Plate, Vec3::splat(thick), 0.0, 2, 2.0 + i as f64, 0), "{thick}");
            let q = d.pressed.clone().expect("just now");
            assert!(q.how == How::Plate && (q.size.into_iter().fold(f32::MAX, f32::min) - thick).abs() < 1e-3, "{:?}", q.size);
            assert!(q.torso == was.torso && q.limbs == was.limbs);
            for no in [Vec3::splat(thick), Vec3::splat(0.2), Vec3::ZERO] { assert!(!d.press(How::Plate, no, 0.0, 2, 9.0, 0) && d.pressed.as_deref() == Some(&*q)); }
        }
    }

    /// What becomes of somebody follows from how the machine will stand when it is over: walls make a cube, a hammer and rolls make a plate, jaws and teeth leave nobody, and a fire what it has
    /// not got to.
    #[test]
    fn it_is_known_before_what_will_come_out() {
        let c = Crush { room: Affine3A::IDENTITY, from: Vec3::ONE, now: Vec3::splat(0.25), fill: 1.0, nip: None, heat: 0.0, line: -9.0, through: false, torn: 0.0 };
        assert_eq!(what_comes_out(&c), (How::Cube, Vec3::splat(0.5), 0.0));
        // (two in one mould, one over the other: each is half of a block)
        assert_eq!(what_comes_out(&Crush { now: Vec3::new(0.375, 0.1875, 0.375), ..c }), (How::Cube, Vec3::new(0.75, 0.375, 0.75), 0.0));
        assert_eq!(what_comes_out(&Crush { now: Vec3::new(1.0, 0.015, 1.0), ..c }).0, How::Plate);
        let rolls = Crush { nip: Some((0.9, 0.8)), now: Vec3::new(1.0, 1.0, 0.0125), through: true, ..c };
        assert_eq!(what_comes_out(&rolls), (How::Plate, Vec3::splat(0.025), 0.0));
        assert_eq!((what_comes_out(&Crush { torn: 0.04, ..rolls }).0, what_comes_out(&Crush { through: false, ..rolls }).0), (How::Strips, How::Strips));
        let (how, _, much) = what_comes_out(&Crush { heat: 1.0, line: 0.2, now: Vec3::ONE, ..c });
        assert!(how == How::Slag && (much - 0.6).abs() < 1e-3);
        assert!(seed_of(5, 9) != seed_of(5, 10) && seed_of(5, 9) != seed_of(6, 9) && seed_of(5, 9) == seed_of(5, 9));
    }

    /// What has nobody in it is pressed as well: arms and legs of several people, a trunk and what is on it. It lies in the room that whoever asks quickly is told, more or
    /// less, and there is no face in it that lives.
    #[test]
    fn five_arms_make_a_cube() {
        let mut v = vec![];
        for k in 0..5u64 {
            let mut d = one([Class::Basic, Class::Nandroid, Class::Fembot, Class::Labor, Class::Basic][k as usize], k as u8, k);
            v.push(d.take([Seat::ArmL, Seat::ArmR, Seat::LegL][k as usize % 3]).expect("it has one"));
        }
        for how in [How::Cube, How::Plate, How::Strips] {
            let l = Lump::pressed(&v, how).expect("there is something");
            assert!((l.mass() - v.iter().map(|l| l.mass()).sum::<f32>()).abs() < 1e-3 && l.label().starts_with(how.word()), "{}", l.label());
            let q = form::loose(&l);
            assert!(q.face.idx.is_empty() && q.body.idx.len() > 300);
            let half = l.bulk().1;
            if how == How::Cube {
                assert!((q.hi - half).abs().max_element() < 0.02, "{:?} and {half:?}", q.hi);
            }
            assert!(q.lo.is_finite() && q.hi.max_element() < 1.2 && (how != How::Plate || q.hi.z < 0.05), "{how:?}: {:?}", q.hi);
        }
    }

    /// What is baked is what the card shows at the last moment: every corner of the living body is, when the walls have shut, where the block has its side, and the same numbers go
    /// to both. And whoever asks twice is given the same.
    #[test]
    fn it_is_ready_before_it_begins() {
        let d = one(Class::Fembot, 1, 6);
        let p = drawn(&d);
        let size = size_of(&Figure::of(&d, Cast::plain(), 1.0), How::Cube, Vec3::ZERO, 0.0, 8);
        let (a, b) = (Ready::of(&p, How::Cube, size, 0.0, 8, Some(417)), Ready::of(&p, How::Cube, size, 0.0, 8, Some(417)));
        assert!(a.bale == b.bale && a.far == b.far && a.lying.0.iter().zip(&b.lying.0).all(|(a, b)| a.abs_diff_eq(*b, 0.0)));
        // (cut finer, and still moved by the same bones)
        assert!(a.body.pos.len() > p.body.pos.len() && a.body.wgt.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3));
        let press = Press::shut(&a.far, a.seed);
        let m: Vec<Affine3A> = (0..NB).map(|i| a.lying.skin(&p.rest, i)).collect();
        let (mut near, mut n) = (0, 0);
        for i in 0..a.body.pos.len() {
            let q = (0..4).map(|k| m[a.body.bone[i][k] as usize].transform_point3(Vec3::from(a.body.pos[i]) * PX) / PX * a.body.wgt[i][k]).sum::<Vec3>() - a.mid;
            let q = press.inside(q) / a.bale.room;
            assert!(q.abs().max_element() < 1.0 + 1e-3, "{q}");
            n += 1;
            near += (q.abs().max_element() > 0.86) as i32;
        }
        assert!(near * 10 > n * 9, "{near} of {n} lie under its skin");
    }
}
