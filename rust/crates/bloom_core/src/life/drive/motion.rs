//! How a vehicle moves over the ground.
//!
//! Seen from above it is a flat body on two or four wheels, each of which holds on as hard as what
//! lies under it allows and no harder. Seen from the side it sits on springs. The two meet in the
//! springs: whatever leans on a wheel is what that wheel can hold on with, so braking puts the nose
//! down and the grip to the front, as it should. Everything is per kilogram, in metres and seconds.

use super::makes::*;
use crate::life::live::{dir_of, wrap};
use crate::life::space::{Solid, Spans};
use crate::world::block::{self, Kind};
use crate::world::chunk::{Reader, Store};
use glam::{Vec2, Vec3};
use std::sync::Arc;

pub const G: f32 = 9.81;
/// Springs: how stiff, and how soon they stop bouncing.
const STIFF: f32 = 118.0;
const DAMP: f32 = 13.0;
/// How far a wheel moves up before it meets the bed, and how far it hangs down.
const UP: f32 = 0.13;
const DOWN: f32 = 0.15;
/// The highest step that is still a step and not a wall.
pub const CLIMB: f32 = 0.56;
/// A wheel feels a step coming, as if it were as big as this.
const BALL: f32 = 1.1;

/// What the driver does with hands and feet: -1 .. 1, left positive.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    pub go: f32,
    pub turn: f32,
    /// held where it is: a chock under the wheel, a foot on the ground
    pub hold: bool,
}

/// What changes from one moment to the next. None of it is saved: a vehicle is put away standing.
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pub vel: Vec3,
    /// turning, radians a second, left positive
    pub spin: f32,
    pub pitch: f32,
    pub roll: f32,
    vp: f32,
    vr: f32,
    pub steer: f32,
    /// metres rolled: front, rear
    pub rolled: [f32; 2],
    /// how far each wheel hangs below its place
    pub sag: [f32; 4],
    /// height of the ground under each wheel, taken gently
    pub feel: [f32; 4],
    felt: bool,
    /// how much of its share of the weight each wheel carries
    pub load: [f32; 4],
    /// what is under it: how well that holds
    pub hold: f32,
    pub skid: f32,
    /// seconds without a wheel on the ground
    pub air: f32,
    /// and how fast it is coming down
    fall: f32,
    /// how deep it stands in water
    pub wade: f32,
    pub afloat: bool,
    /// legs or arms: turns made
    pub turns: f32,
    pub oars: [f32; 2],
    /// seconds without moving
    pub rest: f32,
    pub asleep: bool,
}

/// Something it ran into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bang {
    /// a wall: where, which way it pushed back, how fast they met
    Wall { at: Vec3, n: Vec2, speed: f32 },
    /// the ground, from above
    Ground { speed: f32 },
    /// another one: which, where, the push it got, how fast they met
    Other { id: u32, at: Vec3, push: Vec2, speed: f32 },
}

/// Another vehicle, as this one meets it.
#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub id: u32,
    pub mid: Vec2,
    pub fwd: Vec2,
    /// half its width and half its length
    pub half: Vec2,
    pub lo: f32,
    pub hi: f32,
    pub mass: f32,
    pub vel: Vec2,
    pub spin: f32,
    pub pos: Vec2,
}

/// The state of the roads.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sky {
    /// 0 dry .. 1 pouring
    pub rain: f32,
    pub frost: bool,
}

/// What a wheel makes of a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    /// friction, dry
    pub hold: f32,
    /// what it costs to roll over it, metres a second a second, and how much of that is sinking in
    pub drag: f32,
    pub soft: f32,
    /// can get slippery with rain
    pub slick: f32,
}

/// Grip by block.
pub fn skin(s: block::State) -> Skin {
    use block::*;
    let k = |hold, drag, soft, slick| Skin { hold, drag, soft, slick };
    let i = id(s);
    let b = &fast()[i as usize];
    match i {
        ICE | PACKED_ICE => return k(0.09, 0.02, 0.0, 0.0),
        MUD | FARMLAND | CLAY => return k(0.36, 1.3, 1.0, 0.25),
        SNOW | SNOW_LAYER => return k(0.27, 0.9, 0.7, 0.0),
        GRAVEL => return k(0.62, 0.5, 0.25, 0.10),
        MOSS => return k(0.50, 0.5, 0.3, 0.35),
        ASPHALT | ASPHALT_LINE | CROSSWALK | CONCRETE | CONCRETE_DARK | CONCRETE_WHITE | CONCRETE_PANEL => return k(1.0, 0.12, 0.0, 0.26),
        COBBLE | MOSSY_COBBLE | DEEP_COBBLE | FIELD_STONE => return k(0.82, 0.3, 0.0, 0.34),
        PATH => return k(0.74, 0.25, 0.05, 0.22),
        _ => {}
    }
    let on = |q: u32| b.flags & q != 0;
    if on(f::SAND) {
        k(0.45, 1.7, 1.0, 0.0)
    } else if on(f::SOIL) {
        k(if on(f::GRASS) { 0.56 } else { 0.64 }, 0.55, 0.45, 0.30)
    } else if on(f::METAL) {
        k(0.62, 0.12, 0.0, 0.45)
    } else if on(f::WOOD) {
        k(0.76, 0.2, 0.0, 0.30)
    } else if on(f::BIO) {
        k(0.42, 0.5, 0.2, 0.10)
    } else if on(f::SOFT) {
        k(0.55, 0.9, 0.5, 0.1)
    } else {
        k(0.88, 0.16, 0.0, 0.28)
    }
}

/// What hangs over a road from a tree is brushed aside.
pub fn leafy(s: block::State) -> bool {
    block::fast()[block::id(s) as usize].kind == Kind::Leaves
}

