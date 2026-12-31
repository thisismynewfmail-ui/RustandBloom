//! How somebody who was born gets a hand to what is not within reach: that shoulder goes forward and the trunk turns after it; they bend at the hips, and their seat goes back as their head goes
//! forward, so that they stay over their feet; and when even that is not enough they lean over whatever is in front of them. For what is low they go down at the knees as well, and for what is over
//! their heads up on their toes. As little of it as will do, and all of it worked out at once: nobody sways about until they have it.
//!
//! What is too far off to be had that way is not bent for at all. One holds out a hand to it.

use super::*;

/// How much of a bow is made at the hips, and how much at each of the two joints in the back.
pub(super) const HIPS: f32 = 0.44;
pub(super) const BACK: f32 = 0.28;
/// The farthest anybody bows, degrees, and the farthest they go down at the knees for a thing, in thicknesses of themselves.
const FAR: f32 = 62.0;
const DEEP: f32 = 17.0;
/// How far the trunk turns to put one shoulder forward, and how far that shoulder goes by itself, degrees.
pub(super) const TURN: f32 = 22.0;
pub(super) const PUT: f32 = 18.0;
/// How far up the toes take one, for each of what is asked of them (`Affect::toes`), and how much can be asked.
const LIFT: f32 = 0.8;
const TIPTOE: f32 = 1.9;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Stoop {
    /// degrees, forward
    pub bow: f32,
    /// texels, down
    pub squat: f32,
    /// as `Affect::toes`
    pub toes: f32,
    /// how far each shoulder is put forward, 0..1: left, right
    pub out: [f32; 2],
}
impl Stoop {
    /// Both hands have to get there.
    pub fn and(self, o: Stoop) -> Stoop {
        Stoop { bow: self.bow.max(o.bow), squat: self.squat.max(o.squat), toes: self.toes.max(o.toes), out: [self.out[0].max(o.out[0]), self.out[1].max(o.out[1])] }
    }
}

/// What somebody was after when it was worked out, and where their hips were: as long as neither has gone anywhere, it is what it was.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sought {
    at: Vec3,
    from: Vec3,
    tilt: f32,
    alone: bool,
    pub so: Option<Stoop>,
}

/// How far forward something leans that ought to stand up straight, radians; and how far round to its left it has turned.
fn leans(q: Quat) -> f32 {
    let up = q * Vec3::Y;
    (-up.z).atan2(up.y)
}
fn turned(q: Quat) -> f32 {
    let x = q * Vec3::X;
    (-x.z).atan2(x.x)
}

/// How far up the shoulder comes by itself, texels, when the toes take them so far up; and what that is, degrees, for so much of being on one's toes.
fn shrugs(up: f32, k: f32) -> f32 {
    (up / (TIPTOE * LIFT * k)).clamp(0.0, 1.0) * 1.5 * k
}
pub(super) fn shrug(toes: f32) -> f32 {
    (toes / TIPTOE).clamp(0.0, 1.0) * 17.0
}

impl Animator {
    /// How far back the seat goes for so many degrees, texels; and forward again, when they lean over a thing as far as they can.
    pub(super) fn seat_back(&self, bow: f32) -> f32 {
        let over = ease((bow - 26.0) / (FAR - 26.0));
        (self.rest.at(B::Head).y - self.rest.at(B::Pelvis).y) * 0.30 * deg(bow).sin() * (1.0 - over) - 4.4 * self.shape.s * over
    }

