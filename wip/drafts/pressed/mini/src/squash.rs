//! What becomes of somebody between platens, jaws, rolls and fire: their own shape, their own paint, somewhere else.
//!
//! Nothing is swapped for anything. Every corner of the real body is asked where it goes ([`Press::at`]), and goes there; so whatever they had on,
//! whatever was missing, is there in the cube, and if the head is in it, so is the face, and it goes on looking about. The game does the same on the
//! card while the platens close (`godot/shaders/pressed.gdshaderinc` is [`Press::shape`] once more, line by line, and a test holds the two together),
//! and once here when they have shut (`bale.rs`).
//!
//! It keeps the order in which things lie over one another: what was further out than something else still is, to the last. So no layer of somebody
//! ever comes through the one above it, however flat they are.

use crate::body::{Body, Build, Crush, J, NJ};
use glam::{Affine3A, Quat, Vec3, Vec4};

/// How much of the thickness of what is in there a wall packs that has come so far: 1.2 times its way. The rest has not noticed yet.
pub const NEAR: f32 = 1.2;
/// What is pressed from one side gives way to the others, by at most so much.
pub const BULGE: f32 = 0.18;
/// A wall that will stand farther off than this in the end is none, metres.
pub const OPEN: f32 = 5.0;
/// Driven into the corners, everything lies within so much of the walls, metres; and what is in the middle of it all, nobody sees.
pub const SKIN: f32 = 0.030;
/// A wall that stands off so many times as far as they reach is touched all the same when the others drive them; one further off is not there.
pub const REACH: f32 = 1.7;
/// As deep as the waves are that whatever is squeezed lies in, metres.
pub const WAVE: f32 = 0.014;
/// Of what has run, so much of its height is left, and never more than so many metres; and it is as much broader.
pub const RUNS: f32 = 0.16;
pub const DEEP: f32 = 0.12;
pub const SPREADS: f32 = 0.85;
/// So much over the line at which they run they are soft already, metres, and sag.
pub const SAGS: f32 = 0.16;

/// How large somebody is who has been folded up in a chamber, how far its walls will have come in the end, and how what there is of them is spread
/// over it: measured before it begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Far {
    /// half as large as they are when nothing has pressed them yet, from the middle of the chamber
    pub half: Vec3,
    /// half the way between the walls when they have shut
    pub shut: Vec3,
    /// what stands out alone gives way first: where the places from one wall to the other, `KNOTS` of them, have gone when nothing does any more
    pub even: Even,
}
/// So many places from wall to wall, for each of the three ways.
pub const KNOTS: usize = 8;
pub type Even = [[f32; KNOTS]; 3];
/// Nothing stands out: everything is where it is.
pub const EVEN: Even = { let r = [-1.0, -5.0 / 7.0, -3.0 / 7.0, -1.0 / 7.0, 1.0 / 7.0, 3.0 / 7.0, 5.0 / 7.0, 1.0]; [r, r, r] };

impl Default for Far {
    fn default() -> Far {
        Far { half: Vec3::splat(9.0), shut: Vec3::splat(9.0), even: EVEN }
    }
}
impl Far {
    /// Of so many corners, from the middle of the chamber.
    pub fn of(p: impl IntoIterator<Item = Vec3>) -> Far {
        Far::weighed(p.into_iter().map(|p| (p, 1.0)))
    }
    /// Of so many places, each with so much of them at it.
    pub fn weighed(p: impl IntoIterator<Item = (Vec3, f32)>) -> Far {
        let p: Vec<(Vec3, f32)> = p.into_iter().collect();
        let half = p.iter().fold(Vec3::ZERO, |m, p| m.max(p.0.abs()));
        if half == Vec3::ZERO { return Far::default(); }
        let half = half.max(Vec3::splat(0.01)) * 1.01;
        // how much of it lies between each two places: where there is hardly anything it gives way until there is, but never to nothing
        let mut even = EVEN;
        for (i, k) in even.iter_mut().enumerate() {
            let mut n = [0.0f32; KNOTS - 1];
            for (q, w) in &p { n[(((q[i] / half[i]) * 0.5 + 0.5) * (KNOTS - 1) as f32).clamp(0.0, KNOTS as f32 - 1.001) as usize] += w; }
            let all = n.iter().sum::<f32>().max(1e-9) / (KNOTS - 1) as f32;
            let n = n.map(|v| (v / all / 0.55).clamp(0.10, 1.0) * 2.0 / (KNOTS - 1) as f32);
            let mut at = -0.5 * n.iter().sum::<f32>();
            k[0] = at;
            for (k, n) in k[1..].iter_mut().zip(n) { at += n; *k = at; }
        }
        Far { half, even, ..Far::default() }
    }
    /// The same, shut so far in the end.
    pub fn into(self, shut: Vec3) -> Far {
        Far { shut, ..self }
    }
}

