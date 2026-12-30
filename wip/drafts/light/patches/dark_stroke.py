P=[
("""#[derive(Default)]
pub struct Walls {""","""/// Without current the bells over the hall die one after another, from the street to the fires, one in every bar: so many metres a beat. And when it comes back they come up again the other way round, three times as fast.
const DARK: f32 = 2.0;
/// Where the first of them hangs, and the last, metres from the street.
const HALL: [f32; 2] = [26.0, 100.0];

#[derive(Default)]
pub struct Walls {"""),
("""    /// seconds since the last knock
    since: f32,""","""    /// seconds since the last knock
    since: f32,
    /// how far the dark has come down the hall, metres from the street (nought: there is none); and from the world into the room of the house
    front: f32,
    back: Affine3A,"""),
("""        if self.since > 2.4 || !self.feet.iter().any(|p| p.distance_squared(at) < 90.0) { return 1.0; }""","""        let mains = if self.front > 0.0 {
            let q = self.back.transform_point3(at);
            // (of two that hang side by side the right one a bar later; and each stumbles once before it is out)
            let left = q.z + if q.x < 46.0 { 2.0 * DARK } else { 0.0 } - self.front;
            if left < 0.0 { 0.0 } else if left < 0.5 { 0.25 } else if left < 0.8 { 0.9 } else if left < 1.0 { 0.4 } else { 1.0 }
        } else { 1.0 };
        if self.since > 2.4 || !self.feet.iter().any(|p| p.distance_squared(at) < 90.0) { return mains; }"""),
("""        if t < 0.0 { return 0.03; }
        if t > 0.16 && t < 0.26 { return 0.25; }
        (t / 0.5).min(1.0)
    }""","""        if t < 0.0 { return 0.03 * mains; }
        if t > 0.16 && t < 0.26 { return 0.25 * mains; }
        (t / 0.5).min(1.0) * mains
    }
    /// The current has gone from the whole house, or it has come back.
    fn mains(&mut self, h: &Here, s: &Stroke, m: &mut Moment) {
        let out = h.look.power == 0;
        if !out && self.front <= 0.0 { return; }
        let was = self.front;
        if was <= 0.0 {
            (self.front, self.back) = (HALL[0], h.room.inverse());
            m.heard.push(("arm.mill.breaker_off", m.eye + Vec3::Y * 6.0, 1.0, 0.6));
        }
        let step = m.dt * DARK / s.beat;
        self.front = if out { (self.front + step).min(HALL[1]) } else { let f = self.front - 3.0 * step; if f < HALL[0] { 0.0 } else { f } };
        // (one hears each of them)
        let bar = |f: f32| (f / (2.0 * DARK)).floor();
        if bar(was) != bar(self.front) && self.front > 0.0 && self.front < HALL[1] {
            let p = h.room.transform_point3(Vec3::new(if bar(self.front) as i32 % 2 == 0 { 56.0 } else { 36.0 }, -34.0, self.front));
            let from = m.eye + (p - m.eye).clamp_length_max(16.0);
            m.heard.push((if out { "arm.mill.relay" } else { "arm.mill.breaker_on" }, from, 0.7, if out { 0.7 } else { 0.9 }));
        }
    }"""),
("""        self.since += m.dt;
        let now = beat(h);""","""        self.since += m.dt;
        self.mains(h, s, m);
        let now = beat(h);"""),
("""use glam::Vec3;""","""use glam::{Affine3A, Vec3};"""),
]
