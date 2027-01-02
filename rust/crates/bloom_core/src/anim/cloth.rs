//! What hangs from the hips: one net of knots, closed all the way round (`body::drape`).
//!
//! Every knot falls, is held by its neighbours, keeps a little of the way it was cut, and rests
//! on whatever is under it. Three things make a skirt of it and not a flag:
//!
//! * **The legs are one thing.** Cut across, a skirt is a ring with both legs in it. Every piece
//!   of the ring, from one knot to the next, is kept outside both of them (`hold_out`), and what
//!   hangs in front of the legs hangs in front of the gap as well (`bridge`). Cloth lies across
//!   them; it does not fall in between, and the corner of a thigh does not come through.
//! * **It moves with whoever wears it.** Most of what the hips do, the bob of a run and a turn
//!   on the heel, the cloth does with them, and only the rest of it throws it about (`WITH`).
//!   Air takes the speed out of a knot measured against the body and not against the ground,
//!   so that walking does not blow it out behind.
//! * **It follows a leg that is lifted.** Over a lap, or in bed, the cut is laid from the seam
//!   along thigh and shin, as far as its length goes, instead of straight down (`guide`); the
//!   lap, the seat and the ground do the rest. What somebody sits or lies on is held flat under
//!   them (`Laid::press`).
//!
//! The net is worked out in model texels. Only where the knots are is kept in the world.

use crate::body::drape::{row, Drape, COLS, ROWS};
use crate::body::shape::Shape;
use crate::body::skeleton::{Frames, Rest, B};
use glam::{Affine3A, Mat3, Quat, Vec3};

const N: usize = COLS * ROWS;
/// How cloth falls, texels a second every second: a little faster than a stone looks right.
const FALL: f32 = 9.8 * 32.0 * 1.15;
/// Steps a second it is worked out in.
const RATE: f32 = 90.0;
/// Places down a leg at which its thickness is known.
const GIRTH: usize = 9;
/// How much of a shove cloth forgets at once: thrown by a knee, it falls back and does not fly.
const DEAD: f32 = 0.7;
/// How much of what the hips do cloth does along with them.
const WITH: f32 = 0.65;

/// What is under somebody, in model texels: the floor, and the seat if they are on one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Under {
    pub floor: f32,
    /// how high it is, how far forward it comes, and half its width
    pub seat: Option<(f32, f32, f32)>,
    /// 1 when they have their weight on what hangs behind them
    pub laid: f32,
    /// something has hold of them, that drops, throws and pulls them about as nobody goes who goes by themselves: whatever they wear goes along with them all the
    /// way, and nothing of it stays behind and is over their head
    pub held: bool,
    /// one sees that it hangs, and not how: it goes where it is laid, and is only kept off their legs
    pub far: bool,
}

/// Both legs at once, as cloth sees them.
struct Legs<'a> {
    /// hip, knee and ankle, of the left and the right
    j: [[Vec3; 3]; 2],
    /// one over how long a thigh is, and a shin, of the left and the right
    per: [[f32; 2]; 2],
    /// the middle between the knees, the way the two legs go above it and below, and which side
    /// of it is below
    knee: Vec3,
    way: [Vec3; 2],
    fold: Vec3,
    side: Vec3,
    /// with the knees up, this far down the thighs their fronts lie against the belly
    crease: f32,
    girth: &'a [[f32; 3]; GIRTH],
}

/// The two of them cut across: where the middle of each is, and half as wide, as deep in front
/// and as deep behind.
struct Cut {
    side: Vec3,
    front: Vec3,
    c: [Vec3; 2],
    r: [[f32; 3]; 2],
    /// how far down the legs that is: 0 at the hips, 12.5 at the knees, 25 at the ankles
    row: f32,
}

/// How far a box with its corners cut off reaches in some direction, and the point of it that
/// does (the middle of a face, when it is the face that does).
#[inline]
fn reach(wide: f32, deep: f32, corner: f32, nx: f32, nf: f32) -> (f32, f32, f32) {
    let (x, f) = if nx.abs() > nf.abs() {
        (wide.copysign(nx), (deep - corner) * (nf * 4.0).clamp(-1.0, 1.0))
    } else {
        ((wide - corner) * (nx * 4.0).clamp(-1.0, 1.0), deep.copysign(nf))
    };
    (x * nx + f * nf, x, f)
}
fn thick(g: &[[f32; 3]; GIRTH], row: f32) -> [f32; 3] {
    let t = (row / 25.0 * (GIRTH - 1) as f32).clamp(0.0, (GIRTH - 1) as f32 - 1e-3);
    let i = t as usize;
    std::array::from_fn(|k| g[i][k] + (g[i + 1][k] - g[i][k]) * (t - i as f32))
}