/// The ground round one vehicle, sorted into what it can roll over and what it cannot.
#[derive(Default)]
pub struct Lie {
    sol: Solid,
    tops: Vec<[f32; 5]>,
    walls: Vec<[f32; 6]>,
    /// everything underfoot is at one height, and there is no hole in it
    flat: Option<f32>,
}

/// Loaded columns hand out their furniture here.
pub type Furniture<'a> = &'a mut dyn FnMut(i32, i32) -> Option<Arc<Spans>>;

impl Lie {
    /// Look round from `lo` to `hi`; `y` is the level it stands on. False where the world is not
    /// there yet.
    fn look(&mut self, r: &mut Reader, furn: Furniture, lo: Vec3, hi: Vec3, y: f32, own: Option<[f32; 6]>) -> bool {
        for (x, z) in [(lo.x, lo.z), (hi.x, lo.z), (lo.x, hi.z), (hi.x, hi.z)] {
            if r.known(x.floor() as i32, 1, z.floor() as i32).is_none() {
                return false;
            }
        }
        self.sol.gather(r, None, lo, hi);
        for cz in (lo.z.floor() as i32) >> 5..=(hi.z.floor() as i32) >> 5 {
            for cx in (lo.x.floor() as i32) >> 5..=(hi.x.floor() as i32) >> 5 {
                let Some(s) = furn(cx, cz) else { continue };
                // (it stands in the way of everybody but itself)
                self.sol.b.extend(s.furn.iter().map(|f| f.0).filter(|b| b[0] < hi.x && b[3] > lo.x && b[2] < hi.z && b[5] > lo.z && b[1] < hi.y && b[4] > lo.y - 1.0 && Some(*b) != own));
            }
        }
        self.tops.clear();
        self.walls.clear();
        let (mut least, mut most, mut area) = (f32::MAX, f32::MIN, 0.0);
        for b in &self.sol.b {
            if b[4] > y + CLIMB && b[1] < hi.y && !(b[1] > y + 1.2 && leafy(r.get(((b[0] + b[3]) * 0.5).floor() as i32, ((b[1] + b[4]) * 0.5).floor() as i32, ((b[2] + b[5]) * 0.5).floor() as i32))) {
                self.walls.push(*b);
            }
            // (what is a wall to one end of it may be floor to the other)
            if b[4] > y - 2.4 && b[4] < y + 2.0 {
                self.tops.push([b[0], b[2], b[3], b[5], b[4]]);
                if b[4] > y - 0.45 && b[4] <= y + CLIMB {
                    least = least.min(b[4]);
                    most = most.max(b[4]);
                    area += (b[3].min(hi.x.ceil()) - b[0].max(lo.x.floor())).max(0.0) * (b[5].min(hi.z.ceil()) - b[2].max(lo.z.floor())).max(0.0);
                }
            }
        }
        let whole = (hi.x.ceil() - lo.x.floor()) * (hi.z.ceil() - lo.z.floor());
        self.flat = (most - least < 0.004 && area > whole - 0.01).then_some(most);
        if self.flat.is_none() {
            // whatever is walled over holds nobody up
            let w = &self.walls;
            self.tops.retain(|t| !w.iter().any(|b| b[0] <= t[0] && b[2] <= t[1] && b[3] >= t[2] && b[5] >= t[3] && (b[1] - t[4]).abs() < 0.05));
        }
        true
    }

    /// How high a wheel rides here: a step is felt before it is reached.
    fn feel(&self, at: Vec2, fwd: Vec2, wide: f32, ball: f32, most: f32) -> Option<f32> {
        if let Some(h) = self.flat {
            return Some(h);
        }
        let side = Vec2::new(-fwd.y, fwd.x);
        let mut sum = 0.0;
        let mut n = 0.0;
        for l in [-wide, wide] {
            let o = at + side * l;
            let mut best = f32::MIN;
            for t in &self.tops {
                if t[4] > most || t[4] <= best {
                    continue;
                }
                // the stretch of the wheel's own line that lies over this top
                let (mut a, mut b) = (-ball, ball);
                for (o, d, lo, hi) in [(o.x, fwd.x, t[0], t[2]), (o.y, fwd.y, t[1], t[3])] {
                    if d.abs() < 1e-5 {
                        if o < lo || o > hi {
                            b = -9.0;
                        }
                    } else {
                        let (p, q) = ((lo - o) / d, (hi - o) / d);
                        a = a.max(p.min(q));
                        b = b.min(p.max(q));
                    }
                }
                if a > b {
                    continue;
                }
                let d = if a <= 0.0 && b >= 0.0 { 0.0 } else { a.abs().min(b.abs()) };
                best = best.max(t[4] + (ball * ball - d * d).max(0.0).sqrt() - ball);
            }
            if best > f32::MIN {
                sum += best;
                n += 1.0;
            }
        }
        (n > 0.0).then(|| sum / n)
    }
}

