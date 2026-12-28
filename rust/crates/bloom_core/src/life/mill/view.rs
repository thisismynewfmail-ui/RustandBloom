//! Where everybody is, and how they are held: at this moment, or a little later.
//!
//! It is worked out from how far the plant has got and from nothing else, in one place. The books ask it (`Society::whereabouts`), the stage asks it twenty
//! times a second and puts people there, and whoever draws it all asks it once more for every picture, so many hundredths of a second on, from a copy
//! ([`Picture`]). So a wrist is where the clamp is, whoever is asked.

use super::floor::{Floor, To};
use super::*;
use crate::civ::track::{How, SHANK};
use crate::world::rig::{self, Cue, Grip, Held, Joints, Sitter, Sort};
use glam::{Affine3A, Quat, Vec3};

/// Seconds it takes for whatever has changed hands to be wholly where it is now.
pub(super) const EASE: f32 = 0.35;

/// Which way somebody faces who goes that way.
pub fn yaw_along(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}
fn turn_to(a: f32, b: f32, k: f32) -> f32 {
    let d = (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    a + d * k
}

impl Mill {
    /// The moment a machine is at. Whoever is near fills in the rest: who looks on, who speaks (`Stage::cues_of`).
    pub fn cue(&self, f: &Floor, k: usize) -> Cue {
        let q = &self.stations[k];
        let load = self.held(k, 0).and_then(|l| l.cargo);
        let hands = q.hands.iter().enumerate().skip(1).filter(|h| *h.1 != 0).fold(0u8, |a, (i, _)| a | 1 << i);
        let mut c = Cue { run: q.run * self.pace.clamp(0.3, 2.0), hands, ..q.cue(load) };
        // the chain goes by what it has run, and not by the clock: what lies in a tray has to stay in it
        if q.kind == crate::world::props::p::THROAT {
            if let Some(g) = f.lines.iter().position(|l| l.t.how == How::Lift).and_then(|k| self.lines.get(k)) {
                (c.t, c.run) = (g.far as f32 * 32.0 / 20.0, g.run * self.pace.clamp(0.3, 2.0));
            }
        }
        if let Some(l) = load {
            c.seats[0] = Sitter { here: true, awake: l.awake as u8 as f32, voice: 0.0, fear: l.fear };
        }
        c
    }
    /// Where a load is, in the world, metres: the end of the neck of somebody or of a head, the middle of anything else. `later`: so many seconds on.
    pub fn grip(&self, f: &Floor, l: &Load, later: f32) -> Option<Grip> {
        self.grip_by(f, l, later, &|k| self.stood(f, k, later))
    }
    /// How one of its machines stands, so many seconds on.
    fn stood(&self, f: &Floor, k: usize, later: f32) -> Arc<(Cue, Joints)> {
        let c = self.cue(f, k).later(later);
        let j = f.stands[k].rig.posed(&c);
        Arc::new((c, j))
    }
    /// The same, for whoever has worked out already how the machines stand.
    fn grip_by(&self, f: &Floor, l: &Load, later: f32, stood: &dyn Fn(usize) -> Arc<(Cue, Joints)>) -> Option<Grip> {
        let now = self.pose_by(f, l, later, stood)?;
        let k = (l.fresh + later) / l.ease.max(0.05);
        let (Some(was), true) = (l.was, k < 1.0) else { return Some(now) };
        // from hand to hand
        let k = rig::ease(k.clamp(0.0, 1.0));
        let (_, qa, a) = was.to_scale_rotation_translation();
        let (_, qb, b) = now.at.to_scale_rotation_translation();
        Some(Grip { at: Affine3A::from_rotation_translation(qa.slerp(qb, k), a.lerp(b, k)), ..now })
    }
    pub(super) fn pose(&self, f: &Floor, l: &Load, later: f32) -> Option<Grip> {
        self.pose_by(f, l, later, &|k| self.stood(f, k, later))
    }
    fn pose_by(&self, f: &Floor, l: &Load, later: f32, stood: &dyn Fn(usize) -> Arc<(Cue, Joints)>) -> Option<Grip> {
        match l.spot {
            Spot::In { st, hand } => {
                let s = f.stands.get(st as usize)?;
                let q = stood(st as usize);
                Some(out(s.at, (s.rig.hold)(&q.0, &q.1, hand)?))
            }
            Spot::Kept { st, place } => {
                let s = f.stands.get(st as usize)?;
                let (c, j) = &*stood(st as usize);
                if super::stores::stores(s.q.kind) {
                    // (it stands where it was put, whatever the hands are at meanwhile: that is asked as if it were all there is)
                    let q = Cue { load: l.cargo.map(|x| Cargo { to: place, ..x }), beat: Beat::new(IDLE, 6.0), k: 0.0, ..*c };
                    return Some(out(s.at, (s.rig.hold)(&q, j, 0)?));
                }
                // (what does nothing with anybody only has to know how tall they are)
                Some(out(s.at, (s.rig.hold)(&Cue { load: l.cargo, ..*c }, j, place)?))
            }
            Spot::On { line, s } => {
                let t = f.lines.get(line as usize)?;
                let go = if l.waits != 0 || l.v.abs() < 1e-3 { 0.0 } else { l.v * later };
                let s = if t.t.round { s + go } else { (s + go).min(t.t.long()) };
                Some(on_track(t, l, s, later))
            }
        }
    }
}
/// From the machine to the world: a grip is in texels, and the world in metres.
fn out(at: Affine3A, g: Grip) -> Grip {
    let m = Affine3A { translation: g.at.translation / 32.0, ..g.at };
    Grip { at: at * m, ..g }
}
fn on_track(t: &super::floor::Line, l: &Load, s: f32, later: f32) -> Grip {
    let (p, d) = t.t.at(s);
    let c = l.cargo;
    match t.t.how {
        How::Rail => {
            // the way they go; and before a machine that will want them, turned for it
            let mut yaw = yaw_along(d);
            for q in &t.stops {
                let far = (q.s - s).abs();
                if far < 1.3 {
                    yaw = turn_to(yaw, q.yaw, rig::ease(1.0 - far / 1.3));
                }
            }
            let lift = c.map_or(0.0, |c| c.lift()) / 32.0;
            let [x, z, vx, vz] = l.swing;
            let (x, z) = ((x + vx * later).to_radians(), (z + vz * later).to_radians());
            // (they swing from the rail, and all of them goes along)
            let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::X);
            let side = flat.cross(Vec3::Y);
            let swing = Quat::from_axis_angle(side, -x) * Quat::from_axis_angle(flat, z);
            let at = p + swing * Vec3::new(0.0, lift - SHANK, 0.0);
            let pillory = c.filter(|c| c.sort == Sort::Body).map_or(Held::hung(), |c| yoked(&c));
            Grip { at: Affine3A::from_rotation_translation(swing * Quat::from_rotation_y(yaw), at), held: Held { sway: [l.swing[0] * 0.5, l.swing[1] * 0.5], ..pillory } }
        }
        How::Belt | How::Lift => {
            let half = c.map_or(0.1, |c| if c.sort == Sort::Head { 0.06 } else { c.half.y.min(c.half.z.max(3.0)) / 32.0 });
            Grip::new(Affine3A::from_rotation_translation(Quat::from_array(l.turn).normalize(), p + Vec3::from(l.off) + Vec3::Y * half))
        }
        How::Chute => {
            // they go down it as they fell into it
            let tilt = Quat::from_rotation_arc(Vec3::NEG_Y, (d + Vec3::NEG_Y * 0.2).normalize());
            let roll = Quat::from_rotation_y(l.seed as f32 * 0.7 + s * 1.3);
            let up = c.map_or(0.0, |c| if c.sort == Sort::Body { c.hip[1] / 32.0 } else { 0.0 });
            let q = tilt * roll;
            Grip { at: Affine3A::from_rotation_translation(q, p + q * Vec3::Y * up), held: Held { slack: 0.6, curl: 0.25, ..Held::hung() } }
        }
    }
}
/// In the yoke: the ring for the neck, and the cuffs at both ends of the bar behind the shoulders. (`world::rigs::yoke` holds them the same way.)
pub fn yoked(c: &Cargo) -> Held {
    use crate::droid::Seat;
    match rig::of(crate::world::props::p::NECK_YOKE).filter(|r| !std::ptr::fn_addr_eq(r.hold, rig::no_hold as fn(&Cue, &Joints, u8) -> Option<Grip>)) {
        Some(r) => {
            let q = Cue { load: Some(*c), full: 1.0, ..Cue::default() };
            (r.hold)(&q, &r.posed(&q), 0).map_or(Held::hung(), |g| g.held)
        }
        None => {
            let mut h = Held::hung();
            for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|s| c.has(s.1)) {
                h.at[i] = Some(Vec3::new(s.side() * (c.shoulder[0] + c.arm * 0.55), -c.shoulder[1] + 1.5, 2.0));
            }
            h
        }
    }
}