impl<'a> Legs<'a> {
    /// `odd`: the two of them are not a pair (`Shape::odd`).
    fn new(fr: &Frames, girth: &'a [[f32; 3]; GIRTH], odd: bool) -> Legs<'a> {
        let j = [-1.0f32, 1.0].map(|side| {
            let [t, s, f, _] = B::leg(side);
            [fr.pos(t), fr.pos(s), fr.pos(f)]
        });
        let to = |l: usize, i: usize| (j[l][i + 1] - j[l][i]).normalize_or(Vec3::NEG_Y);
        let way = [0, 1].map(|i| (to(0, i) + to(1, i)).normalize_or(Vec3::NEG_Y));
        let side = fr.rot(B::Pelvis) * Vec3::X;
        let ahead = side.cross(way[0]).normalize_or(Vec3::NEG_Z).dot(fr.rot(B::Pelvis) * Vec3::NEG_Z);
        Legs {
            per: [0, odd as usize].map(|l| [0, 1].map(|i| 1.0 / (j[l][i + 1] - j[l][i]).length().max(0.5))),
            knee: (j[0][1] + j[1][1]) * 0.5,
            fold: (way[0] + way[1]).normalize_or(way[0]),
            side,
            crease: 0.6 * soft(0.1, -0.5, ahead),
            j,
            way,
            girth,
        }
    }

    /// Cut across at the height of a point, square to the way they go there.
    #[inline]
    fn cut(&self, m: Vec3) -> Option<Cut> {
        let t = soft(-2.5, 2.5, (m - self.knee).dot(self.fold));
        let down = self.way[0].lerp(self.way[1], t).normalize_or(self.fold);
        let side = (self.side - down * self.side.dot(down)).normalize_or(Vec3::X);
        let front = side.cross(down);
        let (mut c, mut r, mut off, mut row) = ([Vec3::ZERO; 2], [[0.0; 3]; 2], 0, 0.0);
        for i in 0..2 {
            let j = &self.j[i];
            // how far it is past the hip, the knee and the ankle
            let h = [(m - j[0]).dot(down), (m - j[1]).dot(down), (m - j[2]).dot(down)];
            let (p, u) = if h[0] <= 0.0 {
                off += (h[0] < -1.0) as i32;
                (0, 0.0)
            } else if h[1] <= 0.0 {
                (0, h[0] / (h[0] - h[1]))
            } else if h[2] <= 0.0 {
                (1, h[1] / (h[1] - h[2]))
            } else {
                off += (h[2] > 3.0) as i32;
                (1, 1.0)
            };
            let limb = j[p + 1] - j[p];
            c[i] = j[p] + limb * u;
            r[i] = thick(self.girth, (p as f32 + u) * 12.5);
            // cut at a slant a leg is deeper than it is thick, and with the knees apart wider
            let q = 1.0 / (limb.dot(down) * self.per[i][p]).max(0.5);
            let slant = |along: Vec3| { let t = limb.dot(along) * self.per[i][p] * q; (1.0 + t * t).sqrt() };
            let deep = slant(front);
            r[i][0] *= slant(side);
            r[i][1] *= deep;
            r[i][2] *= deep;
            row += (p as f32 + u) * 6.25;
        }
        (off < 2).then_some(Cut { side, front, c, r, row })
    }

    /// A place between them: `u` of the way down the thighs (`part` 0) or the shins (1), `v` of
    /// the way from the left to the right. Where it is, the side, the front, and how thick.
    fn along(&self, part: usize, u: f32, v: f32) -> (Vec3, Vec3, Vec3, [f32; 3]) {
        let p = |i: usize| self.j[0][i].lerp(self.j[1][i], v);
        let (a, b) = (p(part), p(part + 1));
        let down = (b - a).normalize_or(self.way[part]);
        let side = self.side.reject_from_normalized(down).normalize_or(Vec3::X);
        (a.lerp(b, u), side, side.cross(down), thick(self.girth, (part as f32 + u) * 12.5))
    }
}

/// How a net is laid for the way somebody is standing, sitting or lying.
struct Laid {
    at: [Vec3; N],
    /// how much of the way there it is taken in a sixtieth of a second
    hold: [f32; N],
    /// how far each column has left off hanging: folded over a lap, cloth may crumple
    loose: [f32; COLS],
    /// under their weight
    press: [bool; COLS],
}

#[derive(Clone, Debug)]
pub struct Cloth {
    d: Drape,
    /// where each knot is, and where it was: world metres
    p: [Vec3; N],
    q: [Vec3; N],
    /// where it is at rest, and the seam above it: model texels
    home: [Vec3; N],
    seam: [Vec3; COLS],
    /// as it was sewn: down to each knot, round to the next, and across to the two beside it
    /// in the row above
    down: [f32; N],
    round: [f32; N],
    slant: [[f32; 2]; N],
    turn: [Quat; N],
    /// which way the piece between a knot and the next one round faces: to the side, to the front
    out: [(f32, f32); COLS],
    /// 1 for what hangs in front of the legs, -1 behind them, 0 beside
    fore: [f32; COLS],
    /// it goes round two legs that are not a pair
    odd: bool,
    /// how far each thigh is from the middle, and where the cloth passes the widest of the hips
    hip_x: f32,
    hip: [Vec3; COLS],
    /// half widths of the hips, a row of the torso at a time from the tenth
    hips: [[f32; 3]; 12],
    girth: [[f32; 3]; GIRTH],
    /// how much is cut off the corners of all these; and are they square, as whoever was born has them
    corner: f32,
    square: bool,
    /// how much nearer to them than a knot the stretch between two knots may come, where it goes round a corner
    tuck: f32,
    /// where the shoulders are at rest, and how far it is from there to the crotch
    trunk: (f32, f32),
    /// where the hips were, in the world, and which way they faced
    hips_at: (Vec3, f32),
    clock: f32,
    ready: bool,
}

#[inline]
fn at(c: usize, r: usize) -> usize {
    c * ROWS + r
}
#[inline]
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Which way a bit of cloth faces, from which way it hangs and which way is round.
fn facing(along: Vec3, across: Vec3) -> Quat {
    let y = -along.normalize_or(Vec3::NEG_Y);
    let x = across.reject_from_normalized(y).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize()
}

impl Cloth {
    pub fn new(s: &Shape, rest: &Rest) -> Option<Cloth> {
        let d = s.drape?;
        let k = s.s;
        let home: [Vec3; N] = std::array::from_fn(|i| rest.at(B::knot(i / ROWS, i % ROWS + 1)));
        let seam: [Vec3; COLS] = std::array::from_fn(|c| d.knot(s, c, 0));
        let above = |c: usize, r: usize| if r == 0 { seam[c % COLS] } else { home[at(c % COLS, r - 1)] };
        // a finger of room between the cloth and whatever is worn under it
        let room = 0.65 * k;
        let mut out = Cloth {
            d,
            p: [Vec3::ZERO; N],
            q: [Vec3::ZERO; N],
            down: std::array::from_fn(|i| (home[i] - above(i / ROWS, i % ROWS)).length()),
            round: std::array::from_fn(|i| (home[at((i / ROWS + 1) % COLS, i % ROWS)] - home[i]).length()),
            slant: std::array::from_fn(|i| [(home[i] - above(i / ROWS + 1, i % ROWS)).length(), (home[i] - above(i / ROWS + COLS - 1, i % ROWS)).length()]),
            turn: [Quat::IDENTITY; N],
            out: std::array::from_fn(|c| {
                let e = home[at((c + 1) % COLS, 1)] - home[at(c, 1)];
                let l = e.x.hypot(e.z).max(1e-3);
                (e.z / l, e.x / l)
            }),
            fore: std::array::from_fn(|c| {
                let p = home[at(c, 1)];
                if p.z.abs() > 0.35 * p.x.abs() { -p.z.signum() } else { 0.0 }
            }),
            odd: s.odd.is_some(),
            hip_x: rest.at(B::ThighR).x.max(-rest.at(B::ThighL).x).max(0.5),
            hip: {
                let q = d.ring(s, ((s.torso(d.from).y - s.torso(17.5).y) / row(s)).max(0.0), 0.4 * k);
                std::array::from_fn(|c| Drape::at(&q, c as f32 / COLS as f32))
            },
            // (whoever was cast has the corners taken off, and whoever was born has not, unless they are smooth: `body::real`)
            corner: if s.born.is_some() && !s.smooth() { 0.05 * k } else { 0.5 * k + room * 0.35 },
            square: s.born.is_some() && !s.smooth(),
            tuck: 0.42 * k,
            hips: std::array::from_fn(|i| { let (q, r) = (s.torso(10.0 + i as f32), room * if s.born.is_some() { 1.0 } else { 0.8 }); [q.hw + r, q.hf + r, q.hb + r] }),
            girth: std::array::from_fn(|i| {
                let r = 25.0 * i as f32 / (GIRTH - 1) as f32;
                let (q, on) = (s.leg(1.0, r), room + d.under[(r > 13.0) as usize] * k);
                // (as wide as the stouter of the two)
                let o = s.leg(-1.0, r);
                [q.hw.max(o.hw) + on, q.hf.max(o.hf) + on, q.hb.max(o.hb) + on]
            }),
            trunk: (s.shoulder, s.shoulder - s.crotch),
            home,
            seam,
            hips_at: (Vec3::ZERO, 0.0),
            clock: 0.0,
            ready: false,
        };
        out.turn = std::array::from_fn(|i| { let (a, b) = out.lie(&home, &seam, i); facing(a, b) });
        Some(out)
    }