/// Two rectangles on the ground: how to get the first out of the second, and where they touch.
/// `shut` says which sides of the second face another like it and are no way out.
fn part(a: Vec2, af: Vec2, ah: Vec2, b: Vec2, bf: Vec2, bh: Vec2, shut: [bool; 4]) -> Option<(Vec2, f32, Vec2)> {
    let side = |f: Vec2| Vec2::new(-f.y, f.x);
    let (ar, br) = (side(af), side(bf));
    let d = a - b;
    let mut best: Option<(Vec2, f32)> = None;
    for (k, ax) in [br, bf, ar, af].into_iter().enumerate() {
        let reach = (ar.dot(ax).abs() * ah.x + af.dot(ax).abs() * ah.y) + (br.dot(ax).abs() * bh.x + bf.dot(ax).abs() * bh.y);
        let gap = d.dot(ax);
        let deep = reach - gap.abs();
        if deep <= 0.0 {
            return None;
        }
        let n = if gap < 0.0 { -ax } else { ax };
        if k < 2 && shut[k * 2 + (gap >= 0.0) as usize] {
            continue;
        }
        // (its own sides only when they are clearly the shorter way)
        let deep = if k >= 2 { deep + 0.004 } else { deep };
        if best.is_none_or(|b| deep < b.1) {
            best = Some((n, deep));
        }
    }
    let (n, deep) = best?;
    // where: the corners of each that lie inside the other
    let within = |p: Vec2, c: Vec2, f: Vec2, h: Vec2| { let q = p - c; q.dot(side(f)).abs() <= h.x + 0.01 && q.dot(f).abs() <= h.y + 0.01 };
    let (mut sum, mut k) = (Vec2::ZERO, 0.0);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = a + ar * x * ah.x + af * y * ah.y;
        if within(p, b, bf, bh) {
            sum += p;
            k += 1.0;
        }
        let p = b + br * x * bh.x + bf * y * bh.y;
        if within(p, a, af, ah) {
            sum += p;
            k += 1.0;
        }
    }
    let at = if k > 0.0 { sum / k } else { a - n * (ar.dot(n).abs() * ah.x + af.dot(n).abs() * ah.y - deep * 0.5) };
    Some((n, deep, at))
}

/// What a vehicle is like just now, apart from its motion.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub make: Make,
    /// what it and everything in it weigh, against its own weight
    pub laden: f32,
    /// how much of its strength there is: damage, how fresh the horse is
    pub power: f32,
    /// what the team, or whoever is between the shafts, can do flat out; nought for "as made"
    pub top: f32,
    /// how hard it pulls away, against what is said of its make
    pub pull: f32,
    /// somebody holds it up
    pub held: bool,
    /// it lies on its side
    pub down: bool,
}

/// Where it is.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub pos: Vec3,
    pub yaw: f32,
}

fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}
pub fn heading(yaw: f32) -> Vec2 {
    flat(dir_of(yaw))
}
/// A turn about the upright through a point, as a speed there.
fn swing(spin: f32, r: Vec2) -> Vec2 {
    Vec2::new(spin * r.y, -spin * r.x)
}
/// The same the other way: what a push there does to the turning.
fn lever(r: Vec2, push: Vec2) -> f32 {
    r.y * push.x - r.x * push.y
}

impl Motion {
    pub fn speed(&self) -> f32 {
        flat(self.vel).length()
    }

    /// Set it on its wheels without any fuss, wherever it is.
    pub fn settle(&mut self, b: &Body, p: &mut Place, lie: &mut Lie, r: &mut Reader, furn: Furniture, own: Option<[f32; 6]>) -> bool {
        let spec = b.make.spec();
        let half = spec.half();
        let reach = half.x.max(half.z) + BALL;
        if !lie.look(r, furn, p.pos - Vec3::new(reach, 1.6, reach), p.pos + Vec3::new(reach, half.y, reach), p.pos.y, own) {
            return false;
        }
        if spec.floats() {
            if let Some(w) = surface(r, p.pos) {
                p.pos.y = w - DRAFT;
                self.afloat = true;
            }
        }
        self.pose(b, p, lie);
        (self.vel, self.spin, self.vp, self.vr) = (Vec3::ZERO, 0.0, 0.0, 0.0);
        (self.load, self.rest, self.asleep) = ([1.0; 4], 9.0, !self.afloat);
        true
    }

    /// Height and slope from what is under the wheels.
    fn pose(&mut self, b: &Body, p: &mut Place, lie: &Lie) {
        let spec = b.make.spec();
        if self.afloat {
            return;
        }
        let f = heading(p.yaw);
        let r = Vec2::new(-f.y, f.x);
        let mut n = 0;
        let mut h = [0.0; 4];
        for (i, h) in h.iter_mut().enumerate() {
            let [x, z] = wheel(spec, i);
            let at = flat(p.pos) + r * x - f * z;
            if let Some(v) = lie.feel(at, f, width(spec), BALL, p.pos.y + CLIMB) {
                *h = v;
                n += 1;
            }
        }
        if n < 4 {
            return;
        }
        let base = spec.base().max(0.3);
        let (front, rear) = ((h[0] + h[1]) * 0.5, (h[2] + h[3]) * 0.5);
        self.pitch = ((front - rear) / base).atan();
        // halfway between the axles, carried to the middle
        let mid = (spec.axle[0] + spec.axle[1]) / 64.0;
        p.pos.y = (front + rear) * 0.5 + self.pitch.sin() * mid;
        self.roll = if spec.leans() { if b.down { 1.42 } else if b.held { 0.0 } else { 0.13 } } else { ((h[1] + h[3] - h[0] - h[2]) * 0.5 / (spec.axle[2] / 32.0).max(0.3)).atan() };
        (self.feel, self.felt, self.sag) = (h, true, [0.0; 4]);
    }