/// Walls that come nearer, jaws that draw something down, heat that climbs.
#[derive(Clone, Debug, PartialEq)]
pub struct Press {
    /// the middle of the chamber, and which way it stands
    pub room: Affine3A,
    /// what was put in
    pub far: Far,
    /// half the way between the walls now
    pub now: Vec3,
    /// how far what is inside has been driven into the corners, 0..1: the last of the stroke
    pub fill: f32,
    pub seed: u64,
    /// jaws and rolls: down to this height of the chamber they stand open, so many metres wider for every metre up
    pub nip: Option<(f32, f32)>,
    /// how hot, 0..1, and up to which height of the chamber it has run
    pub heat: f32,
    pub line: f32,
}
impl Default for Press {
    fn default() -> Press {
        Press { room: Affine3A::IDENTITY, far: Far::default(), now: Vec3::splat(9.0), fill: 0.0, seed: 0, nip: None, heat: 0.0, line: -9.0 }
    }
}

impl Press {
    /// As a machine's score has it just now (`Held::crush`), for whoever has been measured before it began.
    pub fn of(c: &Crush, seed: u64, far: Option<Far>) -> Press {
        // (walls that have not come to them yet do nothing; and whoever goes between jaws has not been folded up or laid flat for it, so there is only what the machine says)
        let far = far.filter(|_| c.nip.is_none() || c.through && c.torn <= 0.0).unwrap_or(Far { half: c.from, ..Far::default() });
        Press { room: c.room, far, now: c.now, fill: c.fill, seed, nip: c.nip, heat: c.heat, line: c.line }
    }
    /// Somebody who has been folded up in there, as so many corners: how large they are. `c` is the chamber as it will be when the walls have shut.
    pub fn measure(c: &Crush, corners: &[Vec3]) -> Far {
        let back = c.room.inverse();
        Far::of(corners.iter().map(|p| back.transform_point3(*p))).into(c.now)
    }
    /// The walls standing so on whoever has been measured, in the chamber's own directions.
    pub fn on(far: &Far, now: Vec3, fill: f32, seed: u64) -> Press {
        Press { far: *far, now, fill, seed, ..Press::default() }
    }
    /// Shut for good.
    pub fn shut(far: &Far, seed: u64) -> Press {
        Press::on(far, far.shut, 1.0, seed)
    }
    /// The three waves that whatever is squeezed lies in: which way each goes and how fast (radians to the metre), and where it begins.
    pub fn waves(&self) -> [Vec4; 3] {
        let h = |i: u64| (crate::dice::mix(self.seed ^ i.wrapping_mul(77)) >> 40) as f32 / 16_777_216.0;
        [1u64, 2, 3].map(|i| {
            let d = Vec3::new(h(i) - 0.5, h(i + 9) - 0.5, h(i + 18) - 0.5).normalize_or(Vec3::X) * (28.0 + 22.0 * h(i + 27));
            d.extend(h(i + 36) * std::f32::consts::TAU)
        })
    }

    /// Where a corner of theirs has got to.
    pub fn at(&self, p: Vec3) -> Vec3 {
        let q = self.room.inverse().transform_point3(p);
        self.room.transform_point3(self.inside(q))
    }
    /// The same in the chamber's own directions.
    pub fn inside(&self, p: Vec3) -> Vec3 {
        self.runs(self.shape(p, self.now, self.fill))
    }
    /// Where it will be when the walls have shut for good: what is painted on it goes by that, all the while.
    pub fn finally(&self, p: Vec3) -> Vec3 {
        self.shape(p, self.far.shut, 1.0)
    }