// ---------------------------------------------------------------------------------------- for whoever draws it

/// A copy of what there is to be seen of one plant at one moment: enough to say where everything is for some time after.
#[derive(Clone)]
pub struct Picture {
    pub lot: Place,
    pub floor: Arc<Floor>,
    /// everything that moves in it: the plant itself, without its accounts
    pub mill: Mill,
    /// station by station, with who looks on and who speaks
    pub cues: Vec<Cue>,
    stood: Stood,
}
/// How its machines stood when somebody last asked, and for which moment that was. Everything that is in one of them asks for the same one, one after another, and there may be forty in it.
#[derive(Default)]
struct Stood(parking_lot::Mutex<(u32, Vec<Option<Arc<(Cue, Joints)>>>)>);
impl Clone for Stood {
    fn clone(&self) -> Stood {
        Stood::default()
    }
}
impl Picture {
    pub fn new(lot: Place, floor: Arc<Floor>, mill: Mill, cues: Vec<Cue>) -> Picture {
        Picture { lot, floor, mill, cues, stood: Stood::default() }
    }
    /// How the joints of a machine stand, so many seconds on.
    pub fn joints(&self, k: usize, later: f32) -> Arc<(Cue, Joints)> {
        let mut q = self.stood.0.lock();
        if q.0 != later.to_bits() || q.1.len() != self.cues.len() {
            *q = (later.to_bits(), vec![None; self.cues.len()]);
        }
        q.1[k].get_or_insert_with(|| {
            let c = self.cues[k].later(later);
            let j = self.floor.stands[k].rig.posed(&c);
            Arc::new((c, j))
        }).clone()
    }
    /// Where a load is by then, and how it is held.
    pub fn grip(&self, l: &Load, later: f32) -> Option<Grip> {
        self.held(l, later).map(Grip::hangs)
    }
    /// (Whoever stands on their own feet is not hung by anything.)
    pub fn held(&self, l: &Load, later: f32) -> Option<Grip> {
        self.mill.grip_by(&self.floor, l, later, &|k| self.joints(k, later))
    }
    /// Where somebody sits who has a place in one of its machines: the end of their neck.
    pub fn seat(&self, prop: u32, place: u8, later: f32) -> Option<Affine3A> {
        let k = self.floor.stands.iter().position(|s| s.q.id == prop)?;
        let q = self.joints(k, later);
        let s = &self.floor.stands[k];
        (s.rig.hold)(&q.0, &q.1, place).map(|g| out(s.at, g).at)
    }
    /// The yokes there are to draw: where each hangs, how far it is shut, and on whom.
    pub fn yokes(&self, later: f32) -> impl Iterator<Item = (Affine3A, f32, &Load)> {
        self.mill.loads.iter().filter_map(move |l| {
            let Spot::On { line, .. } = l.spot else { return None };
            if self.floor.lines[line as usize].t.how != How::Rail {
                return None;
            }
            self.yoke(l.id, later)
        })
    }
    /// The same for one of them.
    pub fn yoke(&self, load: u32, later: f32) -> Option<(Affine3A, f32, &Load)> {
        let l = self.mill.load(load)?;
        let Spot::On { line, .. } = l.spot else { return None };
        if self.floor.lines[line as usize].t.how != How::Rail {
            return None;
        }
        let g = self.mill.pose(&self.floor, l, later)?;
        Some((g.at, if l.what == What::Yoke { 0.0 } else { 1.0 }, l))
    }
    /// Whatever is on its way that is nobody and has to be drawn: which, where its middle is, and how it is held. (Somebody is drawn by whoever draws people, and so is whoever
    /// has been somebody: `husks`.)
    pub fn things(&self, later: f32) -> impl Iterator<Item = (&Load, Grip)> {
        self.mill.loads.iter().filter(|l| matches!(l.what, What::Part(..) | What::Thing(_) | What::Loose(..) | What::Ingot(_))).filter_map(move |l| Some((l, self.grip(l, later)?)))
    }
    /// The bodies that nobody is in, and how each of them hangs just now.
    pub fn husks(&self) -> impl Iterator<Item = (&Load, &Droid, Grip)> {
        self.mill.loads.iter().filter_map(|l| if let What::Husk(d) = &l.what { Some((l, &**d, self.grip(l, 0.0)?)) } else { None })
    }
    /// The belts, in lengths of about three metres, set end to end: where the middle of each is, from its own space to the world, how much longer or shorter it is than it was
    /// built, and how many seconds that track has run (`world::rigs::belts` goes by those). Worked out once, when somebody comes near.
    pub fn belts(floor: &Floor) -> Vec<(usize, Affine3A, f32)> {
        const LONG: f32 = 3.0;
        let mut v = vec![];
        for (k, l) in floor.lines.iter().enumerate().filter(|l| l.1.t.how == How::Belt) {
            // (a corner is made of short ones)
            let t = &l.t;
            let mut s = 0.0;
            while s < t.long() - 0.05 {
                let (_, d) = t.at(s + 0.02);
                let mut e = s;
                while e < t.long() && e - s < LONG && t.at((e + 0.1).min(t.long() - 0.01)).1.dot(d) > 0.985 { e += 0.1 }
                let e = e.max(s + 0.35).min(t.long());
                let (a, b) = (t.at(s).0, t.at(e).0);
                let way = (b - a).normalize_or(d);
                let flat = Vec3::new(way.x, 0.0, way.z).normalize_or(Vec3::X);
                // (it runs to +x as it was built)
                let turn = Quat::from_rotation_y((-flat.z).atan2(flat.x)) * Quat::from_rotation_z(way.y.clamp(-1.0, 1.0).asin());
                let mid = (a + b) * 0.5 - turn * Vec3::Y * crate::civ::track::BELT;
                v.push((k, Affine3A::from_scale_rotation_translation(Vec3::new((b - a).length() / LONG, 1.0, 1.0), turn, mid), (b - a).length()));
                s = e;
            }
        }
        v
    }
    /// What of the belts is in one's way, one box after another: from their feet up to what runs on them. (Where one climbs it is a stair of them.)
    pub fn blocks(floor: &Floor) -> Vec<[f32; 6]> {
        const HALF: f32 = 20.0 / 32.0;
        let mut v = vec![];
        for (_, m, long) in Picture::belts(floor) {
            let way = Vec3::from(m.transform_vector3(Vec3::X)).normalize_or(Vec3::X);
            let n = if way.y.abs() > 0.05 { (long / 0.45).ceil() as i32 } else { 1 };
            let half = long * 0.5 / n as f32;
            for i in 0..n {
                let c = Vec3::from(m.translation) + way * ((i as f32 + 0.5) / n as f32 - 0.5) * long;
                // (across it is as wide as its frame, and along it as long as it is)
                let (w, d) = (way.x.abs() * half + way.z.abs() * HALF, way.z.abs() * half + way.x.abs() * HALF);
                v.push([c.x - w, c.y, c.z - d, c.x + w, c.y + crate::civ::track::BELT, c.z + d]);
            }
        }
        v
    }
    /// Whoever stands on one of them goes where that goes: how fast, and which way, metres a second.
    pub fn drift(&self, p: Vec3) -> Option<Vec3> {
        self.floor.lines.iter().enumerate().filter(|l| l.1.t.how == How::Belt).find_map(|(k, l)| {
            let (c, d) = l.t.at(l.t.near(p).0);
            ((c.x - p.x).hypot(c.z - p.z) < 0.52 && (-0.12..0.3).contains(&(p.y - c.y))).then(|| d * l.t.speed * self.ran(k, 0.0).1)
        })
    }
    /// Seconds by the clock of that track.
    pub fn ran(&self, line: usize, later: f32) -> (f32, f32) {
        let (q, t) = (self.mill.lines.get(line).copied().unwrap_or_default(), &self.floor.lines[line].t);
        let run = q.run * self.mill.pace.clamp(0.3, 2.0);
        // (it is only to go round, and a number that has grown for a year has no hundredths left)
        ((q.far.rem_euclid(9000.0) as f32) / t.speed.max(0.05) + later * run, run)
    }
    /// Is that machine at the end of anything that is on its way to it? (For whoever looks at the plan.)
    pub fn feeds(&self, k: usize) -> bool {
        self.floor.lines.iter().any(|l| l.end == To::Stand(k as u8) || l.stops.iter().any(|q| q.stand == k as u8))
    }
}
