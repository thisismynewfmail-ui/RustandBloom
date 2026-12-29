//! The four in which the Customer has it in its hand: up and down a stair, five doors, a thimble in the dark, and a compass that is asked for somebody.

use super::*;
use crate::score::Limb;

/// Where it is given what it is to try, and where it stands for that: from the middle of the table; it looks to the street.
const HERE: P3 = [2.12, 0.0, 0.46];
/// It walks on that line up the stair, and what it has in its hand on that beside it.
const LINE: f32 = 1.78;
const STAFF: f32 = 0.31;

impl Tries<'_> {
    // ------------------------------------------------------------- up and down

    /// How a stick stands beside whoever has it by the hand: its foot there; its hand to them, the palm out, so that the glove lies in it palm to palm. `side`: in which of their hands it is.
    fn staff(&self, foot: Vec3, yaw: f32, side: usize) -> Affine3A {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let out = q * V(if side == 1 { 1.0 } else { -1.0 }, 0.0, 0.0);
        let up = (Vec3::Y - out * 0.10).normalize();
        if ware(self.kind) == "brolly" { stood(foot + up * 0.91, -up, -out) } else { stood(foot + up * STAFF, -up, out) }
    }
    /// How that lies in the glove.
    fn in_hand(&self, side: usize) -> Affine3A {
        let g = self.c.g[side];
        let f = if side == 1 { 1.0 } else { -1.0 };
        if ware(self.kind) == "brolly" { g.round(V(-0.045, -0.012, 0.0), 0.020, V(0.0, 0.0, -f), V(0.0, 1.0, 0.0)) } else { g.round(V(0.0, -0.545, 0.0), 0.018, V(0.0, 0.0, f), V(-1.0, 0.0, 0.0)) }
    }
    /// One foot after the other, hand in hand with it: it is lifted with each of them, and comes down beside the foot. There is a stone in the right shoe: whoever stands on that one does not do so for long. `falls`: where to, which
    /// way, and how many seconds are taken over it.
    fn hand_in_hand(&mut self, s: &mut Score, t: f32, side: usize, falls: &[(Vec3, f32, f32)]) -> f32 {
        let lies = self.in_hand(side);
        let mut t = t;
        for (to, yaw, one) in falls {
            let lame = self.c.next == 0;
            let one = one * if lame { 0.80 } else { 1.16 };
            let e = self.c.step(s, t, *to, *yaw, one, false, "arm.mill.sole");
            // (the hip goes out over that shoe, and quickly back)
            if lame { s.go(self.c.chest, Dof::RZ, t + one * 0.1, one * 0.4, 4.5, Ease::Soft); s.go(self.c.chest, Dof::RZ, t + one * 0.5, one * 0.5, 0.0, Ease::Soft); }
            let q = Quat::from_rotation_y(self.c.yaw.to_radians());
            let out = q * V(if side == 1 { 0.32 } else { -0.32 }, 0.0, -0.05);
            let foot = V(to.x, to.y, to.z) + out;
            let x = self.staff(foot, self.c.yaw, side);
            self.c.lifts(s, side, e, one * 0.86, lies, x, 0.15);
            s.sound(e, "arm.mill.tap", Spot::At(foot), 0.30, 0.8);
            t = e;
        }
        t
    }
    /// *Up and down.*
    pub(super) fn stair(&mut self, s: &mut Score) -> f32 {
        let brolly = ware(self.kind) == "brolly";
        let e = self.stands_by(s, self.b(-1.6), self.p(HERE[0], 0.0, HERE[2]), 90.0);
        self.c.looks(s, e, 0.6, self.q.there([0.0, 1.0, 0.0]), 0.0);
        self.takes(s, self.b(1.4), 2.2, self.cloth, "arm.mill.clamp");
        // ---- upright, and its hand held out
        let up = if brolly { 0.42 } else { 0.24 };
        let x = self.staff(self.p(HERE[0] - 0.47, up, HERE[2] - 0.30), 90.0, 1);
        self.brings(s, x, self.b(3.1), self.b(3.1) - self.fist.t, Ease::Soft, [0.25, 0.50, 0.0]);
        let lies = self.in_hand(1);
        let e = self.gives(s, self.b(3.6), x, 1, lies, &hands::WIDE, &hands::claw(0.05));
        s.say(e, Voice::Head, "up you go");
        self.master(s, self.b(6.0), 1.8, self.p(0.40, 2.36, 0.24), self.p(-0.4, 1.4, 1.7), Ease::Soft);
        // ---- to the foot of the stair, and up: eleven
        let foot = self.p(STAIR[0] + 0.34, 0.0, LINE);
        let from = self.c.at;
        let mut falls = vec![];
        for i in 1..=4 { let u = i as f32 / 4.0; falls.push((from.lerp(foot, u), if i < 4 { 124.0 } else { 90.0 }, 0.56)); }
        for i in 0..STEPS { falls.push((tread(self.sp, i).with_z(LINE), 90.0, 0.86)); }
        let top = tread(self.sp, STEPS - 1);
        falls.push((V(top.x - 0.40, top.y, LINE), 90.0, 0.70));
        self.c.looks_ahead(s, e, 0.6);
        let e = self.hand_in_hand(s, e + 0.15, 1, &falls);
        let e = self.c.stands(s, e, 0.55, "arm.mill.sole");
        if brolly { return self.off_the_top(s, e); }
        // ---- it turns, passes it from the one hand to the other, and looks down
        let at = self.c.at;
        let both = V(0.0, 0.10, -0.30);
        let x = self.staff(at + V(-0.02, 0.18, -0.30), 45.0, 1);
        let _ = (both, x);
        let e = self.c.turns(s, e + 0.1, -90.0);
        let other = self.in_hand(0);
        let hold = self.staff(self.c.at + V(0.30, 0.20, -0.16), -90.0, 0);
        self.c.brings(s, 1, e + 0.1, 0.9, self.in_hand(1) , hold, Ease::Soft);
        self.c.free[0] = false;
        self.c.shape(s, 0, e - 0.5, 0.4, &hands::WIDE);
        self.c.brings(s, 0, e + 0.6, 0.9, other, hold, Ease::Soft);
        self.c.shape(s, 0, e + 0.52, 0.18, &hands::claw(0.05));
        self.c.takes(s, 0, self.i, other, e + 0.62);
        self.c.shape(s, 1, e + 0.70, 0.3, &hands::WIDE);
        self.c.free[1] = true;
        self.c.h[1].t = self.c.h[1].t.max(e + 0.72);
        let w = super::super::customer::hanging(true, 0.0);
        self.c.glove(s, 1, e + 1.5, 0.7, w, Ease::Soft);
        self.c.looks(s, e + 0.4, 0.9, tread(self.sp, 4).with_z(LINE), 0.0);
        // ---- down: as somebody goes who counts. On the seventh of them, which is the fifth from below, it is wet
        let down = (self.b(18.4)).max(e + 1.6);
        let n = 7;
        let one = ((self.b(27.0) - down) / n as f32).max(0.7);
        let mut t = down;
        for k in 0..n {
            let i = STEPS - 1 - k;
            // (the pause comes first: the stick goes on, and then the foot; and lame or not, the last of them is down on the beat)
            let long = (one * 0.62).min(1.0);
            let to = tread(self.sp, i).with_z(LINE);
            let e = self.b(27.0) - one * (n - 1 - k) as f32;
            t = self.down_a_step(s, e, long, to, 0);
        }
        self.slips_and_is_held(s, t);
        // ---- the other four, and nobody says anything
        let mut t = self.b(30.4).max(self.c.busy);
        for i in [3usize, 2, 1, 0] { t = self.down_a_step(s, t + 0.80, 0.74, tread(self.sp, i).with_z(LINE), 0); }
        t = self.down_a_step(s, t + 0.80, 0.74, self.p(STAIR[0] + 0.30, 0.0, LINE - 0.05), 0);
        let back = self.p(1.52, 0.0, 1.22);
        let mut falls = vec![];
        let from = self.c.at;
        for i in 1..=2 { falls.push((from.lerp(back, i as f32 / 2.0), -62.0, 0.56)); }
        let t = self.hand_in_hand(s, t, 0, &falls);
        // (round, by the shorter way, to where the fist is)
        let at = self.c.at;
        let t = self.hand_in_hand(s, t, 0, &[(at, 0.0, 0.50), (at, 60.0, 0.50), (at, 90.0, 0.50)]);
        let t = self.c.stands(s, t, 0.5, "arm.mill.sole");
        let x = self.staff(self.c.at + V(-0.47, 0.24, 0.30), 90.0, 0);
        self.c.brings(s, 0, t + 0.5, 0.6, other, x, Ease::Soft);
        let e = self.gets(s, t + 0.75, 1.8, x, 0, &hands::WIDE);
        self.gives_back(s, e)
    }
    /// It is laid down again, and the card says how it was.
    fn gives_back(&mut self, s: &mut Score, e: f32) -> f32 {
        self.c.busy = e;
        let e = self.lays(s, e + beats(1.9), beats(2.2));
        let again = self.again;
        let t = self.verdict(s, e + 0.2, again, 3);
        t + beats(1.7)
    }
    /// So that the foot is down there at that second.
    fn down_a_step(&mut self, s: &mut Score, by: f32, long: f32, to: Vec3, side: usize) -> f32 {
        let lies = self.in_hand(side);
        let yaw = -90.0;
        let q = Quat::from_rotation_y((yaw as f32).to_radians());
        let foot = to + q * V(if side == 1 { 0.32 } else { -0.32 }, 0.0, -0.02);
        let x = self.staff(foot, yaw, side);
        // (first the stick, out over the step below; it comes down there with the foot: as long as one stands above no arm is long enough for that)
        self.c.lifts(s, side, by - long * 0.72, long * 0.7, lies, Affine3A::from_translation(Vec3::Y * 0.15) * x, 0.05);
        s.sound(by + 0.04, "arm.mill.tap", Spot::At(foot), 0.34, 0.8);
        let e = self.c.step(s, by - long, to, yaw, long, false, "arm.mill.sole");
        self.c.lifts(s, side, e, long * 0.8, lies, x, 0.0);
        e
    }
    /// The foot goes from under it; it goes down; and the hand that it has hold of has hold of it.
    fn slips_and_is_held(&mut self, s: &mut Score, t: f32) {
        let lies = self.in_hand(0);
        let q = Quat::from_rotation_y((-90f32).to_radians());
        let x = self.staff(tread(self.sp, 4).with_z(LINE) + q * V(-0.32, 0.0, -0.02), -90.0, 0);
        s.sound(t, "arm.mill.slip", Spot::At(tread(self.sp, 4)), 0.8, 0.9);
        s.sound(t + 0.20, "arm.mill.caught", Spot::Thing(self.i, V(0.0, -0.5, 0.0)), 0.8, 1.0);
        s.shuts(Limb::Thing(self.i), t + 0.08, 0.14, 88.0, 62.0, Ease::Snap);
        s.cue(t, What::Jolt(0.03));
        s.cue(t, What::Dread(0.5));
        let e = self.c.slips(s, t, 0.26, q * V(0.0, 0.0, -0.27), 0.40, 24.0);
        self.c.lifts(s, 0, e, 0.26, lies, x, 0.0);
        self.c.looks(s, t + 0.1, 0.4, x.transform_point3(V(0.0, -0.5, 0.0)), 0.0);
        let hat = self.id("cust.hat");
        s.go(hat, Dof::RX, t + 0.05, 0.2, -9.0, Ease::Out);
        s.go(hat, Dof::RX, t + 2.4, 0.6, 0.0, Ease::Soft);
        s.hum_to(e, 1.7, "arm.on.mill.strain", Spot::Thing(self.i, Vec3::ZERO), [0.5, 0.2], [1.2, 1.0]);
        s.say(t + 0.9, Voice::Head, "it holds you");
        // ---- up again, by that hand
        let e = self.c.slips(s, e + 1.75, 1.1, q * V(0.0, 0.0, 0.27), 0.0, 0.0);
        self.c.lifts(s, 0, e, 1.1, lies, x, 0.0);
        s.shuts(Limb::Thing(self.i), e + 0.3, 0.5, 30.0, 25.0, Ease::Soft);
        self.c.busy = e;
    }
    /// With the umbrella: it lifts its hat to the hall, puts it up over itself, and steps off.
    fn off_the_top(&mut self, s: &mut Score, e: f32) -> f32 {
        let at = self.c.at;
        let e = self.c.goes(s, e + 0.05, &[(V(at.x, at.y, 1.66), 45.0), (V(at.x, at.y, 1.64), 0.0)], 0.52, "arm.mill.sole");
        let x = self.staff(self.c.at + V(0.32, 0.0, -0.08), 0.0, 1);
        self.c.brings(s, 1, e + 0.4, 0.6, self.in_hand(1), x, Ease::Soft);
        self.c.looks(s, e, 0.6, self.c.at + V(0.0, 1.0, -8.0), 0.0);
        self.c.free[1] = false;
        let t = self.b(18.0).max(e + 0.6);
        let e = self.c.tips_hat(s, t - 1.10);
        // ---- up with it: forward, and over; and it opens
        let open = self.id("open");
        let t = self.b(20.6).max(e + 0.8);
        let g = self.c.g[1];
        let lies = g.round(V(0.0, 0.06, 0.0), 0.018, V(0.0, 0.0, 1.0), V(1.0, 0.0, 0.0));
        let (_, q, p) = lies.to_scale_rotation_translation();
        s.lay(self.i, t - 0.9, 0.7, Spot::On(g.tool, p), q, Ease::Soft, [0.0; 3]);
        let wrist = |c: &Acts, o: Vec3| c.trunk() * Affine3A::from_translation(o) * gloves::wrist([0.235, 0.17, -0.26], [0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]);
        let w = wrist(&self.c, Vec3::ZERO);
        self.c.reaches(s, 1, t, 1.2, w, Ease::Soft);
        self.c.shape(s, 1, t - 0.6, 0.4, &hands::claw(0.04));
        s.go(open, Dof::X, t + 0.1, 0.35, 1.0, Ease::Snap);
        s.sound(t + 0.1, "arm.mill.unfolds", Spot::Thing(self.i, Vec3::ZERO), 0.7, 1.1);
        s.say(self.b(22.4), Voice::Head, "and off the top");
        if s.dice.chance(0.7) { s.say(self.b(24.6), Voice::Watcher, "there is no step"); }
        // ---- to the edge; and over it, as if there were a step
        let edge = V(self.c.at.x, self.c.at.y, FLIGHT[0] + 0.13);
        let e = self.c.goes(s, self.b(25.0), &[(edge, 0.0)], 0.62, "arm.mill.sole");
        self.c.looks(s, e, 0.6, edge + V(0.0, 1.45, -6.0), 0.0);
        let t = self.b(27.0);
        s.sound(t, "arm.mill.taut", Spot::Thing(self.i, V(0.0, 0.8, 0.0)), 0.7, 0.9);
        s.hum_to(t, beats(3.2), "arm.on.mill.breath", Spot::Thing(self.i, V(0.0, 0.8, 0.0)), [0.5, 0.3], [0.8, 0.7]);
        s.cue(t, What::Dread(0.4));
        let (m, high) = (s.dice.sign(), edge.y);
        let end = V(edge.x + 0.10 * m, 0.0, 0.76);
        let way = move |u: f32| {
            let v = Ease::Soft.at((u / 0.42).min(1.0));
            let y = high * (1.0 - (0.10 * (u / 0.06).min(1.0) + 0.90 * u.powf(1.12)).min(1.0));
            let a = (u * PI * 2.2).sin() * (1.0 - u);
            (V(edge.x + (end.x - edge.x) * u + 0.05 * m * a, y, edge.z + (end.z - edge.z) * v), 5.0 * m * a)
        };
        let e = self.c.floats(s, t, beats(3.2), &way);
        s.sound(e, "arm.mill.step", Spot::At(end), 0.35, 1.1);
        self.c.stoops(s, e, 0.16, 0.13, 6.0);
        let e = self.c.stoops(s, e + 0.20, 0.55, 0.0, 0.0);
        // ---- it is put down, and shut
        s.go(open, Dof::X, e + 0.5, 0.5, 0.0, Ease::Soft);
        let (_, q, p) = self.in_hand(1).to_scale_rotation_translation();
        s.lay(self.i, e + 0.9, 0.7, Spot::On(g.tool, p), q, Ease::Soft, [0.0; 3]);
        let x = self.staff(self.c.at + V(0.32, 0.0, -0.08), self.c.yaw, 1);
        self.c.brings(s, 1, e + 1.7, 1.0, self.in_hand(1), x, Ease::Soft);
        self.c.busy = e + 1.75;
        // ---- and it brings it back
        let back = self.p(-0.72, 0.0, 0.50);
        let from = self.c.at;
        let n = ((back - from).length() / 0.46).ceil().max(1.0) as usize;
        let falls: Vec<_> = (1..=n).map(|i| (from.lerp(back, i as f32 / n as f32), if i < n { -78.0 } else { -90.0 }, 0.54)).collect();
        let t = self.hand_in_hand(s, e + 1.75, 1, &falls);
        let t = self.c.stands(s, t, 0.5, "arm.mill.sole");
        let x = self.staff(self.c.at + V(0.47, 0.42, 0.30), -90.0, 1);
        self.c.brings(s, 1, t + 0.5, 0.6, self.in_hand(1), x, Ease::Soft);
        let e = self.gets(s, t + 0.8, 2.2, x, 1, &hands::WIDE);
        self.gives_back(s, e)
    }

    // ------------------------------------------------------------- five doors

    /// *Five doors.* It opens those it knows before the key has been turned. The fifth is the wrong one: people are sitting at table there.
    pub(super) fn locks(&mut self, s: &mut Score) -> f32 {
        let o = self.o;
        let stand = |j: usize| V(o + DOORS[j][0] + 0.06, 0.0, 0.62);
        let wait = self.p(0.40, 0.0, 0.62);
        let e = self.stands_by(s, self.b(-2.2), wait, 90.0);
        self.c.looks(s, e, 0.6, self.q.there([0.0, 1.0, 0.0]), 0.0);
        self.takes(s, self.b(1.1), 2.0, self.cloth, "arm.mill.clamp");
        // ---- with its ring to whoever is to have it
        let turn = Quat::from_rotation_z(-FRAC_PI_2);
        let x = Affine3A::from_rotation_translation(turn, wait + V(-0.46, 1.10, -0.20));
        self.brings(s, x, self.b(2.3), self.b(2.3) - self.fist.t, Ease::Soft, [0.0, 0.40, 0.0]);
        let g = self.c.g[1];
        let lies = g.round(V(0.0, 0.095, 0.0), 0.020, V(-1.0, 0.0, 0.0), V(0.0, -1.0, 0.0));
        let e = self.gives(s, self.b(2.7), x, 1, lies, &hands::WIDE, &hands::claw(0.045));
        self.c.busy = e;
        self.master(s, self.b(4.0), 1.8, self.p(-0.10, 2.20, 0.30), self.p(-1.2, 0.8, 1.3), Ease::Soft);
        // (its fingers to the lock, their tips where the hole is; `short`: so far before it)
        let at = |j: usize, short: f32, roll: f32| {
            let hole = V(o + DOORS[j][0] + WIDE * 0.5 - WIDE + 0.050, lock(j), FLIGHT[0] - 0.012 - short);
            let r = Quat::from_rotation_z(roll.to_radians()) * stood(Vec3::ZERO, Vec3::NEG_Z, Vec3::NEG_Y).to_scale_rotation_translation().1;
            Affine3A::from_rotation_translation(r, hole - r * V(-0.105, -0.185, 0.0))
        };
        let poses: Vec<[Affine3A; 3]> = (0..5).map(|j| [at(j, 0.11, 0.0), at(j, 0.0, 0.0), at(j, -0.012, 38.0)]).collect();
        let places: Vec<Vec3> = (0..5).map(stand).collect();
        for j in 0..5 {
            let t = self.b([4.3, 10.0, 16.0, 22.0, 27.0][j]);
            let leaf = self.id(&format!("leaf{j}"));
            // ---- before it; down to it
            let e = self.stands_by(s, if j == 0 { self.c.busy } else { t - beats(3.6) }, places[j], 180.0);
            let low = (1.42 - (lock(j) + 0.46)).clamp(0.0, 0.52);
            let there = (e + 0.75).min(t - 0.35).max(e + 0.35);
            self.c.stoops(s, there - 0.7, 0.7, low * 0.72, 10.0 + 40.0 * low);
            let hole = poses[j][1].transform_point3(V(-0.105, -0.185, 0.0));
            self.c.looks(s, there - 0.6, 0.6, hole, 0.0);
            self.c.brings(s, 1, t - 0.45, 0.8, lies, poses[j][0], Ease::Soft);
            self.c.brings(s, 1, t - 0.02, 0.42, lies, poses[j][1], Ease::Stalk);
            if j < 4 {
                // ---- it knows this one: the catch goes before anything has been turned
                s.sound(t, "arm.mill.rightkey", Spot::At(hole), 0.6, 0.94 + 0.05 * j as f32);
                self.c.brings(s, 1, t + 0.30, 0.28, lies, Affine3A::from_translation(V(0.0, 0.0, -0.24)) * poses[j][0], Ease::Out);
                s.go(leaf, Dof::RY, t + 0.12, 0.75, -92.0, Ease::Oil);
                s.sound(t + 0.14, "arm.mill.littledoor", Spot::At(hole), 0.5, [1.15, 1.0, 0.88, 0.78][j]);
                let c = self.p(DOORS[j][0], 0.10 + DOORS[j][1] * 0.5, FLIGHT[0] + 0.25);
                self.c.looks(s, t + 0.75, 0.6, c, 0.0);
                // (nothing in there, and that is as it should be)
                let shut = t + beats(2.1);
                s.go(leaf, Dof::RY, shut, 0.55, 0.0, Ease::Soft);
                s.sound(shut + 0.55, "arm.mill.latch", Spot::At(hole), 0.5, 1.0);
                self.c.busy = self.c.stoops(s, t + beats(1.7), 0.6, 0.0, 0.0);
                if j == 0 { s.say(t + 0.9, Voice::Head, "before it is turned"); }
                if j == 2 && s.dice.chance(0.6) { s.say(t + 1.2, Voice::Watcher, "it knows them"); }
            }
        }
        // ---- the fifth it does not know; it is turned; and it opens all the same
        let t = self.b(27.0);
        let leaf = self.id("leaf4");
        let hole = poses[4][1].transform_point3(V(-0.105, -0.185, 0.0));
        s.sound(t - 0.45, "arm.mill.wrongkey", Spot::At(hole), 0.5, 1.0);
        self.c.brings(s, 1, t, 0.40, lies, poses[4][2], Ease::Soft);
        s.sound(t, "arm.mill.keyturn", Spot::At(hole), 0.8, 0.9);
        s.go(leaf, Dof::RY, t + 0.08, 0.9, -19.0, Ease::Soft);
        let room = self.p(DOORS[4][0], 1.1, FLIGHT[0] + 0.3);
        let l = lamp_of(self.rig, "glow.table");
        s.lamp(l, t + 0.05, 0.4, 1.0);
        // (knives, a glass, three or four voices; and then one after another they see it)
        s.hum_to(t + 0.1, 1.5, "arm.on.mill.murmur", Spot::At(room), [0.7, 0.6], [1.3, 1.25]);
        for (k, n) in [(0.25f32, "arm.mill.knives"), (0.75, "arm.mill.zing"), (1.05, "arm.mill.knives")] { s.sound(t + k, n, Spot::At(room), 0.45, 1.1); }
        s.cue(t + 1.6, What::Dread(0.4));
        self.c.looks(s, t + 0.5, 0.5, room, 0.0);
        self.c.brings(s, 1, t + 0.9, 0.5, lies, poses[4][0], Ease::Soft);
        s.say(t + beats(1.7), Voice::Head, "the wrong one");
        // ---- it lifts its hat to them, and pulls it to
        let e = self.c.tips_hat(s, self.b(29.0));
        let pull = self.b(31.2).max(e + 0.2);
        s.go(leaf, Dof::RY, pull, 0.7, 0.0, Ease::Soft);
        s.lamp(l, pull + 0.4, 0.3, 0.0);
        s.sound(pull + 0.7, "arm.mill.latch", Spot::At(hole), 0.45, 0.9);
        self.c.brings(s, 1, pull + 0.72, 0.5, lies, Affine3A::from_translation(V(0.0, -0.06, -0.30)) * poses[4][0], Ease::Soft);
        self.c.busy = self.c.stoops(s, pull + 0.4, 0.4, 0.0, 0.0);
        self.c.looks_ahead(s, pull + 0.7, 0.6);
        // ---- back
        let e = self.stands_by(s, pull + 0.9, wait, -90.0);
        let x = Affine3A::from_rotation_translation(Quat::from_rotation_y(PI) * turn, wait + V(0.46, 1.10, 0.20));
        self.c.brings(s, 1, e + 0.4, 0.8, lies, x, Ease::Soft);
        let e = self.gets(s, e + 0.75, 2.4, x, 1, &hands::WIDE);
        self.gives_back(s, e)
    }

    // ------------------------------------------------------------- in the dark

    /// *It gets dark.* A thimble has been lost, and she finds it. And then there are four coats on four hooks, and behind it stands somebody.
    pub(super) fn dark(&mut self, s: &mut Score) -> f32 {
        let helm = ware(self.kind) == "hindsight";
        let here = self.p(1.06, 0.0, 0.52);
        let e = self.stands_by(s, self.b(-2.0), here, 90.0);
        self.c.looks(s, e, 0.6, self.q.there([0.0, 1.0, 0.0]), 0.0);
        self.takes(s, self.b(1.1), 2.0, self.cloth, "arm.mill.clamp");
        let has = if helm { self.puts_it_on(s) } else { self.has_it_by_the_handle(s, here) };
        // ---- out goes the lamp
        let l = lamp_of(self.rig, "lamp");
        let off = self.b(4.0).max(has + 0.1);
        s.sound(off, "arm.mill.switch", Spot::On(self.id("lamp"), V(0.13, -2.4, 0.0)), 0.7, 0.7);
        s.lamp(l, off, 0.09, 0.0);
        s.cue(off, What::Dread(0.3));
        s.say(off + 0.5, Voice::Head, "it gets dark");
        self.c.busy = off + 0.5;
        // ---- it looks for it where it is not: at the fire, at the stone
        let a = self.p(2.10, 0.0, 0.98);
        let e = self.stands_by(s, off + beats(1.2), a, 150.0);
        self.c.looks(s, e - 0.4, 0.8, a + V(0.4, 0.0, 0.8), 6.0);
        s.say(off + beats(2.2), Voice::Head, "a thimble");
        let b = self.p(0.62, 0.0, 1.06);
        let e = self.stands_by(s, e + beats(1.0), b, 112.0);
        self.c.looks(s, e - 0.3, 0.8, b + V(-0.4, 0.4, 0.2), -6.0);
        let said = self.b(12.6).max(e + 0.2);
        self.says(s, said, "there it is");
        if !self.in_it { s.say(said, Voice::Head, "nobody says it"); }
        let c = self.p(THIMBLE[0] + 0.06, 0.0, THIMBLE[2] - 0.54);
        let e = self.stands_by(s, said + 0.6, c, 180.0);
        // ---- down for it, two fingers; and up to the egg, to see whether it is that one
        let th = self.id("thimble");
        let at = self.p(THIMBLE[0], THIMBLE[1], THIMBLE[2]);
        self.c.looks(s, e, 0.5, at, 0.0);
        self.c.stoops(s, e, 0.9, 0.20, 26.0);
        let g = self.c.g[0];
        let pinch = g.edge(V(0.0, 0.002, 0.0), V(0.0, -0.66, 0.75), V(0.0, -0.75, -0.66));
        self.c.free[0] = false;
        self.c.shape(s, 0, e + 0.2, 0.4, &hands::pinch(0.05));
        self.c.brings(s, 0, e + 1.15, 0.9, pinch, Affine3A::from_translation(at + V(0.0, 0.06, -0.03)), Ease::Soft);
        self.c.brings(s, 0, e + 1.45, 0.30, pinch, Affine3A::from_translation(at), Ease::Oil);
        self.c.shape(s, 0, e + 1.42, 0.12, &hands::pinch(0.018));
        g.has(s, self.rig, th, pinch, e + 1.52);
        s.sound(e + 1.50, "arm.mill.pin", Spot::At(at), 0.35, 1.5);
        let e = self.c.stoops(s, e + 1.7, 0.8, 0.0, 0.0);
        let show = self.c.trunk() * gloves::wrist([-0.10, 0.36, -0.30], [0.35, 0.80, 0.20], [0.2, 0.0, 0.95]);
        self.c.reaches(s, 0, e + 0.3, 0.8, show, Ease::Soft);
        let egg = self.c.there(V(-0.02, 0.50, -0.34));
        self.c.looks(s, e, 0.6, egg, 7.0);
        // (and into a pocket; it is always lost again by the next time)
        let into = self.c.trunk() * gloves::wrist([-0.20, -0.02, -0.15], [0.10, -0.98, 0.0], [0.9, 0.0, 0.3]);
        self.c.reaches(s, 0, e + 1.9, 0.7, into, Ease::Soft);
        s.shown(th, e + 1.75, 0.06, false);
        self.c.free[0] = true;
        self.c.shape(s, 0, e + 2.0, 0.4, &hands::REST);
        // ---- before four coats: it holds up what it has, and looks at each of them
        let d = self.p(COATS[2][0] - 0.10, 0.0, 1.72);
        let e = self.stands_by(s, (e + 1.6).max(self.b(18.2)), d, 180.0);
        s.say(e.max(self.b(21.6)), Voice::Head, "four coats");
        for (k, c) in [0usize, 3, 1, 2].into_iter().enumerate() { let q = COATS[c]; self.c.looks(s, e + 0.2 + 0.62 * k as f32, 0.4, self.p(q[0], 1.5, q[2]), 0.0); }
        if !helm { let w = self.high(0.30); self.c.glove(s, 1, e + 0.8, 0.8, w, Ease::Soft); }
        // ---- it turns its back on them
        let t = self.b(25.0).max(e + 2.6);
        let e = self.c.turns(s, t, 0.0);
        self.c.looks_ahead(s, e - 0.3, 0.7);
        // ---- and now behind it stands somebody
        let t = self.b(27.0).max(e + 0.1);
        let (who, coat) = (self.id("somebody"), self.id("coat2"));
        s.go(coat, Dof::RX, t - 0.75, 0.6, 17.0, Ease::Soft);
        s.go(coat, Dof::RX, t + 0.1, 0.9, 6.0, Ease::Soft);
        s.go(who, Dof::Z, t - 0.62, 0.62, -0.40, Ease::Soft);
        s.sound(t, "arm.mill.sole", Spot::On(who, V(0.0, 0.0, -0.1)), 0.5, 0.8);
        s.cue(t, What::Dread(0.9));
        self.says(s, t + 0.5, "behind you");
        if !self.in_it { s.say(t + 0.5, Voice::Watcher, "behind it"); } else if s.dice.chance(0.5) { s.say(t + 2.3, Voice::Watcher, "behind it"); }
        // (it does not turn round. It only holds its head a little to one side)
        s.go(self.id("cust.head"), Dof::RZ, t + 1.5, 1.2, 9.0, Ease::Soft);
        self.master(s, t + 1.2, 0.9, self.p(0.62, 2.30, 0.40), self.p(COATS[2][0], 1.7, 2.0), Ease::Soft);
        let back = self.b(31.4).max(t + 3.2);
        s.go(who, Dof::Z, back, 0.30, 0.0, Ease::Soft);
        s.go(coat, Dof::RX, back - 0.05, 0.30, 12.0, Ease::Soft);
        s.go(coat, Dof::RX, back + 0.30, 0.8, -3.0, Ease::Soft);
        s.go(coat, Dof::RX, back + 1.1, 0.9, 0.0, Ease::Soft);
        // ---- light. There hang four coats
        let on = self.b(32.0).max(back + 0.45);
        s.sound(on, "arm.mill.switch", Spot::On(self.id("lamp"), V(0.13, -2.4, 0.0)), 0.7, 0.9);
        s.lamp(l, on, 0.10, 1.0);
        self.master(s, on + 1.6, 1.2, self.p(0.40, 2.40, 0.16), self.p(1.2, 1.4, 1.6), Ease::Soft);
        s.say(on + 0.8, Voice::Head, "nobody there");
        self.c.looks_ahead(s, on, 0.6);
        s.go(th, Dof::Size, on + 6.0, 0.05, 0.0, Ease::Line);
        s.returns(self.rig, th, on + 5.0, 0.05, Ease::Line, [0.0; 3]);
        if !helm { let w = self.high(0.0); self.c.glove(s, 1, on + 1.0, 0.7, w, Ease::Soft); }
        self.c.busy = on + 0.6;
        let e = self.stands_by(s, on + 0.7, here, 90.0);
        let e = if helm { self.takes_it_off(s, e) } else { self.gives_up_the_handle(s, e, here) };
        self.gives_back(s, e)
    }
    /// How it holds a lantern by its handle, so much higher than one carries it: measured from its chest.
    fn high(&self, up: f32) -> Affine3A {
        gloves::wrist([0.300, 0.14 + up, -0.33 + up * 0.25], [-1.0, -0.06, 0.0], [0.0, -1.0, 0.0])
    }
    /// How it lies upon the one palm, and hangs from the other hand; and how it stands in the room when it is passed on.
    fn lantern(&self, here: Vec3) -> (Affine3A, Affine3A, Affine3A) {
        let r = Quat::from_rotation_z(160f32.to_radians());
        let l = |v: Vec3| r.inverse() * v;
        let under = self.c.g[0].under(V(0.030, 0.085, 0.0), l(Vec3::NEG_X), l(Vec3::Y));
        let by = self.c.g[1].round(V(0.105, -0.138, 0.0), 0.010, l(Vec3::Z), l(Vec3::NEG_Y));
        (under, by, Affine3A::from_rotation_translation(r, here + V(-0.44, 1.12, -0.06)))
    }
    fn has_it_by_the_handle(&mut self, s: &mut Score, here: Vec3) -> f32 {
        let (under, by, x) = self.lantern(here);
        self.brings(s, x, self.b(2.3), self.b(2.3) - self.fist.t, Ease::Soft, [0.0, 0.35, 0.0]);
        let e = self.gives(s, self.b(2.6), x, 0, under, &hands::SAUCER, &hands::SAUCER);
        // (and as soon as the fist is out of the way it has it by the handle)
        self.c.free[1] = false;
        self.c.shape(s, 1, e, 0.4, &hands::WIDE);
        let w = x * by.inverse();
        self.c.reaches(s, 1, e + 0.55, 0.7, w * Affine3A::from_translation(V(0.0, 0.0, 0.10)), Ease::Soft);
        self.c.reaches(s, 1, e + 0.78, 0.23, w, Ease::Oil);
        self.c.shape(s, 1, e + 0.76, 0.16, &hands::claw(0.03));
        self.c.takes(s, 1, self.i, by, e + 0.86);
        self.c.free[0] = true;
        self.c.h[0].t = self.c.h[0].t.max(e + 0.95);
        let w = super::super::customer::hanging(false, 0.0);
        self.c.glove(s, 0, e + 1.6, 0.6, w, Ease::Soft);
        self.c.shape(s, 0, e + 1.0, 0.5, &hands::REST);
        let w = self.high(0.0);
        self.c.glove(s, 1, e + 1.7, 0.7, w, Ease::Soft);
        e + 1.0
    }
    fn gives_up_the_handle(&mut self, s: &mut Score, t: f32, here: Vec3) -> f32 {
        let (under, by, x) = self.lantern(here);
        self.c.brings(s, 1, t + 0.7, 0.8, by, x, Ease::Soft);
        self.c.free[0] = false;
        self.c.shape(s, 0, t, 0.4, &hands::SAUCER);
        self.c.brings(s, 0, t + 1.0, 0.9, under, x, Ease::Soft);
        self.c.takes(s, 0, self.i, under, t + 1.05);
        self.c.shape(s, 1, t + 1.10, 0.2, &hands::WIDE);
        self.c.free[1] = true;
        self.c.h[1].t = self.c.h[1].t.max(t + 1.2);
        let w = super::super::customer::hanging(true, 0.0);
        self.c.glove(s, 1, t + 1.85, 0.6, w, Ease::Soft);
        self.gets(s, t + 2.35, 2.0, x, 0, &hands::SAUCER)
    }
    /// The one that is worn: hat in hand, it is set on the egg from above.
    fn puts_it_on(&mut self, s: &mut Score) -> f32 {
        let hat = self.id("cust.hat");
        let head = self.id("cust.head");
        // ---- hat off, and before the chest with it
        let t = self.b(0.4);
        let g = self.c.g[0];
        let e = self.c.takes_hat_off(s, t);
        let worn = self.worn();
        let x = self.head_now() * worn;
        self.brings(s, Affine3A::from_translation(V(0.0, 0.40, 0.0)) * x, self.b(2.4), self.b(2.4) - self.fist.t, Ease::Soft, [0.0, 0.40, 0.0]);
        let on = self.b(3.2).max(e + 0.4);
        self.brings(s, x, on, on - self.b(2.4), Ease::Oil, [0.0; 3]);
        let (_, q, p) = worn.to_scale_rotation_translation();
        s.lay(self.i, on + 0.02, 0.05, Spot::On(head, p), q, Ease::Line, [0.0; 3]);
        s.sound(on, "arm.mill.collar", Spot::On(head, Vec3::Y * 0.1), 0.4, 1.1);
        self.lets_go(s, x, on + 0.06);
        let _ = (hat, g);
        on + 0.4
    }
    fn takes_it_off(&mut self, s: &mut Score, t: f32) -> f32 {
        self.c.looks_ahead(s, t - 0.5, 0.5);
        let x = self.head_now() * self.worn();
        self.takes(s, t + 1.6, 2.2, x, "arm.mill.glove");
        let t = self.fist.t;
        self.brings(s, Affine3A::from_translation(V(0.0, 0.42, 0.0)) * x, t + 0.8, 0.8, Ease::Soft, [0.0; 3]);
        self.c.puts_hat_on(s, t + 0.9)
    }
    /// How a helm sits on the egg; and how that is in the room while it looks ahead.
    fn worn(&self) -> Affine3A {
        Affine3A::from_translation(V(0.0, 0.110, 0.0))
    }
    fn head_now(&self) -> Affine3A {
        self.c.trunk() * Affine3A::from_translation(V(0.0, super::super::customer::EGG, 0.004))
    }

    // ------------------------------------------------------------- where is she?

    /// *Where is she?* She is laid on a plate, and somebody's name is said. She turns, slower and slower, and stands. And then everybody looks there.
    pub(super) fn names(&mut self, s: &mut Score) -> f32 {
        let e = self.stands_by(s, self.b(-1.8), self.p(DIAL[0] + 0.62, 0.0, DIAL[2] + 0.20), 76.0);
        self.c.folds(s, e, 0.6);
        let plate = self.id("plate");
        let dial = self.p(DIAL[0], DIAL[1], DIAL[2]);
        self.c.looks(s, e, 0.6, dial, 0.0);
        self.takes(s, self.b(1.4), 2.2, self.cloth, "arm.mill.clamp");
        s.go(plate, Dof::RY, 0.2, 1.4, 0.0, Ease::Soft);
        let on = Affine3A::from_translation(dial + Vec3::Y * 0.030);
        self.brings(s, Affine3A::from_translation(Vec3::Y * 0.16) * on, self.b(2.9), self.b(2.9) - self.fist.t, Ease::Soft, [0.0, 0.40, 0.0]);
        self.brings(s, on, self.b(3.3), 0.42, Ease::Oil, [0.0; 3]);
        s.lay(self.i, self.b(3.3), 0.04, Spot::On(plate, V(0.0, 0.030, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(self.b(3.3), "arm.mill.set", Spot::At(dial), 0.35, 1.5);
        self.lets_go(s, on, self.b(3.3) + 0.05);
        // (out of the way, and it hangs there as if it were nobody's)
        let mut h = self.fist;
        s.point(&h, Way::Dir(V(-0.10, -0.99, 0.0).normalize()), 1.0);
        s.to(&mut h, Spot::At(self.p(0.90, 2.20, 0.40)), 1.0, Ease::Soft);
        self.fist = h;
        self.master(s, self.b(4.0), 1.6, self.p(0.62, 2.04, 0.34), dial, Ease::Soft);
        s.say(self.b(4.0), Voice::Head, if self.in_it { "where is she" } else { "nobody to ask" });
        s.deed(self.b(4.1), Deed::Ask);
        // ---- where whoever it is hangs just now: if the game says it; otherwise somewhere over there
        let d = self.j.at - dial;
        let know = self.j.at != Vec3::ZERO && d.with_y(0.0).length() > 4.0;
        let deg = if know { (-d.x).atan2(-d.z).to_degrees() } else { s.dice.range(12.0, 66.0) * s.dice.sign() };
        let way = Quat::from_rotation_y(deg.to_radians()) * V(0.0, if know { (d.y / d.with_y(0.0).length()).clamp(-0.6, 0.6) } else { s.dice.range(-0.15, 0.35) }, -1.0);
        // ---- five times round, and each takes longer than the last
        let m = s.dice.sign();
        let all = 360.0 * s.dice.int(5, 6) as f32;
        let (a, b) = (self.b(6.0), self.b(27.0));
        let at = |u: f32| deg - m * all * (1.0 - u).powf(2.3);
        let first = at(0.0);
        let near = first.rem_euclid(360.0);
        // (it is set going from where it lies, and nobody has touched it)
        s.go(plate, Dof::RY, self.b(4.9), a - self.b(4.9), near - if m > 0.0 { 0.0 } else { 360.0 }, Ease::In);
        let off = near - if m > 0.0 { 0.0 } else { 360.0 } - first;
        const N: usize = 40;
        for i in 1..=N { let (u, v) = ((i - 1) as f32 / N as f32, i as f32 / N as f32); s.go(plate, Dof::RY, a + (b - a) * u, (b - a) / N as f32, at(v) + off, Ease::Line); }
        s.hum_to(self.b(4.9), b - self.b(4.9), "arm.on.mill.wheel", Spot::At(dial), [0.30, 0.05], [1.5, 0.6]);
        // (a tooth at each quarter: one hears it think)
        let turns = (all / 90.0) as usize;
        for k in 1..=turns { let left = 1.0 - (k as f32 * 90.0 / all); let u = 1.0 - left.max(0.0).powf(1.0 / 2.3); s.sound(a + (b - a) * u, "arm.mill.tick", Spot::At(dial), 0.30, 1.0 + 0.25 * left); }
        if s.dice.chance(0.6) { s.say(self.b(13.0), Voice::Watcher, "which one"); }
        self.c.looks(s, self.b(12.0), 1.0, dial, 7.0);
        self.says(s, self.b(19.0), "wait");
        // ---- there
        let end = deg + off;
        s.go(plate, Dof::RY, b, 0.16, end + 3.0 * m, Ease::Out);
        s.go(plate, Dof::RY, b + 0.16, 0.34, end, Ease::Soft);
        s.sound(b, "arm.mill.stop", Spot::At(dial), 0.45, 1.4);
        s.cue(b, What::Dread(0.4));
        self.says(s, b + 0.5, "there she is");
        if !self.in_it { s.say(b + 0.6, Voice::Head, "nobody to ask"); }
        let over = dial + way * 30.0;
        self.master(s, b + 0.9, 0.7, self.p(0.62, 2.10, 0.30), over, Ease::Soft);
        self.c.looks(s, b + 0.4, 0.8, over, 0.0);
        s.say(b + beats(2.6), Voice::Head, "so it is");
        // ---- it is taken up as it stands
        let x = Affine3A::from_translation(dial) * Affine3A::from_rotation_y(end.to_radians()) * Affine3A::from_translation(V(0.0, 0.030, 0.0));
        self.takes(s, b + beats(4.6), 1.8, x, "arm.mill.glove");
        self.c.looks_ahead(s, b + beats(3.6), 0.8);
        self.c.busy = b + beats(4.0);
        let e = self.lays(s, b + beats(6.8), beats(2.2));
        let again = self.again;
        let t = self.verdict(s, e + 0.2, again, 3);
        t + beats(1.7)
    }
}
const _: (P3, P3, f32, fn(usize) -> f32, f32) = (CUSTOMER, STONE, UP, lock, JAW);