    pub fn reset(&mut self) {
        self.ready = false;
    }

    /// How the cloth lies at every knot: which way it goes down, and which way round.
    #[inline]
    fn lie(&self, m: &[Vec3; N], pins: &[Vec3; COLS], i: usize) -> (Vec3, Vec3) {
        let (c, r) = (i / ROWS, i % ROWS);
        let up = if r == 0 { pins[c] } else { m[i - 1] };
        let down = if r + 1 == ROWS {
            m[i] - up
        } else if r == 0 {
            // (the first of them lies more the way it comes from the seam: tilted with what is
            // below it, it would pull the cloth over the hips inwards)
            (m[i] - up) * 1.5 + (m[i + 1] - up) * 0.5
        } else {
            m[i + 1] - up
        };
        (down.normalize_or(Vec3::NEG_Y), (m[at((c + 1) % COLS, r)] - m[at((c + COLS - 1) % COLS, r)]).normalize_or(Vec3::X))
    }

    /// Where the cut would put every knot, and how firmly it is laid there.
    fn guide(&self, fr: &Frames, pelvis: &Affine3A, pins: &[Vec3; COLS], legs: &Legs, on: &Under) -> Laid {
        let mut out = Laid { at: [Vec3::ZERO; N], hold: [0.0; N], loose: [0.0; COLS], press: [false; COLS] };
        // hanging, it only turns with the hips
        let f = fr.rot(B::Pelvis) * Vec3::NEG_Z;
        let turn = if f.x.hypot(f.z) > 0.3 { Quat::from_rotation_y((-f.x).atan2(-f.z)) } else { Quat::IDENTITY };
        // how far each thigh is lifted away from hanging, and how far the hips are tipped over
        let up = [0, 1].map(|i| 1.0 - soft(0.35, 0.80, (legs.j[i][0].y - legs.j[i][1].y) * legs.per[i][0]));
        let tipped = soft(0.25, 0.70, 1.0 - (fr.rot(B::Pelvis) * Vec3::Y).y);
        let firm = 0.012 + 0.036 * self.d.stiff + 0.022 * self.d.flare;
        let (hip, wide) = (self.hip_x, self.girth[0][0]);
        // is what they are on right under their thighs, and on which side of them?
        let level = on.seat.map_or(on.floor, |s| s.0);
        let low = (legs.j[0][0] + legs.j[1][0]).y * 0.25 + legs.knee.y * 0.5 - level < 1.6 * self.girth[0][2];
        let faces = legs.side.cross(legs.way[0]).normalize_or(Vec3::NEG_Z).y;
        for c in 0..COLS {
            let cut = self.home[at(c, 1)];
            let v = (0.5 + cut.x / (2.0 * hip)).clamp(0.0, 1.0);
            // a lap holds up what is in front of it. What is behind only comes along when it is
            // sat on, or when they are lying down
            let back = soft(-0.3, 0.5, cut.z / cut.x.hypot(cut.z).max(0.1));
            let k = (up[0] + (up[1] - up[0]) * v) * (1.0 - back * (1.0 - on.laid.max(tipped)));
            let press = k > 0.5 && self.fore[c] != 0.0 && (self.fore[c] < 0.0 && on.laid > 0.5 || low && faces * self.fore[c] < -0.6);
            out.press[c] = press;
            out.loose[c] = k;
            let hang = |r: usize| pins[c] + turn * (self.home[at(c, r)] - self.seam[c]);
            if k <= 0.0 {
                for r in 0..ROWS {
                    out.at[at(c, r)] = hang(r);
                    out.hold[at(c, r)] = firm * (1.0 - 0.10 * r as f32);
                }
                continue;
            }
            // from the seam over the hip, along the thigh, and down the shin, by the yard
            let beside = (cut.x - cut.x.clamp(-hip, hip)).clamp(-wide, wide);
            let face = if cut.z < 0.0 { 1 } else { 2 };
            let lean = (-cut.z / self.girth[0][face]).clamp(-1.0, 1.0);
            let to = |part: usize, u: f32| {
                let (mid, side, front, g) = legs.along(part, u, v);
                (mid + side * beside + front * lean * g[face], front)
            };
            let (knee, (foot, front)) = (to(0, 1.0).0, to(1, 1.0));
            let way = if press {
                // round the hips, and flat on whatever it is they are on
                let flat = |p: Vec3| Vec3::new(p.x, p.y.min(level), p.z);
                [pins[c], pelvis.transform_point3(self.hip[c]), flat(to(0, 0.15).0), flat(knee), if on.seat.is_some() { foot } else { flat(foot) }]
            } else {
                // (in front of a shin that faces the ground it falls straight from the knee)
                let foot = if cut.z < 0.0 { foot.lerp(knee + Vec3::NEG_Y * 12.0, soft(0.15, 0.45, -front.y)) } else { foot };
                let over = to(0, legs.crease.max(0.08)).0;
                [pins[c], over, over.lerp(knee, 0.5), knee, foot]
            };
            // over the edge of the lap it hangs of its own accord
            let edge = cut.x.abs() > hip + wide || self.fore[c] == 0.0;
            let hold = if press { 0.60 } else if edge && !press { 0.05 } else { 0.30 };
            let (mut leg, mut gone, mut l) = (0, 0.0f32, 0.0f32);
            for r in 0..ROWS {
                let i = at(c, r);
                l += self.down[i];
                while leg < way.len() - 2 && gone + way[leg].distance(way[leg + 1]) < l {
                    gone += way[leg].distance(way[leg + 1]);
                    leg += 1;
                }
                let along = way[leg] + (way[leg + 1] - way[leg]).normalize_or(Vec3::NEG_Y) * (l - gone);
                out.at[i] = hang(r).lerp(along, k);
                out.hold[i] = firm * (1.0 - 0.10 * r as f32) * (1.0 - k) + hold * k;
            }
        }
        out
    }

    /// Advance, and put the net's bones where its knots are. `vel` and `wind` in metres a second.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, rest: &Rest, fr: &mut Frames, on: &Under, pos: Vec3, yaw: Quat, vel: Vec3, wind: Vec3, dt: f32) {
        let inv = yaw.inverse();
        let pelvis = fr.skin(rest, B::Pelvis.i());
        let back = pelvis.inverse();
        let pins: [Vec3; COLS] = std::array::from_fn(|c| pelvis.transform_point3(self.seam[c]));
        let legs = Legs::new(fr, &self.girth, self.odd);
        let laid = self.guide(fr, &pelvis, &pins, &legs, on);