    /// Between two walls that have come so near: what is near them is packed, what is further in has not noticed yet.
    fn packs(p: f32, e: f32, h: f32) -> f32 {
        let a = p.abs();
        let b = (e - (e - h) * NEAR).max(0.0);
        let to = if h >= e || a <= b { a } else { b + (a - b) * (h - b) / (e - b) };
        to.min(h) * p.signum()
    }
    /// What stands out alone gives way before anything else does: how much of its way the wall has come decides how far.
    fn evens(&self, p: Vec3, done: Vec3) -> Vec3 {
        let q = Vec3::from_array([0, 1, 2].map(|i| {
            let x = ((p[i] / self.far.half[i] * 0.5 + 0.5) * (KNOTS - 1) as f32).clamp(0.0, KNOTS as f32 - 1.001);
            let k = x.floor() as usize;
            (self.far.even[i][k] + (self.far.even[i][k + 1] - self.far.even[i][k]) * (x - k as f32)) * self.far.half[i]
        }));
        p + (q - p) * done
    }
    /// Between the walls standing so.
    pub fn shape(&self, p: Vec3, now: Vec3, fill: f32) -> Vec3 {
        // how the walls are to it: jaws stand open above the place where they are nearest
        let h = match self.nip { Some((at, slope)) => now + Vec3::new(1.0, 0.0, 1.0) * (slope * (p.y - at).max(0.0)), None => now };
        let half = self.far.half;
        let done = ((half - h) / (half - self.far.shut).max(Vec3::splat(1e-3))).clamp(Vec3::ZERO, Vec3::ONE);
        let p = self.evens(p, done);
        let last = Vec3::new(self.far.even[0][KNOTS - 1], self.far.even[1][KNOTS - 1], self.far.even[2][KNOTS - 1]);
        let from = half * (Vec3::ONE + (last - 1.0) * done);
        // what is pressed from the other sides gives way to each
        let t = (Vec3::ONE - h / from).max(Vec3::ZERO);
        // (but nobody gets longer between rolls or under a hammer: they would be flat somewhere else than where those are)
        let k = Vec3::ONE + Vec3::new(t.y.max(t.z), if self.far.shut.y > OPEN { 0.0 } else { t.x.max(t.z) }, t.x.max(t.y)) * BULGE;
        let e = from * k;
        let packed = |p: Vec3| Vec3::new(Self::packs(p.x * k.x, e.x, h.x), Self::packs(p.y * k.y, e.y, h.y), Self::packs(p.z * k.z, e.z, h.z));
        let mut q = packed(p);
        // what has been pushed lies in waves, before anything is flat (but not what looks out in front, or whoever it is could not be known again)
        let hard = (((p * k - q).abs().max_element() - 0.004) * 8.0).clamp(0.0, 1.0) * ((from.z - p.z.abs()) * 8.0).clamp(0.12, 1.0);
        let w = self.waves().map(|w| (p.dot(w.truncate()) + w.w).sin());
        q = packed(p + Vec3::from_array(w) * (WAVE * hard));
        // driven into the corners: walls that were nearly touched are reached; what is outermost is at the wall in the end, and everything else close
        // under it, in the order in which it lay
        let near = h / e;
        let on = Vec3::from_array([near.x, near.y, near.z].map(|n| (n < REACH) as u8 as f32));
        q = (q * (Vec3::ONE + (near.max(Vec3::ONE) - 1.0) * on * fill)).clamp(-h, h);
        let m = ((q / h).abs() * on).max_element().max(1e-3);
        let thin = (SKIN / (h * on).max_element().max(1e-3)).min(0.8);
        q * (Vec3::ONE + on * (((1.0 - (1.0 - m) * thin) / m - 1.0) * fill))
    }
    /// How high something stands that has run and was so high.
    fn pool(y: f32) -> f32 {
        DEEP * (1.0 - (-y * RUNS / DEEP).exp())
    }
    /// What heat does with it: below the line it has run together on the floor, and what is above goes down with it, and sags before it does.
    fn runs(&self, q: Vec3) -> Vec3 {
        let floor = -self.now.y;
        if self.line <= floor { return q; }
        let w = self.waves();
        let drop = (q.x * w[0].x + q.z * w[0].z + w[0].w).sin() * (q.x * w[1].z - q.z * w[1].x + w[1].w).sin();
        let over = q.y - self.line;
        let gone = self.line - floor - Self::pool(self.line - floor);
        // how soft it is: not at all so far over the line, and quite below it
        let soft = (1.0 - over / SAGS).clamp(0.0, 1.0);
        let y = if over < 0.0 { floor + Self::pool(q.y - floor) * (1.0 + 0.35 * drop) } else { q.y - gone };
        let y = y - 0.18 * soft * (1.0 - soft) * drop.max(0.0) * (gone * 8.0).min(1.0);
        let run = (-over * 5.0).clamp(0.0, 1.0);
        let wide = 1.0 + SPREADS * run * (0.75 + 0.25 * drop) + 0.10 * soft * (1.0 - run);
        Vec3::new((q.x * wide).clamp(-self.now.x, self.now.x), y.max(floor), (q.z * wide).clamp(-self.now.z, self.now.z))
    }
}