    /// One step of the clock.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, b: &Body, p: &mut Place, want: Want, sky: Sky, lie: &mut Lie, r: &mut Reader, furn: Furniture, others: &[Other], own: Option<[f32; 6]>, dt: f32) -> Vec<Bang> {
        let spec = b.make.spec();
        let mut out = vec![];
        let half = spec.half();
        let ahead = self.vel * dt;
        let team = spec.beasts().filter(|_| b.power > 0.0 || b.held);
        let reach = half.x.hypot(half.z).max(team.map_or(0.0, |q| 0.4 - q[2] / 32.0)) + 0.3;
        let (a, c) = (p.pos.min(p.pos + ahead), p.pos.max(p.pos + ahead));
        let e = if spec.floats() { 0.2 } else { BALL - 0.5 };
        if !lie.look(r, furn, a - Vec3::new(reach + e, 1.6, reach + e), c + Vec3::new(reach + e, half.y + 0.2, reach + e), p.pos.y, own) {
            // the world stops here for now, and so does this
            self.vel = Vec3::ZERO;
            self.spin = 0.0;
            return out;
        }
        self.wade = surface(r, p.pos).map_or(0.0, |w| w - p.pos.y).max(0.0);
        self.afloat = spec.floats() && self.wade > 0.05;
        if self.afloat {
            self.row(spec, b, p, want, dt);
            let n = 1 + (self.speed() * dt / 0.2) as usize;
            for _ in 0..n {
                p.pos += Vec3::new(self.vel.x, 0.0, self.vel.z) * (dt / n as f32);
                p.yaw = wrap(p.yaw + self.spin * dt / n as f32);
                self.shove(spec, b, p, lie, others, &mut out);
            }
            return out;
        }
        // ---- what the wheels stand on
        let mut under = [Skin { hold: 0.9, drag: 0.2, soft: 0.0, slick: 0.3 }; 2];
        let f0 = heading(p.yaw);
        for (i, u) in under.iter_mut().enumerate() {
            let at = flat(p.pos) - f0 * (spec.axle[i] / 32.0);
            let y = (self.feel[i * 2] - 0.06).max(1.0);
            let s = r.get(at.x.floor() as i32, y.floor() as i32, at.y.floor() as i32);
            let mut k = skin(s);
            if s == block::AIR || matches!(block::fast()[block::id(s) as usize].kind, Kind::Plant | Kind::Flat | Kind::Liquid) {
                k = skin(r.get(at.x.floor() as i32, y.floor() as i32 - 1, at.y.floor() as i32));
            }
            if sky.frost && sky.rain > 0.05 {
                k.hold *= 0.42;
            } else {
                k.hold *= 1.0 - k.slick * sky.rain.min(1.0);
                k.soft *= 1.0 + 0.6 * sky.rain;
            }
            *u = k;
        }
        self.hold = (under[0].hold + under[1].hold) * 0.5;
        let hold_all = self.speed();
        let n = (2 + (hold_all * dt / 0.22) as usize).min(9);
        let h = dt / n as f32;
        self.wheel(spec, want, h * n as f32);
        for _ in 0..n {
            self.springs(spec, b, p, lie, h, &mut out);
            self.grip(spec, b, p, want, &under, h);
            p.pos += self.vel * h;
            p.yaw = wrap(p.yaw + self.spin * h);
            self.shove(spec, b, p, lie, others, &mut out);
        }
        if spec.power == Power::Legs && want.go > 0.05 {
            // round go the pedals, and nobody pedals downhill
            self.turns += self.speed() * 0.19 * dt;
        }
        // ---- and whether there is anything left to do
        let quiet = self.speed() < 0.06 && self.vel.y.abs() < 0.05 && self.spin.abs() < 0.03 && self.vp.abs() + self.vr.abs() < 0.03 && self.air == 0.0;
        self.rest = if quiet && want.go.abs() < 0.02 { self.rest + dt } else { 0.0 };
        if self.rest > 0.4 {
            self.vel = Vec3::ZERO;
            self.spin = 0.0;
        }
        out
    }

    /// How far the front wheels can sensibly be turned at this speed, radians.
    pub fn reach(&self, spec: &Spec) -> f32 {
        let v = self.speed();
        let lock = spec.lock.to_radians().max(0.05);
        // (the axle under the box of a cart swivels: at a walk the horse is led round nearly on the spot)
        let lock = if spec.team > 0 { lock + (1.17 - lock).max(0.0) * ((2.1 - v) / 0.9).clamp(0.0, 1.0) } else { lock };
        let grip = if spec.leans() { 5.5 } else { 9.0 } * self.hold.max(0.25);
        if v > 2.0 { lock.min((spec.base() * grip / (v * v)).atan() * 1.25 + 0.015) } else { lock }
    }

    /// Hands on the reins or the bars: quick when slow, slow when quick.
    fn wheel(&mut self, spec: &Spec, want: Want, dt: f32) {
        let v = self.speed();
        let most = self.reach(spec);
        let goal = want.turn.clamp(-1.0, 1.0) * most;
        let rate = (3.4 / (1.0 + v * 0.10)) * if goal.abs() < self.steer.abs() { 1.5 } else { 1.0 };
        self.steer += (goal - self.steer).clamp(-rate * dt, rate * dt);
    }

    fn springs(&mut self, spec: &Spec, b: &Body, p: &mut Place, lie: &Lie, dt: f32, out: &mut Vec<Bang>) {
        let f = heading(p.yaw);
        let r = Vec2::new(-f.y, f.x);
        let v = self.speed();
        let half = spec.half();
        // (how unwilling it is to nod and to lean)
        let (gz, gx) = ((half.z * half.z * 0.42).max(0.25), (half.x * half.x * 0.7).max(0.12));
        let lean = spec.leans();
        // it nods about the middle of its axles, wherever the middle of the rest is
        let mid = (spec.axle[0] + spec.axle[1]) / 64.0;
        let mut high = p.pos.y - mid * self.pitch.sin();
        let (mut lift, mut nod, mut tip) = (0.0, 0.0, 0.0);
        let mut down = 0;
        let mut hit = 0.0f32;
        for i in 0..4 {
            let [x, z] = wheel(spec, i);
            let at = flat(p.pos) + r * x - f * z;
            let top = if self.felt { self.feel[i] } else { p.pos.y };
            let g = lie.feel(at, f, width(spec), if lean { 0.95 } else { BALL }, top.max(p.pos.y - 0.2) + CLIMB);
            let z = z - mid;
            let y = high - z * self.pitch.sin() + if lean { 0.0 } else { x * self.roll.sin() };
            // nothing there at all: it falls until there is
            let g = g.unwrap_or(y - 1.6);
            let step = (3.0 + v * 1.1) * dt;
            let was = self.feel[i];
            self.feel[i] = if self.felt { was + (g - was).clamp(-step.max(0.12), step) } else { g };
            let rise = if self.felt { ((self.feel[i] - was) / dt).clamp(-6.0, 6.0) } else { 0.0 };
            let vy = self.vel.y - z * self.vp + if lean { 0.0 } else { x * self.vr };
            let c = self.feel[i] - y;
            let mut a = 0.0;
            if c > -G / STIFF - 0.02 {
                a = (STIFF * c + G + DAMP * (rise - vy)).clamp(0.0, 6.0 * G);
                down += 1;
            }
            self.load[i] = a / G;
            lift += a * 0.25;
            nod += -z * a * 0.25 / gz;
            tip += x * a * 0.25 / gx;
            self.sag[i] = (-c).clamp(-UP, DOWN);
            if c > UP {
                // against the stops: from here it is iron on iron
                let e = c - UP;
                let w = 1.0 + z * z / gz + if lean { 0.0 } else { x * x / gx };
                high += e / w;
                self.pitch += -z * e / w / gz;
                let j = (rise.min(2.0) - vy).max(0.0) / w * 1.05;
                self.vel.y += j;
                self.vp += -z * j / gz;
                if !lean {
                    self.roll += x * e / w / gx;
                    self.vr += x * j / gx;
                }
                hit = hit.max(-vy);
            }
        }
        self.felt = true;
        if down == 0 {
            self.air += dt;
            self.fall = self.fall.max(-self.vel.y);
        } else {
            hit = hit.max(if self.air > 0.1 { self.fall } else { 0.0 });
            (self.air, self.fall) = (0.0, 0.0);
        }
        if hit > 3.8 {
            out.push(Bang::Ground { speed: hit });
        }
        // in deep water it is lighter, and slower about everything
        let sink = (self.wade / half.y.max(0.6)).min(1.0);
        self.vel.y += (lift - G * (1.0 - 0.72 * sink)) * dt;
        self.vel.y *= 1.0 - (1.8 * sink * dt).min(0.9);
        self.vp += nod * dt;
        self.vp *= 1.0 - (1.6 * dt).min(0.5);
        self.pitch = (self.pitch + self.vp * dt).clamp(-0.75, 0.75);
        if lean {
            // whoever rides it leans it into the bend
            let goal = if b.down { 1.42 } else if b.held { ((v * self.spin / G).atan()).clamp(-0.85, 0.85) } else { 0.13 };
            self.roll += (goal - self.roll) * (1.0 - (-dt * if b.held { 7.0 } else { 4.0 }).exp());
            self.vr = 0.0;
        } else {
            self.vr += tip * dt;
            self.vr *= 1.0 - (1.6 * dt).min(0.5);
            self.roll = (self.roll + self.vr * dt).clamp(-0.6, 0.6);
        }
        p.pos.y = high + mid * self.pitch.sin();
    }

    fn grip(&mut self, spec: &Spec, b: &Body, p: &Place, want: Want, under: &[Skin; 2], dt: f32) {
        let f = heading(p.yaw);
        let r = Vec2::new(-f.y, f.x);
        let half = spec.half();
        let turn = ((half.x * half.x + half.z * half.z) * 0.36).max(0.12);
        let mut v = flat(self.vel);
        let on = self.load.iter().sum::<f32>() * 0.25;
        let along = v.dot(f);
        let drag = (under[0].drag + under[1].drag) * 0.5;
        let soft = (under[0].soft + under[1].soft) * 0.5 * spec.bogs;
        // ---- pulling, and holding back
        let top = if b.top > 0.0 { b.top } else { spec.top[0] };
        let (mut push, mut stop) = (0.0f32, 0.0f32);
        let go = want.go.clamp(-1.0, 1.0);
        let pull = spec.pull * b.pull / b.laden;
        if go > 0.02 {
            if along < -0.4 { stop = go } else { push = pull * go * b.power * (1.0 - (along / top).powi(2)).max(0.0) }
        } else if go < -0.02 {
            if along > 0.4 { stop = -go } else { push = pull * 0.75 * go * b.power * (1.0 - (along / spec.top[1]).powi(2)).max(0.0) }
        }
        // rolling, whatever pulls it holding back, the air
        let coast = if push == 0.0 { if matches!(spec.power, Power::Hands | Power::Beast) { 2.0 } else { 0.35 } } else { 0.0 };
        let slow = (drag + coast + 5.0 * soft * (along.abs() / 6.0).min(1.0) + 6.0 * self.wade.min(1.0)) * on.min(1.0);
        let air = 0.0009 * along * along.abs();
        // downhill it goes by itself
        let hill = G * self.pitch.sin() * 0.30 * on.min(1.0);
        v -= f * (hill + air) * dt;
        let held = want.hold && along.abs() < 0.8 || go.abs() < 0.02 && !want.hold && along.abs() < 0.25;
        if !held {
            v -= f * along.signum() * (slow * dt).min(along.abs());
        }
        // ---- each wheel by itself, all of them at once, three times over: what one takes off the
        // others need not
        let lean = spec.leans();
        let mut skid = 0.0f32;
        let mut spent = [Vec2::ZERO; 4];
        let mut braked = [0.0f32; 4];
        let (n, ease) = if lean { (0.5, 0.62) } else { (0.25, 0.36) };
        for round in 0..3 {
            let (mut dv, mut ds) = (Vec2::ZERO, 0.0);
            for i in 0..4 {
                if lean && i % 2 == 1 {
                    continue;
                }
                let k = i / 2;
                let [x, z] = wheel(spec, i);
                let most = under[k].hold * self.load[i].min(2.4) * n * G * dt;
                if most <= 0.0 {
                    continue;
                }
                let at = r * x - f * z;
                let d = if k == 0 { heading(p.yaw + self.steer) } else { f };
                let s = Vec2::new(-d.y, d.x);
                let u = v + swing(self.spin, at);
                let give = |n: Vec2| ease / (1.0 + lever(at, n).powi(2) / turn);
                let fore = if held || want.hold && k == 1 {
                    -u.dot(d) * give(d)
                } else if stop > 0.0 {
                    let left = (spec.stop * stop * dt * n - braked[i]).max(0.0);
                    let j = (-u.dot(d) * give(d)).clamp(-left, left);
                    braked[i] += j.abs();
                    j
                } else if round == 0 {
                    push * dt * n
                } else {
                    0.0
                };
                let mut j = d * fore - s * u.dot(s) * give(s);
                let all = spent[i] + j;
                let len = all.length();
                if len > most {
                    j = all * (most / len) - spent[i];
                    skid = skid.max(((len - most) / most).min(1.0) * (u.length() / 3.0).min(1.0));
                }
                spent[i] += j;
                dv += j;
                ds += lever(at, j) / turn;
            }
            v += dv;
            self.spin += ds;
        }
        self.skid += (skid - self.skid) * (1.0 - (-dt * 9.0).exp());
        self.spin *= 1.0 - (0.4 * dt).min(0.5);
        // weight goes where it is thrown
        let acc = (v - flat(self.vel)) / dt;
        let tall = half.y * 0.30;
        let (gz, gx) = ((half.z * half.z * 0.42).max(0.25), (half.x * half.x * 0.7).max(0.12));
        self.vp += (acc.dot(f)).clamp(-9.0, 9.0) * tall / gz * dt * 0.75;
        if !lean {
            self.vr += acc.dot(r).clamp(-9.0, 9.0) * tall / gx * dt * 0.5;
        }
        self.vel = Vec3::new(v.x, self.vel.y, v.y);
        let along = v.dot(f);
        self.rolled[0] += along * dt;
        if !(want.hold && self.speed() > 0.3) {
            self.rolled[1] += along * dt;
        }
    }

    /// Out of whatever it has got into, and the speed that was going into it taken off.
    #[allow(clippy::too_many_arguments)]
    fn shove(&mut self, spec: &Spec, b: &Body, p: &mut Place, lie: &Lie, others: &[Other], out: &mut Vec<Bang>) {
        let half = spec.half();
        let turn = ((half.x * half.x + half.z * half.z) * 0.36).max(0.12);
        let climb = if spec.floats() { 0.12 } else { CLIMB };
        // the slope it is about to be on counts as well as the one it is on
        let z1 = spec.axle[1] / 32.0;
        let (front, rear) = ((self.feel[0] + self.feel[1]) * 0.5 - p.pos.y, (self.feel[2] + self.feel[3]) * 0.5 - p.pos.y);
        let slope = if spec.floats() || self.air > 0.0 { 0.0 } else { (front - rear) / spec.base().max(0.3) };
        let level = move |along: f32| if spec.floats() { 0.0 } else { (rear + (along + z1) * slope).min(1.2) };
        for (i, part_of) in spec.hull.iter().copied().chain(spec.beasts().filter(|_| b.power > 0.0 || b.held)).enumerate() {
            // a pair goes where the pole points, and that turns about the front axle
            let (ahead, pair) = (heading(p.yaw), i == spec.hull.len() && spec.team > 1);
            let (f, pin) = if pair { (heading(p.yaw + self.steer), -spec.axle[0] / 32.0) } else { (ahead, 0.0) };
            let r = Vec2::new(-f.y, f.x);
            // horses step up by themselves, as far ahead as they go
            let team = (i == spec.hull.len()).then(|| {
                let (mut up, mut z) = (front, -spec.axle[0] / 32.0);
                while z < -part_of[2] / 32.0 {
                    z += 0.4;
                    if let Some(h) = lie.feel(flat(p.pos) + ahead * pin + f * (z - pin), f, 0.2, 0.1, p.pos.y + up + CLIMB) {
                        up = h - p.pos.y;
                    }
                }
                up
            });
            let q = part_of.map(|v| v / 32.0);
            let ah = Vec2::new((q[3] - q[0]) * 0.5, (q[5] - q[2]) * 0.5);
            let off = Vec2::new((q[3] + q[0]) * 0.5, (q[5] + q[2]) * 0.5);
            let (lo, hi) = (p.pos.y + q[1], p.pos.y + q[4]);
            let far = ah.length();
            for w in &lie.walls {
                let mid = flat(p.pos) + ahead * pin + r * off.x - f * (off.y + pin);
                if w[0] > mid.x + far || w[3] < mid.x - far || w[2] > mid.y + far || w[5] < mid.y - far {
                    continue;
                }
                let bm = Vec2::new(w[0] + w[3], w[2] + w[5]) * 0.5;
                let bh = Vec2::new(w[3] - w[0], w[5] - w[2]) * 0.5;
                // how high the vehicle itself is on that side, on a slope
                let d = bm - flat(p.pos);
                let lean = if spec.leans() { 0.0 } else { d.dot(r).clamp(-half.x, half.x) * self.roll.sin() };
                let along = d.dot(f).clamp(-half.z, half.z);
                let here = team.unwrap_or_else(|| (along * self.pitch.sin()).max(level(along)) + lean);
                if w[4] < p.pos.y + here + climb || w[1] > hi + here - 0.05 || w[4] < lo + here {
                    continue;
                }
                // a side with another wall against it is not a side
                let shut = {
                    let near = |x: f32, z: f32| lie.walls.iter().any(|o| x > o[0] && x < o[3] && z > o[2] && z < o[5] && o[4] > p.pos.y + here + climb && o[1] < hi + here);
                    [near(w[3] + 0.03, bm.y), near(w[0] - 0.03, bm.y), near(bm.x, w[2] - 0.03), near(bm.x, w[5] + 0.03)]
                };
                // (its axes here: across is x, along is north)
                let north = Vec2::new(0.0, -1.0);
                let shut = [shut[1], shut[0], shut[3], shut[2]];
                let Some((n, deep, at)) = part(mid, f, ah, bm, north, bh, shut) else { continue };
                // out of it, and round a little if it is a corner that is in
                let k = at - flat(p.pos);
                let by = deep.min(0.4) / (1.0 + lever(k, n).powi(2) / turn);
                p.pos.x += n.x * by;
                p.pos.z += n.y * by;
                p.yaw = wrap(p.yaw + lever(k, n) * by / turn);
                let k = at - flat(p.pos);
                let mut v = flat(self.vel);
                let u = v + swing(self.spin, k);
                let into = -u.dot(n);
                if into <= 0.0 {
                    continue;
                }
                let j = into * 1.12 / (1.0 + lever(k, n).powi(2) / turn);
                v += n * j;
                self.spin += lever(k, n) * j / turn;
                // scraping along it
                let t = Vec2::new(-n.y, n.x);
                let u = v + swing(self.spin, k);
                let s = (-u.dot(t) / (1.0 + lever(k, t).powi(2) / turn)).clamp(-0.3 * j, 0.3 * j);
                v += t * s;
                self.spin += lever(k, t) * s / turn;
                self.vel = Vec3::new(v.x, self.vel.y, v.y);
                if into > 1.2 {
                    out.push(Bang::Wall { at: Vec3::new(at.x, p.pos.y + 0.6, at.y), n, speed: into });
                }
            }
            for o in others {
                let mid = flat(p.pos) + ahead * pin + r * off.x - f * (off.y + pin);
                if hi < o.lo || lo > o.hi || (o.mid - mid).length_squared() > (far + o.half.length()).powi(2) {
                    continue;
                }
                let Some((n, deep, at)) = part(mid, f, ah, o.mid, o.fwd, o.half, [false; 4]) else { continue };
                let mass = spec.mass * b.laden;
                let mine = o.mass / (o.mass + mass);
                p.pos.x += n.x * deep.min(0.4) * mine.max(0.3);
                p.pos.z += n.y * deep.min(0.4) * mine.max(0.3);
                let k = at - flat(p.pos);
                let ko = at - o.pos;
                let to = (o.half.length_squared() * 0.36).max(0.12);
                let mut v = flat(self.vel);
                let u = v + swing(self.spin, k) - o.vel - swing(o.spin, ko);
                let into = -u.dot(n);
                if into <= 0.0 {
                    continue;
                }
                let w = 1.0 + lever(k, n).powi(2) / turn + mass / o.mass * (1.0 + lever(ko, n).powi(2) / to);
                let j = into * 1.15 / w;
                v += n * j;
                self.spin += lever(k, n) * j / turn;
                self.vel = Vec3::new(v.x, self.vel.y, v.y);
                out.push(Bang::Other { id: o.id, at: Vec3::new(at.x, p.pos.y + 0.6, at.y), push: -n * j * mass, speed: into });
            }
        }
        self.spin = self.spin.clamp(-7.0, 7.0);
    }

    /// Pushed by something that weighed on it at a point.
    pub fn pushed(&mut self, spec: &Spec, laden: f32, pos: Vec3, push: Vec2, at: Vec3) {
        let half = spec.half();
        let turn = ((half.x * half.x + half.z * half.z) * 0.36).max(0.12);
        let j = push / (spec.mass * laden);
        self.vel += Vec3::new(j.x, 0.0, j.y);
        self.spin = (self.spin + lever(flat(at - pos), j) / turn).clamp(-7.0, 7.0);
        self.asleep = false;
        self.rest = 0.0;
    }

    /// Oars and water. A stroke is a pull and a rest; one oar alone turns the boat.
    fn row(&mut self, spec: &Spec, b: &Body, p: &mut Place, want: Want, dt: f32) {
        let f = heading(p.yaw);
        let r = Vec2::new(-f.y, f.x);
        let go = want.go.clamp(-1.0, 1.0) * b.power;
        let turn = want.turn.clamp(-1.0, 1.0) * b.power;
        let busy = go.abs().max(turn.abs());
        for (i, o) in self.oars.iter_mut().enumerate() {
            // turning left the right oar pulls, and the left one backs water
            let q = if i == 0 { -1.0 } else { 1.0 };
            let goal = (go + turn * q * if go.abs() < 0.1 { 0.9 } else { 0.55 }).clamp(-1.0, 1.0);
            *o += (goal - *o) * (1.0 - (-dt * 4.0).exp());
        }
        if busy > 0.05 {
            self.turns += dt * 0.56;
        }
        // the blade is in the water for half of the round
        let drive = (self.turns.fract() * std::f32::consts::TAU).sin().max(0.0) * std::f32::consts::PI * 0.5 * 2.0;
        let mut v = flat(self.vel);
        let (along, across) = (v.dot(f), v.dot(r));
        let pull = spec.pull / b.laden;
        v += f * (self.oars[0] + self.oars[1]) * 0.5 * pull * drive * dt;
        self.spin += (self.oars[1] - self.oars[0]) * 0.5 * 1.25 * drive * dt;
        // it slides ahead and does not slide sideways
        v -= f * along * (pull / spec.top[0]).min(1.0) * (0.5 + 0.5 * along.abs() / spec.top[0]) * dt;
        v -= r * across * (2.6 * dt).min(1.0);
        self.spin *= 1.0 - (1.3 * dt).min(0.9);
        // and rides the water
        let goal = p.pos.y + self.wade - DRAFT * (0.8 + 0.2 * b.laden);
        self.vel.y += ((goal - p.pos.y) * 30.0 - self.vel.y * 6.0) * dt;
        p.pos.y += self.vel.y * dt;
        self.vel = Vec3::new(v.x, self.vel.y, v.y);
        let t = self.rolled[1] + dt;
        self.rolled[1] = t;
        self.roll = (t * 1.3 + p.pos.x).sin() * 0.020 + self.spin * -0.05;
        self.pitch = (t * 0.9 + p.pos.z).sin() * 0.012 + (self.oars[0] + self.oars[1]) * drive * 0.004;
        self.skid = 0.0;
        self.rest = if busy < 0.02 && self.speed() < 0.08 { self.rest + dt } else { 0.0 };
    }
}