        // the most of what the hips have done since, it has done with them
        let ahead = yaw * (fr.rot(B::Pelvis) * Vec3::NEG_Z);
        let now = (pos + yaw * (fr.pos(B::Pelvis) / 32.0), if ahead.x.hypot(ahead.z) > 0.3 { (-ahead.x).atan2(-ahead.z) } else { self.hips_at.1 });
        let was_at = std::mem::replace(&mut self.hips_at, now);
        // (of a step longer than can be worked out below, all of the rest: whoever is only moved now
        // and then does not trail their skirts behind them)
        let real = dt;
        let dt = dt.clamp(0.0, 0.1);
        let slack = if on.held { 0.0 } else { 1.0 - WITH };
        let with = 1.0 - slack * (dt / real.max(1e-4)).min(1.0);
        let turned = Quat::from_rotation_y((now.1 - was_at.1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI);
        let along = |p: Vec3| inv * (p.lerp(turned * (p - was_at.0) + now.0, with) - pos) * 32.0;
        let mut m = self.p.map(along);
        let mut was = self.q.map(along);
        let mut sub = ((dt * RATE).ceil() as usize).clamp(1, 3);
        let mut h = dt / sub as f32;
        // new to it, or carried off somewhere: it starts as it was cut, and settles
        let fresh = !self.ready || (0..COLS).any(|c| (m[at(c, 0)] - pins[c]).length_squared() > 40.0 * 40.0);
        if fresh {
            m = laid.at;
            was = m;
            (sub, h) = (24, 1.0 / RATE);
        }
        self.clock += dt;
        let f60 = h * 60.0;
        let own = inv * if fresh { Vec3::ZERO } else { vel } * 32.0 * h * 0.92 * slack;
        let blow = inv * if fresh { Vec3::ZERO } else { wind } * 32.0 * (0.95 - 0.55 * self.d.stiff);
        let keep = 0.90f32.powf(f60);
        let rub = 1.0 - 0.55f32.powf(f60);
        let hold = laid.hold.map(|h| 1.0 - (1.0 - h).powf(f60));
        let gust: [f32; N] = std::array::from_fn(|i| {
            let (c, r) = ((i / ROWS) as f32, (i % ROWS) as f32);
            0.6 + 0.4 * (self.clock * 2.7 + c * 1.3).sin() + 0.25 * (self.clock * 7.1 + c * 2.1 + r).sin()
        });

        if on.far && !fresh {
            let k = 1.0 - (-dt / 0.09).exp();
            for i in 0..N { (was[i], m[i]) = (m[i], m[i].lerp(laid.at[i], k)); }
            self.sew(&mut m, &pins, &laid);
            self.hold_out(&mut m, &mut was, &pins, &legs, &laid);
            sub = 0;
        }
        for _ in 0..sub {
            for i in 0..N {
                let v = own + (m[i] - was[i] - own) * keep;
                was[i] = m[i];
                m[i] += v.clamp_length_max(6.0) + (Vec3::NEG_Y * FALL + blow * gust[i]) * h * h;
                m[i] = m[i].lerp(laid.at[i], hold[i]);
            }
            for turn in 0..3 {
                self.sew(&mut m, &pins, &laid);
                self.hold_out(&mut m, &mut was, &pins, &legs, &laid);
                if self.square {
                    self.round_corners(&mut m, &mut was, &pins, &pelvis, &back, &laid);
                }
                if turn == 2 {
                    self.bridge(&mut m, &mut was, &legs, &laid);
                }
                for i in 0..N {
                    let p = rest_on(on, self.off_hips(&pelvis, &back, m[i]), laid.press[i / ROWS]);
                    if turn == 2 && p.distance_squared(m[i]) > 1e-4 {
                        // what lies on something does not slide about on it
                        was[i] = was[i].lerp(p, rub);
                    }
                    m[i] = p;
                }
            }
        }

        // whatever else, cloth is as long as it is
        for i in 0..N {
            let up = if i % ROWS == 0 { pins[i / ROWS] } else { m[i - 1] };
            m[i] = rest_on(on, up + (m[i] - up).clamp_length_max(self.down[i] * 1.18), laid.press[i / ROWS]);
        }

        let lies: [(Vec3, Vec3); N] = std::array::from_fn(|i| self.lie(&m, &pins, i));
        for i in 0..N {
            self.p[i] = pos + yaw * (m[i] / 32.0);
            self.q[i] = pos + yaw * (was[i] / 32.0);
            fr.0[B::knot(i / ROWS, i % ROWS + 1).i()] = Affine3A::from_rotation_translation((facing(lies[i].0, lies[i].1) * self.turn[i].inverse()).normalize(), m[i]);
        }
        self.ready = true;
    }

    /// Bring the knots back to the distances they were sewn at.
    fn sew(&self, m: &mut [Vec3; N], pins: &[Vec3; COLS], laid: &Laid) {
        for r in 0..ROWS {
            for c in 0..COLS {
                let i = at(c, r);
                // down: it neither stretches nor shrinks, and the lower gives way
                let up = if r == 0 { pins[c] } else { m[i - 1] };
                let d = m[i] - up;
                let l = d.length().max(1e-3);
                let off = d * ((l - self.down[i]) / l);
                if r == 0 {
                    m[i] -= off;
                } else {
                    m[i] -= off * 0.82;
                    m[i - 1] += off * 0.18;
                }
                // round: it would sooner not crumple, and gives a little over a long stride
                let j = at((c + 1) % COLS, r);
                let d = m[j] - m[i];
                let l = d.length().max(1e-3);
                let (least, most, give) = (self.round[i] * (0.86 - 0.5 * laid.loose[c]), self.round[i] * 1.04, self.round[i] * 1.45);
                let off = if l > most { (l - most) * 0.10 + (l - give).max(0.0) * 0.35 } else if l < least { (l - least) * 0.12 } else { 0.0 };
                if off != 0.0 {
                    let e = d * (off / l);
                    m[i] += e;
                    m[j] -= e;
                }
                // across: it does not shear far
                for (s, side) in [1, COLS - 1].into_iter().enumerate() {
                    let q = (c + side) % COLS;
                    let up = if r == 0 { pins[q] } else { m[at(q, r - 1)] };
                    let d = m[i] - up;
                    let l2 = d.length_squared();
                    let far = self.slant[i][s] * 1.35;
                    if l2 > far * far {
                        let l = l2.sqrt();
                        let e = d * ((l - far) / l) * 0.5;
                        m[i] -= e;
                        if r > 0 {
                            m[at(q, r - 1)] += e * 0.25;
                        }
                    }
                }
            }
        }
    }