/// Folded up as small as somebody goes: knees to the chest, arms before the shins, and the face looking out over them.
pub fn folded(b: &Build, has: u8, seat: Affine3A) -> Body {
    let mut out = Body { at: [Affine3A::IDENTITY; NJ], has, tall: b.tall };
    let bow = |deg: f32| Quat::from_rotation_x(-deg.to_radians());
    let rx = |deg: f32| Quat::from_rotation_x(deg.to_radians());
    let on = |p: Affine3A, d: Vec3, q: Quat| p * Affine3A::from_rotation_translation(q, d);
    let hips = seat * Affine3A::from_quat(bow(-6.0));
    out.at[J::Seat as usize] = hips;
    let chest = on(hips, bow(60.0) * b.from(J::Seat, J::Chest), bow(120.0));
    out.at[J::Chest as usize] = chest;
    let neck = on(chest, b.from(J::Chest, J::Neck), bow(-59.0));
    out.at[J::Neck as usize] = neck;
    let head = on(neck, Vec3::ZERO, bow(-56.0));
    out.at[J::Head as usize] = on(head, b.from(J::Neck, J::Head), Quat::IDENTITY);
    out.at[J::Face as usize] = on(head, b.from(J::Neck, J::Face), Quat::IDENTITY);
    for (s, sh, el, wr, ha) in [(-1.0f32, J::ShoulderL, J::ElbowL, J::WristL, J::HandL), (1.0, J::ShoulderR, J::ElbowR, J::WristR, J::HandR)] {
        let u = on(chest, b.from(J::Chest, sh), Quat::from_rotation_z((s * 28.0).to_radians()) * rx(97.0));
        let f = on(u, b.from(sh, el), Quat::from_rotation_y((s * 60.0).to_radians()) * rx(150.0));
        out.at[sh as usize] = u;
        out.at[el as usize] = f;
        out.at[wr as usize] = on(f, b.from(el, wr), Quat::IDENTITY);
        out.at[ha as usize] = on(f, b.from(el, ha), Quat::IDENTITY);
    }
    for (s, hi, kn, an) in [(-1.0f32, J::HipL, J::KneeL, J::AnkleL), (1.0, J::HipR, J::KneeR, J::AnkleR)] {
        let t = on(hips, b.from(J::Seat, hi), Quat::from_rotation_z((s * 4.0).to_radians()) * rx(135.0));
        let k = on(t, b.from(hi, kn), rx(-155.0));
        out.at[hi as usize] = t;
        out.at[kn as usize] = k;
        out.at[an as usize] = on(k, b.from(kn, an), rx(26.0));
    }
    out
}
/// Smoothed out, as somebody lies who is to go between rolls or under a hammer: straight, the arms and legs a little apart, the feet drawn down.
pub fn laid_out(b: &Build, has: u8, seat: Affine3A) -> Body {
    let mut out = Body { at: [Affine3A::IDENTITY; NJ], has, tall: b.tall };
    let on = |p: Affine3A, d: Vec3, q: Quat| p * Affine3A::from_rotation_translation(q, d);
    let turn = |deg: f32| Quat::from_rotation_z(deg.to_radians());
    out.at[J::Seat as usize] = seat;
    let chest = on(seat, b.from(J::Seat, J::Chest), Quat::IDENTITY);
    let neck = on(chest, b.from(J::Chest, J::Neck), Quat::IDENTITY);
    (out.at[J::Chest as usize], out.at[J::Neck as usize]) = (chest, neck);
    out.at[J::Head as usize] = on(neck, b.from(J::Neck, J::Head), Quat::IDENTITY);
    out.at[J::Face as usize] = on(neck, b.from(J::Neck, J::Face), Quat::IDENTITY);
    for (s, sh, el, wr, ha) in [(-1.0f32, J::ShoulderL, J::ElbowL, J::WristL, J::HandL), (1.0, J::ShoulderR, J::ElbowR, J::WristR, J::HandR)] {
        let u = on(chest, b.from(J::Chest, sh), turn(s * 36.0));
        let f = on(u, b.from(sh, el), turn(s * -10.0));
        (out.at[sh as usize], out.at[el as usize]) = (u, f);
        out.at[wr as usize] = on(f, b.from(el, wr), Quat::IDENTITY);
        out.at[ha as usize] = on(f, b.from(el, ha), Quat::IDENTITY);
    }
    for (s, hi, kn, an) in [(-1.0f32, J::HipL, J::KneeL, J::AnkleL), (1.0, J::HipR, J::KneeR, J::AnkleR)] {
        let t = on(seat, b.from(J::Seat, hi), turn(s * 13.0));
        let k = on(t, b.from(hi, kn), turn(s * -4.0));
        (out.at[hi as usize], out.at[kn as usize]) = (t, k);
        out.at[an as usize] = on(k, b.from(kn, an), Quat::from_rotation_x(-60f32.to_radians()));
    }
    out
}
/// Between two ways of lying there.
pub fn between(a: &Body, b: &Body, k: f32) -> Body {
    let mut out = a.clone();
    for i in 0..NJ {
        let ((_, qa, pa), (_, qb, pb)) = (a.at[i].to_scale_rotation_translation(), b.at[i].to_scale_rotation_translation());
        out.at[i] = Affine3A::from_rotation_translation(qa.slerp(qb, k), pa.lerp(pb, k));
    }
    out
}
/// How large a cube somebody makes who weighs so much, metres: one of three, as the moulds are. What goes into the smallest can be lifted by whoever is
/// strong. (There are those who would rattle in it: they are pressed as small as they go.)
pub fn cube(kilos: f32) -> f32 {
    if kilos < 36.0 { (((kilos / 290.0).cbrt() * 20.0).round() / 20.0).clamp(0.2, 0.5) } else if kilos < 110.0 { 0.5 } else if kilos < 480.0 { 0.75 } else { 1.0 }
}
/// The box round some corners: its middle, and half its size.
pub fn room(p: impl IntoIterator<Item = Vec3>) -> (Vec3, Vec3) {
    let (lo, hi) = crate::kit::boxed(p);
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::WHOLE;
    use crate::dice::Dice;

    fn far() -> Far {
        Far::of([Vec3::new(0.26, 0.33, 0.33), Vec3::new(-0.2, -0.3, -0.33), Vec3::ZERO, Vec3::new(0.1, 0.1, -0.2)]).into(Vec3::splat(0.25))
    }

    /// Whatever goes in is between the walls when they have shut, however far they have come and whatever it was; and what was further out than
    /// something else still is, however hard it has been driven.
    #[test]
    fn nothing_goes_through_the_walls_or_through_anything() {
        let mut d = Dice::new(5);
        for i in 0..400 {
            let half = Vec3::new(d.range(0.1, 1.0), d.range(0.1, 1.2), d.range(0.1, 1.0));
            let shut = Vec3::splat(d.range(0.1, 0.5)).min(half * 1.5);
            let f = Far::weighed((0..40).map(|_| (Vec3::new(d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0)) * half, d.range(0.0, 1.0)))).into(shut);
            let k = d.f();
            let p = Press { seed: i, ..Press::on(&f, f.half.lerp(shut, k), if d.chance(0.5) { d.f() } else { 0.0 }, i) };
            for _ in 0..60 {
                let q = p.inside(Vec3::new(d.range(-1.2, 1.2), d.range(-1.2, 1.2), d.range(-1.2, 1.2)) * f.half);
                assert!(q.is_finite() && (q.abs() - p.now).max_element() < 1e-4, "{i}: {q} between {}", p.now);
            }
        }
        // straight out from the middle, each thing over the last
        for fill in [0.0f32, 0.4, 1.0] {
            for way in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_Z] {
                let p = Press::on(&far(), Vec3::splat(0.25), fill, 3);
                let mut last = -1.0;
                for i in 0..130 {
                    let q = p.inside(way * i as f32 / 100.0 * 0.33).dot(way);
                    assert!(q >= last - 0.0035, "{fill} {way} {i}: {q} after {last}");
                    last = q.max(last);
                }
            }
        }
    }
    /// Whoever has been let into it and still stands there, much taller than they will be when they have been folded, is as they were: until a wall touches them, nothing does.
    #[test]
    fn whoever_stands_in_an_open_one_is_left_alone() {
        let p = Press::on(&far(), Vec3::new(1.0, 1.4, 1.0), 0.0, 3);
        for q in [Vec3::new(0.2, 1.38, 0.1), Vec3::new(-0.45, 0.6, -0.3), Vec3::new(0.1, -1.1, 0.2)] {
            assert!(p.inside(q).distance(q) < 1e-5, "{q} has gone to {}", p.inside(q));
        }
        // (and when the ram has come down on their head, that is under the ram, and their feet are where they were)
        let p = Press::on(&far(), Vec3::new(1.0, 1.0, 1.0), 0.0, 3);
        assert!((p.inside(Vec3::new(0.0, 1.3, 0.0)).y - 1.0).abs() < 1e-5 && p.inside(Vec3::new(0.1, -0.8, 0.1)).distance(Vec3::new(0.1, -0.8, 0.1)) < 1e-5);
    }
    /// Driven home, whatever was outermost is at the wall, on every side.
    #[test]
    fn it_fills_the_mould() {
        let f = far();
        let p = Press::shut(&f, 9);
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            assert!(p.inside(way * f.half).dot(way) > 0.244, "{way}: {}", p.inside(way * f.half));
        }
        assert!(p.inside(Vec3::splat(0.33)).min_element() > 0.22, "the corner of it is {}", p.inside(Vec3::splat(0.33)));
    }
    /// Rolls: above the nip somebody is as they were, below it they are as flat as the gap, and there is no step between the two.
    #[test]
    fn rolls_draw_somebody_flat() {
        let f = Far::of([Vec3::new(0.3, 0.8, 0.2), Vec3::new(-0.3, -0.8, -0.2)]).into(Vec3::new(9.0, 9.0, 0.0125));
        let p = Press { nip: Some((0.0, 1.0)), ..Press::on(&f, Vec3::new(9.0, 9.0, 0.0125), 0.0, 2) };
        let (up, low) = (p.inside(Vec3::new(0.1, 0.6, 0.18)), p.inside(Vec3::new(0.1, -0.4, 0.18)));
        assert!((up - Vec3::new(0.1, 0.6, 0.18)).length() < 1e-4 && low.z.abs() < 0.0126, "{up} {low}");
        assert!([0.6, 0.1, 0.0, -0.4, -0.8].iter().all(|y| (p.inside(Vec3::new(0.2, *y, 0.1)).y - y).abs() < 0.02), "they are flat where the rolls are, and nowhere else");
        let mut last = p.inside(Vec3::new(0.1, 0.6, 0.18));
        for i in 0..200 {
            let q = p.inside(Vec3::new(0.1, 0.6 - i as f32 * 0.005, 0.18));
            assert!(q.distance(last) < 0.03, "{i}: from {last} to {q}");
            last = q;
        }
    }
    /// The line climbs: below it they lie on the floor, and the crown comes down with every hand's breadth; nobody grows, and nothing goes through the floor.
    #[test]
    fn whoever_melts_goes_down() {
        let f = Far::of([Vec3::new(0.3, 0.8, 0.2), Vec3::new(-0.3, -0.8, -0.2)]).into(Vec3::splat(1.2));
        let mut last = 9.0;
        for i in 0..40 {
            let p = Press { line: -0.8 + 1.6 * i as f32 / 40.0, heat: 1.0, ..Press::on(&f, Vec3::new(1.2, 0.8, 1.2), 0.0, 4) };
            let crown = p.inside(Vec3::new(0.0, 0.8, 0.0)).y;
            assert!(crown <= last + 1e-4, "{i}: {crown} after {last}");
            last = crown;
            for k in 0..60 {
                let q = p.inside(Vec3::new(0.2 * (k as f32).sin(), -0.8 + 1.6 * k as f32 / 60.0, 0.2 * (k as f32 * 1.7).cos()));
                assert!(q.y >= -0.8001 && q.y < 0.86 && q.x.abs() < 0.5, "{q}");
            }
        }
        assert!(last < -0.4);
    }
    /// Smoothed out, they are as long as they are and hardly thicker than a foot is long.
    #[test]
    fn they_lie_flat() {
        let b = laid_out(&Build::of(1.65), WHOLE, Affine3A::IDENTITY);
        let (_, h) = room(J::ALL.iter().map(|j| b.pos(*j)));
        assert!(h.y > 0.66 && h.z < 0.09 && h.x > 0.3, "{h}");
    }
    /// Folded, they fit into something the size of a tea chest.
    #[test]
    fn they_fold_up_small() {
        let b = folded(&Build::of(1.65), WHOLE, Affine3A::IDENTITY);
        let (_, h) = room(J::ALL.iter().map(|j| b.pos(*j)));
        assert!(h.max_element() < 0.36, "{h}");
    }
}