/// How deep a boat lies in the water.
pub const DRAFT: f32 = 0.14;

/// The top of the water here, if there is any within reach of `at`.
pub fn surface(r: &mut Reader, at: Vec3) -> Option<f32> {
    let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
    let y = (at.y + 0.3).floor() as i32;
    let wet = |s: block::State| block::fast()[block::id(s) as usize].kind == Kind::Liquid;
    let mut top = (y - 1..=y + 2).rev().find(|y| wet(r.get(x, *y, z)))?;
    while wet(r.get(x, top + 1, z)) {
        top += 1;
    }
    Some(top as f32 + 0.875)
}

/// Where a wheel touches, metres. The team stands where a cart has no wheels.
fn wheel(spec: &Spec, i: usize) -> [f32; 2] {
    let [x, z] = spec.wheel(i);
    [x / 32.0, z / 32.0]
}
fn width(spec: &Spec) -> f32 {
    (spec.axle[5] / 64.0).clamp(0.03, 0.13)
}

/// Boxes of a vehicle standing at a place, upright and square to the world, for whoever has to
/// walk round it.
pub fn bounds(make: Make, p: &Place) -> [f32; 6] {
    let half = make.spec().half();
    let (s, c) = p.yaw.sin_cos();
    // a little less than it needs, or people could not pass between two at a slant
    let (w, l) = (half.x * c.abs() + half.z * s.abs(), half.x * s.abs() + half.z * c.abs());
    [p.pos.x - w, p.pos.y, p.pos.z - l, p.pos.x + w, p.pos.y + half.y, p.pos.z + l]
}