    /// Every piece of cloth from one knot to the next one round, in every row and half way
    /// between the rows, outside both legs. Legs are boxes with their corners taken off.
    fn hold_out(&self, m: &mut [Vec3; N], was: &mut [Vec3; N], pins: &[Vec3; COLS], legs: &Legs, laid: &Laid) {
        // drawn, cloth is not straight from one knot to the next: it leaves each the way it faces
        // there, and between them stands out over a bend, or sags a little
        let lies: [(Vec3, Vec3); N] = std::array::from_fn(|i| self.lie(m, pins, i));
        let bow = |i: usize, j: usize| (lies[i].1 - lies[j].1) * (self.round[i] * 0.25);
        let fall = |i: usize| {
            let up = if i % ROWS == 0 { (m[i] - pins[i / ROWS]).normalize_or(Vec3::NEG_Y) } else { lies[i - 1].0 };
            (up - lies[i].0) * (self.down[i] * 0.25)
        };
        let falls: [Vec3; N] = std::array::from_fn(fall);
        for half in 0..ROWS * 2 {
            let (r, between) = (half / 2, half % 2 == 0);
            for c in 0..COLS {
                let d = (c + 1) % COLS;
                // what somebody is sitting on stays where it is
                let (fi, fj) = (!laid.press[c] as i32 as f32, !laid.press[d] as i32 as f32);
                if fi + fj == 0.0 {
                    continue;
                }
                let (i, j) = (at(c, r), at(d, r));
                let (mut p, mut q, mut out) = (m[i], m[j], bow(i, j));
                if between {
                    let (a, b, up) = if r == 0 { (pins[c], pins[d], Vec3::ZERO) } else { (m[i - 1], m[j - 1], bow(i - 1, j - 1)) };
                    (p, q, out) = ((p + a) * 0.5, (q + b) * 0.5, (out + up + falls[i] + falls[j]) * 0.5);
                }
                let mid = (p + q) * 0.5;
                let Some(cut) = legs.cut(mid) else { continue };
                let e = q - p;
                let (ex, ef) = (e.dot(cut.side), e.dot(cut.front));
                let l = ex.hypot(ef);
                let home = self.out[c];
                if home.1 > 0.0 && cut.row < 12.5 * legs.crease {
                    continue;
                }
                let (mut nx, mut nf) = if l > 0.3 { (-ef / l, ex / l) } else { home };
                let same = nx * home.0 + nf * home.1;
                if same < 0.3 {
                    // bunched up, or inside out: sooner the way it was sewn
                    (nx, nf) = (nx + home.0 * (1.0 - same), nf + home.1 * (1.0 - same));
                    let l = nx.hypot(nf).max(1e-3);
                    (nx, nf) = (nx / l, nf / l);
                }
                let out = out.dot(cut.side) * nx + out.dot(cut.front) * nf;
                let (mut deep, mut t) = (0.0f32, 0.0f32);
                for k in 0..2 {
                    let o = cut.c[k] - mid;
                    let (cx, cf) = (o.dot(cut.side), o.dot(cut.front));
                    let (h, x, f) = reach(cut.r[k][0], cut.r[k][if nf > 0.0 { 1 } else { 2 }], self.corner, nx, nf);
                    let over = cx * nx + cf * nf + h;
                    if over <= out.min(0.0) {
                        continue;
                    }
                    let u = 0.5 + ((cx + x) * ex + (cf + f) * ef) / (l * l).max(0.1);
                    let over = over - out * if between { 1.0 } else { (4.0 * u * (1.0 - u)).max(0.0) };
                    // beyond the end of this piece, the next one is nearer
                    let past = (-u).max(u - 1.0).max(0.0);
                    let over = over * (1.0 - past * 2.5);
                    if over > deep {
                        (deep, t) = (over, u.clamp(0.0, 1.0));
                    }
                }
                if deep <= 0.0 {
                    continue;
                }
                let (u, v) = (1.0 - t, t);
                let push = (cut.side * nx + cut.front * nf) * (deep.min(2.5) / (u * u * fi + v * v * fj).max(0.15));
                let both = if between && r == 0 { 2.0 } else { 1.0 };
                for (i, w) in [(i, u * both * fi), (j, v * both * fj)] {
                    m[i] += push * w;
                    was[i] += push * (w * DEAD);
                    if between && r > 0 {
                        m[i - 1] += push * w;
                        was[i - 1] += push * (w * DEAD);
                    }
                }
            }
        }
    }

    /// The hips of whoever was born have corners, and every piece of cloth from one knot to the next goes round them, in every row and half way between the rows.
    fn round_corners(&self, m: &mut [Vec3; N], was: &mut [Vec3; N], pins: &[Vec3; COLS], pelvis: &Affine3A, back: &Affine3A, laid: &Laid) {
        for half in 0..ROWS * 2 {
            let (r, between) = (half / 2, half % 2 == 0);
            for c in 0..COLS {
                let d = (c + 1) % COLS;
                if laid.press[c] || laid.press[d] { continue; }
                let (i, j) = (at(c, r), at(d, r));
                let (mut p, mut q) = (m[i], m[j]);
                if between {
                    let (a, b) = if r == 0 { (pins[c], pins[d]) } else { (m[i - 1], m[j - 1]) };
                    (p, q) = ((p + a) * 0.5, (q + b) * 0.5);
                }
                let (p, q) = (back.transform_point3(p), back.transform_point3(q));
                let row = (self.trunk.0 - (p.y + q.y) * 0.5) / self.trunk.1 * 20.0 - 10.0;
                if !(0.0..11.0).contains(&row) { continue; }
                let (n, t) = (row as usize, row.fract());
                let w = |k: usize| self.hips[n][k] + (self.hips[n + 1][k] - self.hips[n][k]) * t;
                let (ex, ez) = (q.x - p.x, q.z - p.z);
                let l = ex.hypot(ez);
                if l < 0.3 { continue; }
                // (outwards: the way it was sewn)
                let (mut nx, mut nz) = (-ez / l, ex / l);
                let home = (p.x + q.x) * nx + (p.z + q.z) * nz;
                if home < 0.0 { (nx, nz) = (-nx, -nz); }
                // (no farther out than it was cut to be there: or it would be pushed out by this and drawn in by its seams for ever)
                let (x, z) = ((w(0) - self.tuck).copysign(nx), (w(if nz < 0.0 { 1 } else { 2 }) - self.tuck).copysign(nz));
                let u = ((x - p.x) * ex + (z - p.z) * ez) / (l * l);
                let deep = (x - p.x) * nx + (z - p.z) * nz;
                if deep <= 0.0 || !(-0.15..=1.15).contains(&u) { continue; }
                let u = u.clamp(0.0, 1.0);
                let (a, b) = (1.0 - u, u);
                let push = pelvis.transform_vector3(Vec3::new(nx, 0.0, nz)) * (deep.min(2.5) / (a * a + b * b).max(0.3));
                let both = if between && r == 0 { 2.0 } else { 1.0 };
                for (i, w) in [(i, a * both), (j, b * both)] {
                    m[i] += push * w;
                    was[i] += push * (w * DEAD);
                    if between && r > 0 {
                        m[i - 1] += push * w;
                        was[i - 1] += push * (w * DEAD);
                    }
                }
            }
        }
    }

    /// What was cut to hang in front of the legs hangs in front of the gap between them too, and
    /// likewise behind.
    fn bridge(&self, m: &mut [Vec3; N], was: &mut [Vec3; N], legs: &Legs, laid: &Laid) {
        for i in 0..N {
            let way = self.fore[i / ROWS];
            if way == 0.0 || laid.press[i / ROWS] {
                continue;
            }
            let Some(cut) = legs.cut(m[i]) else { continue };
            if way > 0.0 && cut.row < 12.5 * legs.crease {
                continue;
            }
            let [a, b] = cut.c.map(|c| ((c - m[i]).dot(cut.side), (c - m[i]).dot(cut.front)));
            let (dx, df) = (b.0 - a.0, b.1 - a.1);
            let l2 = dx * dx + df * df;
            let v = -(a.0 * dx + a.1 * df) / l2.max(0.1);
            if dx < 0.2 || !(0.0..=1.0).contains(&v) {
                continue;
            }
            let l = l2.sqrt();
            let (nx, nf) = (-df / l * way, dx / l * way);
            let k = if way > 0.0 { 1 } else { 2 };
            let deep = a.0 * nx + a.1 * nf + cut.r[0][k] * (1.0 - v) + cut.r[1][k] * v;
            if deep > 0.0 {
                let push = (cut.side * nx + cut.front * nf) * deep.min(4.0);
                m[i] += push;
                was[i] += push * DEAD;
            }
        }
    }