    /// How far they have to bend to get the hand of one side to `p`, in the space of the body. `most` of a bow, and may they go down at the knees, or up on their toes?
    pub(super) fn stoops(&mut self, fr: &Frames, i: usize, p: Vec3, most: f32, legs: bool) -> Stoop {
        let k = self.shape.s;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let [_, ua, fa, ha, ..] = B::arm(side);
        let r = |b: B| self.rest.at(b);
        let reach = ((r(fa) - r(ua)).length() + (r(ha) - r(fa)).length() + self.hand_len(side > 0.0) * 0.42) * 0.965;
        // (with both hands after it neither shoulder goes ahead of the other)
        let alone = self.sought[1 - i].so.is_none();
        // where the hips would be, and how each of them would lean, if they did none of this
        let (bow, down, tip) = (self.bow.x, self.squat.x, self.tip.x);
        let sat = self.sit.x.clamp(0.0, 1.0);
        let from = fr.pos(B::Pelvis) + Vec3::new(0.0, (down - tip * LIFT * k) * (1.0 - sat), -self.seat_back(bow) * (1.0 - sat));
        let base = [leans(fr.rot(B::Pelvis)) - deg(bow * HIPS), leans(fr.rot(B::Spine)) - deg(bow * (HIPS + BACK)), leans(fr.rot(B::Chest)) - deg(bow)];
        let was = self.sought[i];
        if let Some(q) = was.so.filter(|_| was.alone == alone && was.at.distance_squared(p) < 0.12 && was.from.distance_squared(from) < 0.5 && (was.tilt - base[2]).abs() < 0.06) {
            return q;
        }
        let yaw = turned(fr.rot(B::Chest)) - deg(TURN * (self.put[1].x - self.put[0].x));
        let bones = [r(B::Spine) - r(B::Pelvis), r(B::Chest) - r(B::Spine), r(ua) - r(B::Chest)];
        // the shoulder goes first, and then the back after it
        let put = |u: f32| ease(u / 0.35);
        let bows = |u: f32| most * ((u - 0.12) / 0.88).max(0.0);
        // (how much too far it is, with so much of all that, 0..1, and so much higher or lower. A shoulder that goes up on its toes goes up a little by itself)
        let short = |u: f32, up: f32| {
            let bow = bows(u);
            let mut s = from + Vec3::new(0.0, up + shrugs(up, k), self.seat_back(bow) * (1.0 - sat));
            let yaw = yaw + deg(side * put(u) * (TURN * alone as i32 as f32 + PUT * 0.8));
            for ((b, was), share) in bones.iter().zip(base).zip([HIPS, HIPS + BACK, 1.0]) {
                let (sn, cs) = (was + deg(bow * share)).sin_cos();
                let (y, z) = (b.y * cs + b.z * sn, b.z * cs - b.y * sn);
                let (sy, cy) = yaw.sin_cos();
                s += Vec3::new(b.x * cy + z * sy, y, z * cy - b.x * sy);
            }
            (s - p).length() - reach
        };
        // as little as will do it: or, if nothing does, whatever comes nearest
        let least = |up: f32| -> (f32, f32) {
            if short(0.0, up) <= 0.0 { return (0.0, 0.0); }
            let (mut a, mut b) = (0.0f32, 1.0f32);
            for _ in 0..12 {
                let (x, y) = (a + (b - a) * 0.382, a + (b - a) * 0.618);
                if short(x, up) < short(y, up) { b = y } else { a = x }
            }
            let best = (a + b) * 0.5;
            let miss = short(best, up);
            if miss > 0.0 { return (best, miss); }
            let (mut a, mut b) = (0.0f32, best);
            for _ in 0..9 {
                let m = (a + b) * 0.5;
                if short(m, up) > 0.0 { a = m } else { b = m }
            }
            (b, 0.0)
        };
        let up = from.y + (r(ua) - r(B::Pelvis)).y;
        let (mut u, mut squat, mut toes, mut miss) = (0.0f32, 0.0f32, 0.0f32, short(0.0, 0.0).max(0.0));
        if miss > 0.0 {
            if legs && p.y > up + reach * 0.30 {
                // up on their toes, and only then over whatever is in the way
                let (mut a, mut b) = (0.0f32, TIPTOE * LIFT * k);
                for _ in 0..8 {
                    let m = (a + b) * 0.5;
                    if short(0.0, m) > 0.0 { a = m } else { b = m }
                }
                toes = b / (LIFT * k);
                (u, miss) = least(b);
            } else if legs && p.y < up - reach * 0.55 {
                // the back and the knees share it: whatever costs them least between the two
                let cost = |q: f32| { let (u, miss) = least(-q); u * u + 0.55 * (q / (DEEP * k)).powi(2) + miss / k * 2.0 };
                let (mut a, mut b) = (0.0f32, DEEP * k);
                for _ in 0..9 {
                    let (x, y) = (a + (b - a) * 0.382, a + (b - a) * 0.618);
                    if cost(x) < cost(y) { b = y } else { a = x }
                }
                squat = (a + b) * 0.5;
                (u, miss) = least(-squat);
            } else {
                (u, miss) = least(0.0);
            }
        }
        // (nobody bows to what they will not get anyway)
        let worth = 1.0 - ease((miss / k - 3.5) / 9.0);
        let mut out = Stoop { bow: bows(u) * worth, squat: squat * worth, toes: toes * worth, out: [0.0; 2] };
        out.out[i] = put(u) * worth;
        self.sought[i] = Sought { at: p, from, tilt: base[2], alone, so: Some(out) };
        out
    }
    /// As far as anybody bows who stands, sits, or is bent double already; and are their knees and toes free for it?
    pub(super) fn bows(&self, st: Stance) -> (f32, bool) {
        match st {
            Stance::Stand if self.crouch.x < 0.3 => (FAR, true),
            Stance::Kneel => (92.0, false),
            Stance::Sit => (50.0, false),
            Stance::Floor => (34.0, false),
            Stance::Crouch => (30.0, false),
            _ => (0.0, false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::shape::Condition;
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    fn somebody(seed: u64, male: bool, age: f32) -> Animator {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(seed)));
        Animator::new(Shape::new(&p, &Condition::natural(&p, age)), Style::default(), true, 1)
    }
    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, Vec3::Y)
    }
    fn after(a: &mut Animator, st: Stance, tgt: Vec3) -> f32 {
        let d = Drive { act: Act::HoldHands, tgt: Some(tgt), stance: st, seat: 0.45, ..Drive::still(&flat) };
        for _ in 0..150 { a.update(1.0 / 60.0, &d); }
        (Vec3::from(a.grip(true).translation) / 32.0 - tgt).length()
    }

    /// Whatever people do with their hands in a day: a counter, a table, a shelf over their heads, somebody on the ground, something they dropped. They get there, and stay over their feet.
    #[test]
    fn they_get_their_hands_on_it() {
        for (seed, male) in [(3u64, false), (4, true), (7, false), (9, true), (12, false), (15, true)] {
            for (what, st, at) in [
                ("a counter", Stance::Stand, Vec3::new(0.1, 0.95, -0.55)), ("a table", Stance::Stand, Vec3::new(0.1, 0.75, -0.55)), ("a stove", Stance::Stand, Vec3::new(0.0, 1.0, -0.62)), ("a low shelf", Stance::Stand, Vec3::new(0.1, 0.35, -0.45)),
                ("the ground", Stance::Stand, Vec3::new(0.1, 0.06, -0.38)), ("a high shelf", Stance::Stand, Vec3::new(0.15, 1.48, -0.30)), ("a plate, sitting", Stance::Sit, Vec3::new(0.1, 0.78, -0.45)), ("the ground, kneeling", Stance::Kneel, Vec3::new(0.1, 0.12, -0.42)),
            ] {
                let mut a = somebody(seed, male, 27.0);
                let miss = after(&mut a, st, at);
                assert!(miss < 0.07, "{what}: number {seed} is {miss:.2} m short of it, bowed {:.0} degrees and {:.1} texels down", a.bow.x, a.squat.x);
                if st == Stance::Stand {
                    // (their middle is over their feet: the weight of the trunk, the head and the hips, roughly)
                    let mid = (a.frames.pos(B::Pelvis).z * 1.2 + a.frames.pos(B::Chest).z + a.frames.pos(B::Head).z * 0.6) / 2.8;
                    assert!((-9.0..5.0).contains(&mid), "{what}: number {seed} would fall over: {mid:.1}");
                }
            }
        }
    }
    /// For what is near nobody bends, and for what is out of all reach nobody does either.
    #[test]
    fn no_more_than_it_takes() {
        let mut a = somebody(3, false, 27.0);
        after(&mut a, Stance::Stand, Vec3::new(0.15, 0.95, -0.25));
        assert!(a.bow.x < 1.0 && a.squat.x < 0.2, "{} and {}", a.bow.x, a.squat.x);
        after(&mut a, Stance::Stand, Vec3::new(0.0, 1.2, -4.0));
        assert!(a.bow.x < 3.0, "{} degrees for something four metres off", a.bow.x);
        after(&mut a, Stance::Stand, Vec3::new(0.15, 1.52, -0.25));
        assert!(a.tip.x > 0.5 && a.bow.x < 14.0, "up, and not down: {} on the toes, {} degrees", a.tip.x, a.bow.x);
        after(&mut a, Stance::Stand, Vec3::new(0.15, 0.1, -0.3));
        assert!(a.squat.x > 3.0, "at the knees as well: {}", a.squat.x);
    }
}