/// The height it would stand at here now, itself not counted among what is there.
pub fn under(store: &Store, furn: Furniture, make: Make, p: &Place, lie: &mut Lie, own: &[[f32; 6]]) -> Option<f32> {
    let half = make.spec().half();
    let mut r = Reader::new(store);
    let reach = half.x.max(half.z) + BALL;
    if !lie.look(&mut r, furn, p.pos - Vec3::new(reach, 1.6, reach), p.pos + Vec3::new(reach, half.y, reach), p.pos.y, None) {
        return Some(p.pos.y);
    }
    let mine = |b: [f32; 5]| own.iter().any(|o| o[0] == b[0] && o[2] == b[1] && o[3] == b[2] && o[5] == b[3]);
    lie.tops.retain(|t| !mine(*t));
    lie.flat = None;
    let mut at = *p;
    let mut m = Motion::default();
    m.pose(&Body { make, laden: 1.0, power: 0.0, top: 0.0, pull: 1.0, held: false, down: false }, &mut at, lie);
    m.felt.then_some(at.pos.y)
}

/// Room to stand it here: nothing in the way of it or its team, and floor under every wheel.
pub fn fits(store: &Store, furn: Furniture, make: Make, p: &Place, lie: &mut Lie) -> Option<f32> {
    let spec = make.spec();
    let half = spec.half();
    let mut r = Reader::new(store);
    let reach = half.x.hypot(spec.fore()) + BALL;
    if !lie.look(&mut r, furn, p.pos - Vec3::new(reach, 1.6, reach), p.pos + Vec3::new(reach, half.y, reach), p.pos.y, None) {
        return None;
    }
    let f = heading(p.yaw);
    let mut at = *p;
    let mut m = Motion::default();
    let b = Body { make, laden: 1.0, power: 0.0, top: 0.0, pull: 1.0, held: false, down: false };
    m.pose(&b, &mut at, lie);
    if !m.felt || m.pitch.abs() > 0.3 || m.roll.abs() > 0.25 + 0.2 * spec.leans() as u8 as f32 {
        return None;
    }
    let clear = |mid: Vec2, h: Vec2, climb: f32| {
        lie.walls.iter().all(|w| {
            w[4] < at.pos.y + climb || w[1] > at.pos.y + half.y || part(mid, f, h, Vec2::new(w[0] + w[3], w[2] + w[5]) * 0.5, Vec2::new(0.0, -1.0), Vec2::new(w[3] - w[0], w[5] - w[2]) * 0.5, [false; 4]).is_none()
        })
    };
    // (whatever pulls it wants somewhere to stand as well, and steps up by itself)
    let team = spec.beasts().is_none_or(|q| clear(flat(at.pos) - f * (q[2] + q[5]) / 64.0, Vec2::new(q[3] - q[0], q[5] - q[2]) / 64.0, CLIMB + 0.5));
    (team && clear(flat(at.pos), Vec2::new(half.x + 0.05, half.z + 0.05), CLIMB)).then_some(at.pos.y)
}