    /// Out of the hips, which tip with the pelvis.
    fn off_hips(&self, pelvis: &Affine3A, back: &Affine3A, m: Vec3) -> Vec3 {
        let mut l = back.transform_point3(m);
        let r = (self.trunk.0 - l.y) / self.trunk.1 * 20.0 - 10.0;
        if !(0.0..11.0).contains(&r) {
            return m;
        }
        let (i, t) = (r as usize, r.fract());
        let w = |k: usize| self.hips[i][k] + (self.hips[i + 1][k] - self.hips[i][k]) * t;
        let (a, b) = (w(0), w(if l.z < 0.0 { 1 } else { 2 }));
        let (x, z) = (l.x.abs(), l.z.abs());
        // 1 on its surface, less inside
        let e = (x / a).max(z / b).max((x + z) / (a + b - self.corner));
        if e >= 1.0 {
            return m;
        }
        let k = 1.0 / e.max(0.05);
        (l.x, l.z) = (l.x * k, l.z * k);
        m + (pelvis.transform_point3(l) - m).clamp_length_max(4.0)
    }
}

/// On the chair, or on the floor. A cushion gives a little under what is sat on.
fn rest_on(on: &Under, mut m: Vec3, press: bool) -> Vec3 {
    let mut y = on.floor + 0.25;
    if let Some((high, front, half)) = on.seat {
        if m.z > front && m.x.abs() < half {
            y = y.max(if press { high - 0.6 } else { high + 0.25 });
        }
    }
    m.y = m.y.max(y);
    m
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::body::shape::Condition;
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    const CUTS: [(&str, Drape); 6] = [
        ("pleated", Drape { from: 14.0, len: 9.0, flare: 0.75, stiff: 0.55, under: [0.0; 2], bell: false }),
        ("long", Drape { from: 14.0, len: 21.0, flare: 0.55, stiff: 0.55, under: [0.0; 2], bell: false }),
        ("gown", Drape { from: 13.0, len: 23.0, flare: 0.65, stiff: 0.05, under: [0.0; 2], bell: false }),
        ("pencil", Drape { from: 14.0, len: 12.5, flare: 0.0, stiff: 0.55, under: [0.0; 2], bell: false }),
        ("kimono", Drape { from: 13.0, len: 22.0, flare: 0.12, stiff: 0.05, under: [0.0; 2], bell: false }),
        ("uniform", Drape { from: 11.2, len: 20.8, flare: 0.44, stiff: 0.75, under: [0.0; 2], bell: true }),
    ];

    fn wearing(d: Drape, seed: u64) -> Animator {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(seed)));
        let mut s = Shape::new(&p, &Condition::natural(&p, 25.0));
        s.drape = Some(d);
        Animator::new(s, Style::default(), true, 1)
    }
    fn drive<'a>(g: Ground<'a>) -> Drive<'a> {
        Drive { pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Mood::default(), signs: Signs::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: g }
    }
    fn knots(a: &Animator) -> Vec<Vec3> {
        (0..COLS).flat_map(|c| (1..=ROWS).map(move |r| B::knot(c, r))).map(|b| a.frames.pos(b)).collect()
    }
    /// How deep a point is inside a leg, texels: along the bone from the hip to the knee, or on
    /// to the ankle, and as thick as the flesh there.
    fn inside(a: &Animator, m: Vec3) -> f32 {
        let mut deep = 0.0f32;
        for side in [-1.0f32, 1.0] {
            let [t, s, f, _] = B::leg(side);
            for (x, y, r0, r1) in [(t, s, 2.0, 12.0), (s, f, 13.0, 23.0)] {
                let (x, y) = (a.frames.pos(x), a.frames.pos(y));
                let u = (m - x).dot(y - x) / (y - x).length_squared();
                if (0.08..0.95).contains(&u) {
                    let q = a.shape.leg(side, r0 + (r1 - r0) * u);
                    deep = deep.max(q.hw.min(q.hf).min(q.hb) - (m - x.lerp(y, u)).length());
                }
            }
        }
        deep
    }

    /// Whatever is worn, however they stand, sit, walk or lie: cloth goes over the legs and
    /// not through them, stays above the floor, and is as long as it was cut.
    #[test]
    fn over_the_legs_and_never_through() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for (name, cut) in CUTS {
            for (what, stance, speed, act) in [
                ("standing", Stance::Stand, 0.0, Act::None), ("walking", Stance::Stand, 1.4, Act::None), ("running", Stance::Stand, 4.0, Act::None), ("crouching", Stance::Crouch, 0.0, Act::None), ("sitting", Stance::Sit, 0.0, Act::None),
                ("on the floor", Stance::Floor, 0.0, Act::None), ("kneeling", Stance::Kneel, 0.0, Act::None), ("crawling", Stance::Crawl, 0.6, Act::None), ("in bed", Stance::Lie, 0.0, Act::None), ("dancing", Stance::Stand, 0.0, Act::Dance),
            ] {
                let mut a = wearing(cut, 3);
                let mut d = drive(&g);
                for _ in 0..30 {
                    a.update(1.0 / 60.0, &d);
                }
                (d.stance, d.act, d.vel) = (stance, act, Vec3::new(0.0, 0.0, -speed));
                let (mut deep, mut low, mut long, mut often, mut all) = (0.0f32, 9.0f32, 0.0f32, 0, 0);
                for f in 0..260 {
                    d.pos += d.vel / 60.0;
                    a.update(1.0 / 60.0, &d);
                    if f < 60 {
                        continue;
                    }
                    let m = knots(&a);
                    let c = a.cloth.as_ref().expect("cloth");
                    for i in 0..N {
                        assert!(m[i].is_finite(), "{name} {what}");
                        // (what one sits or lies on may press it into the flesh)
                        if !matches!(stance, Stance::Sit | Stance::Lie | Stance::Kneel | Stance::Floor) || c.home[i].z < 0.0 && stance != Stance::Floor {
                            let v = inside(&a, m[i]);
                            deep = deep.max(v);
                            // (a shin kicking out from under a hem catches it for a moment)
                            often += (v > 0.7) as i32;
                            all += 1;
                        }
                        low = low.min(m[i].y);
                        if i % ROWS > 0 {
                            long = long.max((m[i] - m[i - 1]).length() / c.down[i] - 1.0);
                        }
                    }
                }
                let often = often as f32 / all as f32 * 100.0;
                let line = format!("{name:>8} {what:<12} in a leg {often:.2}% of the time, {deep:.1} deep at most; lowest {low:.1}, stretched {:.0}%", long * 100.0);
                eprintln!("{line}");
                if often > 0.5 || deep > 3.0 || low < -0.1 || long > 0.30 {
                    bad.push(line);
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    /// People far away, and on slow machines, are only moved now and then: what they wear must
    /// not trail behind them like a flag for it.
    #[test]
    fn long_steps_do_not_lift_it() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for (name, cut) in CUTS {
            let hem = |every: f32, speed: f32| {
                let mut a = wearing(cut, 3);
                let mut d = drive(&g);
                for _ in 0..30 {
                    a.update(1.0 / 60.0, &d);
                }
                d.vel = Vec3::new(0.0, 0.0, -speed);
                let (mut sum, mut n, mut top) = (0.0, 0.0, f32::MIN);
                for f in 0..(7.0 / every) as i32 {
                    d.pos += d.vel * every;
                    a.update(every, &d);
                    if f as f32 * every > 2.0 {
                        let m = knots(&a);
                        for c in 0..COLS {
                            let y = m[at(c, ROWS - 1)].y;
                            (sum, n, top) = (sum + y, n + 1.0, top.max(y));
                        }
                    }
                }
                (sum / n, top)
            };
            for speed in [1.4, 4.0] {
                let (usual, high) = hem(1.0 / 60.0, speed);
                for every in [0.1, 0.25, 0.5] {
                    let (now, top) = hem(every, speed);
                    let line = format!("{name:>8} at {speed} m/s, every {every} s: hem at {now:.1}, at most {top:.1}; usually {usual:.1}, at most {high:.1}");
                    eprintln!("{line}");
                    // (a shin kicking out may catch it for a moment)
                    if now > usual + 2.0 || top > high + 7.5 {
                        bad.push(line);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    /// The same for an apron over trousers, a ponytail and the ends of a sash: what swings, hangs
    /// as it does at any other speed.
    #[test]
    fn long_steps_do_not_lift_what_swings() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for (name, b) in [("apron", B::FlapF), ("coat tail", B::FlapB), ("ponytail", B::Tail2), ("sash", B::Sash2)] {
            let lift = |every: f32, speed: f32| {
                let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(3)));
                let mut a = Animator::new(Shape::new(&p, &Condition::natural(&p, 25.0)), Style::default(), true, 1);
                let mut d = drive(&g);
                for _ in 0..60 {
                    a.update(1.0 / 60.0, &d);
                }
                d.vel = Vec3::new(0.0, 0.0, -speed);
                let (mut sum, mut n, mut top) = (0.0, 0.0, 0.0f32);
                for f in 0..(8.0 / every) as i32 {
                    d.pos += d.vel * every;
                    a.update(every, &d);
                    if f as f32 * every > 2.0 {
                        // how far from hanging straight down, in degrees
                        let down = a.frames.rot(b) * Vec3::NEG_Y;
                        let up = down.angle_between(Vec3::NEG_Y).to_degrees();
                        (sum, n, top) = (sum + up, n + 1.0, top.max(up));
                    }
                }
                (sum / n, top)
            };
            for speed in [0.0, 1.4, 4.0] {
                let (usual, high) = lift(1.0 / 60.0, speed);
                for every in [0.1, 0.25, 0.5] {
                    let (now, top) = lift(every, speed);
                    let line = format!("{name:>9} at {speed} m/s, every {every} s: {now:.0} degrees, at most {top:.0}; usually {usual:.0}, at most {high:.0}");
                    eprintln!("{line}");
                    if now > usual + 14.0 || top > high + 25.0 {
                        bad.push(line);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }

    /// Standing still, the front of it hangs in front of both legs, and it is hardly wider at
    /// the hem than it was cut.
    #[test]
    fn it_hangs() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for (name, cut) in CUTS {
            for seed in 1..6 {
                let mut a = wearing(cut, seed);
                let d = drive(&g);
                for _ in 0..400 {
                    a.update(1.0 / 60.0, &d);
                }
                let m = knots(&a);
                let c = a.cloth.as_ref().expect("cloth");
                for r in 0..ROWS {
                    // no fold between the legs: the middle is no further back than its neighbours
                    let (z, beside) = (m[at(0, r)].z, (m[at(1, r)].z + m[at(COLS - 1, r)].z) * 0.5);
                    assert!(z < beside + 0.9, "{name}, row {r}: the middle at {z:.1}, beside it {beside:.1}");
                    let wide = |v: &dyn Fn(usize) -> Vec3| (v(at(3, r)).x - v(at(9, r)).x, v(at(6, r)).z - v(at(0, r)).z);
                    let (now, home) = (wide(&|i| m[i]), wide(&|i| c.home[i]));
                    assert!(now.0 < home.0 * 1.12 + 1.0 && now.1 < home.1 * 1.15 + 1.5, "{name}, row {r}: {now:.1?} across, and cut {home:.1?}");
                }
                let hem = (0..COLS).map(|c| m[at(c, ROWS - 1)].y).fold(0.0f32, f32::max);
                let low = c.home[ROWS - 1].y;
                assert!(hem < low + 4.0, "{name}: part of the hem stands {:.1} texels up", hem - low);
            }
        }
    }

    /// It is cloth and not smoke: a breeze stirs it, walking does not blow it out behind, and
    /// when they stop so does it.
    #[test]
    fn it_has_weight() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for (name, cut) in CUTS {
            let mut a = wearing(cut, 3);
            let mut d = drive(&g);
            let mean = |a: &Animator| (0..COLS).map(|c| a.frames.pos(B::knot(c, ROWS))).sum::<Vec3>() / COLS as f32;
            let run = |a: &mut Animator, d: &mut Drive, n: usize| {
                for _ in 0..n {
                    d.pos += d.vel / 60.0;
                    a.update(1.0 / 60.0, d);
                }
            };
            run(&mut a, &mut d, 200);
            let still = mean(&a);
            let len = (a.shape.torso(cut.from).y - still.y).max(4.0);
            d.wind = Vec3::new(5.0, 0.0, 0.0);
            run(&mut a, &mut d, 200);
            let lean = ((mean(&a) - still).x / len).atan().to_degrees();
            assert!(lean > 0.3 && lean < 22.0, "{name}: a breeze lifts it {lean:.0} degrees");
            d.wind = Vec3::ZERO;
            d.vel = Vec3::new(0.0, 0.0, -1.4);
            run(&mut a, &mut d, 240);
            let mut z = 0.0;
            for _ in 0..60 {
                run(&mut a, &mut d, 1);
                z += (mean(&a).z - a.frames.pos(B::Pelvis).z) / 60.0;
            }
            let trail = ((z - still.z) / len).atan().to_degrees();
            assert!(trail.abs() < 16.0, "{name}: at a walk it trails {trail:.0} degrees behind");
            d.vel = Vec3::ZERO;
            run(&mut a, &mut d, 75);
            let m = knots(&a);
            run(&mut a, &mut d, 6);
            let moved = knots(&a).iter().zip(&m).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
            assert!(moved < 0.9, "{name}: a second after they stopped it still swings {moved:.1} texels in a tenth of one");
            eprintln!("{name}: breeze {lean:.0}, walk {trail:.0} degrees, then {moved:.2}");
        }
    }

    #[test]
    fn a_ballroom_is_cheap() {
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut a = wearing(CUTS[2].1, 3);
        let mut d = drive(&g);
        d.act = Act::Dance;
        // (the best of ten rounds: whatever else the machine is busy with is not our doing)
        let round = |a: &mut Animator| {
            let t = std::time::Instant::now();
            for _ in 0..100 {
                a.update(1.0 / 60.0, &d);
            }
            t.elapsed().as_secs_f32() * 1e4
        };
        let us = (0..10).map(|_| round(&mut a)).fold(f32::MAX, f32::min);
        eprintln!("{us:.0} us for somebody in a gown, a frame");
        assert!(us < 700.0);
    }

    /// The finished thing, as it is drawn: in every garment that hangs, however somebody moves,
    /// nothing that is under it comes through it.
    #[test]
    fn nothing_shows_through() {
        use crate::body::build::{self, PersonLook};
        use crate::body::wardrobe::{Garment, Pattern, Slot};
        let g = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut bad = vec![];
        for worn in [&["blouse", "pleated"][..], &["blouse", "longskirt"], &["blouse", "pencil"], &["sundress"], &["gown"], &["maiddress"], &["kimono"], &["robe"], &["tshirt", "slacks", "longcoat"], &["blouse", "pleated", "longcoat"]] {
            let mut l = PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(3))));
            l.outfit.items.retain(|g| !matches!(g.slot(), Slot::OuterTop | Slot::OuterBottom | Slot::Jacket));
            for n in worn {
                l.outfit.put(Garment::named(n, 0, 0, Pattern::Solid, 1));
            }
            let mesh = build::build(&l);
            let (s, body) = (&mesh.shape, &mesh.body);
            let cut = s.drape.expect("something hangs");
            let knot = |v: u32| (0..4).any(|k| body.wgt[v as usize][k] > 0.0 && body.bone[v as usize][k] as usize >= B::knot(0, 1).i());
            // the points under it that it must hide
            let own = [B::Pelvis, B::ThighL, B::ThighR, B::ShinL, B::ShinR].map(|b| b.i());
            let of_body = |v: usize| (0..4).all(|k| body.wgt[v][k] <= 0.0 || own.contains(&(body.bone[v][k] as usize)));
            let hidden: Vec<usize> = (0..body.pos.len()).filter(|&v| of_body(v) && cut.hides(s, body.pos[v][1] * 32.0) > 0.99).collect();
            let hangs = body.idx.iter().filter(|v| knot(**v)).count() / 3;
            assert!(hangs > 200 && hidden.len() > 60, "{worn:?}: {hangs} triangles, {} points", hidden.len());
            for (what, stance, speed, act) in [
                ("standing", Stance::Stand, 0.0, Act::None), ("walking", Stance::Stand, 1.4, Act::None), ("running", Stance::Stand, 4.0, Act::None), ("crouching", Stance::Crouch, 0.0, Act::None),
                ("kneeling", Stance::Kneel, 0.0, Act::None), ("dancing", Stance::Stand, 0.0, Act::Dance), ("sitting", Stance::Sit, 0.0, Act::None),
            ] {
                let mut a = Animator::new(s.clone(), Style::default(), true, 1);
                let mut d = drive(&g);
                (d.stance, d.act, d.vel) = (stance, act, Vec3::new(0.0, 0.0, -speed));
                let (mut out, mut all) = (0, 0);
                for f in 0..190 {
                    d.pos += d.vel / 60.0;
                    a.update(1.0 / 60.0, &d);
                    if f < 90 || f % 23 != 0 {
                        continue;
                    }
                    let bones: Vec<Affine3A> = (0..crate::body::skeleton::NB).map(|i| a.frames.skin(&a.rest, i)).collect();
                    let pose = |v: usize, p: Vec3, by: &dyn Fn(&Affine3A, Vec3) -> Vec3| (0..4).map(|k| by(&bones[body.bone[v][k] as usize], p) * body.wgt[v][k]).sum::<Vec3>();
                    let at: Vec<Vec3> = (0..body.pos.len()).map(|v| pose(v, Vec3::from(body.pos[v]) * 32.0, &|m, p| m.transform_point3(p))).collect();
                    let tri: Vec<([Vec3; 3], Vec3, f32)> = body.idx.chunks(3).map(|t| {
                        let q = [0, 1, 2].map(|i| at[t[i] as usize]);
                        let mid = (q[0] + q[1] + q[2]) / 3.0;
                        (q, mid, q.iter().map(|x| x.distance(mid)).fold(0.0, f32::max))
                    }).collect();
                    for &v in &hidden {
                        let n = pose(v, Vec3::from(body.nrm[v]), &|m, p| m.transform_vector3(p)).normalize_or(Vec3::Y);
                        let inner = n.dot(a.frames.rot(B::Pelvis) * Vec3::X) * body.pos[v][0].signum() < -0.4;
                        // (and a long coat is worn open: what they have on under it may be seen from in front)
                        let gap = worn.contains(&"longcoat") && !worn.contains(&"pleated") && body.nrm[v][2] < -0.5;
                        // from below one may look up a skirt, and what is sat on is pressed flat
                        // (and whoever goes down on their haunches has their knees out in front of them, whatever they are wearing: there it is what is higher up that matters)
                        let knees = stance == Stance::Crouch && body.pos[v][1] * 32.0 < s.torso(20.0).y - 0.35 * (s.hip - s.knee);
                        if n.y < -0.15 || inner || gap || knees || stance == Stance::Sit && at[v].y < 0.45 * 32.0 + 3.4 {
                            continue;
                        }
                        // looking out from the skin: is there anything in the way?
                        let o = at[v] - n * 0.35;
                        let covered = tri.iter().any(|(q, mid, r)| {
                            let along = (*mid - o).dot(n);
                            if along < -r || along > 14.0 || (*mid - o - n * along).length_squared() > r * r {
                                return false;
                            }
                            let (e1, e2) = (q[1] - q[0], q[2] - q[0]);
                            let h = n.cross(e2);
                            let det = e1.dot(h);
                            if det.abs() < 1e-5 {
                                return false;
                            }
                            let w = o - q[0];
                            let u = w.dot(h) / det;
                            let c = w.cross(e1);
                            let t = n.dot(c) / det;
                            // (its own surface is 0.35 away)
                            (0.0..=1.0).contains(&u) && t >= 0.0 && u + t <= 1.0 && e2.dot(c) / det > 0.45
                        });
                        out += !covered as i32;
                        all += 1;
                    }
                }
                let part = out as f32 / all as f32 * 100.0;
                eprintln!("{worn:?} {what}: {part:.2}% shows through, of {all}");
                if part > if stance == Stance::Crouch { 4.5 } else { 2.5 } {
                    bad.push(format!("{worn:?} {what}: {part:.1}% of what it hides shows through"));
                }
            }
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }
}
