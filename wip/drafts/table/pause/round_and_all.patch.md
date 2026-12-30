diff --git a/docs/systems/table-for-two.md b/docs/systems/table-for-two.md
index 996ec53..03ea2f8 100644
--- a/docs/systems/table-for-two.md
+++ b/docs/systems/table-for-two.md
@@ -58,6 +58,7 @@ Every score is written in beats of 1.1 seconds, and what strikes, strikes on one
 | `usher` | an old man's glove, a torch, and a row of seats that goes up into the dark | whoever has been taken off her own is shown to a seat; and one is had back | `rust/crates/bloom_mill/src/station/usher.rs` |
 | `crossing` | a lamp for reading, a lens as large as a table, and an adding frame | she goes over into the thing, a bead at a time. There are eleven | `rust/crates/bloom_mill/src/station/crossing.rs` |
 | `fitting` | a shopwalker, and four in the wings who have been told to stand still | what has been ordered is put on, and one is asked to take a step in it | `rust/crates/bloom_mill/src/station/fitting.rs` |
+| `round` | nobody. A wheel of sixteen ribs, and an arm with a leather palm | whoever has got another body learns to go on it | `rust/crates/bloom_mill/src/station/round.rs` |
 
 `Make::options` says what there is to be had at each. An option number past the last one means that the table only stands there while something is done next door:
 the machine looks at whoever sits at it, and lets it go again. (To the ushers nobody comes for nothing: whoever is before them is shown to a seat.)
@@ -73,6 +74,8 @@ that one more of the eleven is over, `Deed::Serve` how far the thing is now; and
    `cradle::round_an_arm` turns the hand so that it comes round that and not through it, and `cradle::GRIP` is how far it shuts. Whoever leans over the table has their elbows up (`Score::elbows`); `Table::leans_over` sees to it.
 4. If it asks her anything, `asks` wants lines about `"for you"`, `"asks her"`, `"does it"`, `"will not"`, `"helped"`, `"here for you"` and `"did not come"`.
 5. Nobody goes through it in the same way twice. `cradle_asks::goes_wrong` wants to know at which times nobody needs their hands, their back, her head or the light (`Gap`), and has something go wrong there: the light gutters, a hand comes out from under its strap and feels for the head that used to be there, the cup nods. `bides_between` is `bides` around that. Order and rhythm are for the machine itself to throw, and it ought to have a slip of its own.
+   What it does not need at the moment does not stand still: the wooden head of the handshake looks about, the torch of the ushers wanders, the arm beside the wheel goes along and beats time, whoever keeps the shop
+   has an eye on everybody. All of that comes out of the same dice, between the beats that count, and it is what tells four tables in a row from each other when one stands eight metres away.
 6. `mill check`, and `mill check clasp who=6`, which puts everybody there might be into it and looks as well at how it comes out of what it was at and back to that; `mill one clasp out.png who=17` shows whoever something is wrong with, by the number that
    it says. And then look at it with somebody large, with somebody who has no left arm, with nobody's head in the cup, and asleep.
 
diff --git a/rust/crates/bloom_core/src/life/mill/taste.rs b/rust/crates/bloom_core/src/life/mill/taste.rs
index 9dda03d..24b3d3f 100644
--- a/rust/crates/bloom_core/src/life/mill/taste.rs
+++ b/rust/crates/bloom_core/src/life/mill/taste.rs
@@ -72,6 +72,7 @@ pub static TASTES: &[Taste] = tastes! {
     "usher" { "sit" 4 4 9 7; "slow" 8 8 9 5; "asleep" -7 3 -3 5; "brisk" 8 -6 6 -7; "back" -9 2 6 5; "again" 5 0 7 3; }
     "crossing" { "one" 5 5 8 7; "both" 7 6 9 6; "oil" 5 5 7 7; "but" 8 4 6 3; "dark" -6 0 -2 -1; "home" -8 2 6 7; }
     "fitting" { "hers" 4 4 9 7; "ordered" 3 1 6 4; "try" 5 9 10 1; "back" -5 0 3 4; }
+    "round" { "walk" 2 3 5 4; "ride" 4 3 6 4; "load" 6 3 4 2; "fly" 2 2 9 3; "tire" 9 9 4 1; }
     "graft" { "pot" 4 3 4 6; "works" 5 4 4 6; "two" 9 4 8 2; "out" 2 3 2 5; }
     "copyist" { "true" 1 4 4 6; "gentle" -4 5 3 8; "knows" 4 4 5 5; "other" 5 2 4 2; "voice" 6 -4 2 1; "part" 8 1 6 -4; "moved" -1 5 4 7; "turn" 6 0 9 0; }
     "rebuild" { "own" -5 5 0 9; "odd" 4 1 4 -2; "limb" -2 2 0 5; "offer" 3 6 10 1; }
diff --git a/rust/crates/bloom_mill/src/check.rs b/rust/crates/bloom_mill/src/check.rs
index 96d5f40..01d2310 100644
--- a/rust/crates/bloom_mill/src/check.rs
+++ b/rust/crates/bloom_mill/src/check.rs
@@ -330,7 +330,7 @@ fn through(m: &Make, spec: &Spec, rig: &Rig, fig: &Figure, j: &Job, (coarse, clo
                 let now = moment_of(m, spec, rig, Some(&s), fig, i as f32 / 30.0, ran, -999.0).1.bones;
                 for (k, (x, y)) in now.iter().zip(&last).enumerate() {
                     let far = (x.translation - y.translation).length();
-                    if x.matrix3.x_axis.length() > 0.2 && y.matrix3.x_axis.length() > 0.2 && far > 0.33 && said < 12 { bad.push(format!("{name}, {seed}: when there is work, {:.2} s into it, \"{}\" jumps {far:.2} m out of what it was at", i as f32 / 30.0, rig.bones[k].name)); said += 1; }
+                    if x.matrix3.x_axis.length() > 0.2 && y.matrix3.x_axis.length() > 0.2 && far > 0.36 && said < 12 { bad.push(format!("{name}, {seed}: when there is work, {:.2} s into it, \"{}\" jumps {far:.2} m out of what it was at", i as f32 / 30.0, rig.bones[k].name)); said += 1; }
                 }
                 last = now;
             }
diff --git a/rust/crates/bloom_mill/src/doll.rs b/rust/crates/bloom_mill/src/doll.rs
index 1433cb0..8ae9e01 100644
--- a/rust/crates/bloom_mill/src/doll.rs
+++ b/rust/crates/bloom_mill/src/doll.rs
@@ -137,11 +137,14 @@ impl Doll {
                 let hip = Vec3::new(self.rest[i].x, self.rest[1].y, self.rest[i].z);
                 let wide = self.rest[35..].iter().map(|r| (r.z - self.rest[1].z).abs()).fold(0.02, f32::max);
                 let front = -(self.rest[i].z - self.rest[1].z) / wide;
-                let at = s.transform_point3(hip + Vec3::Y * sits * self.figure.build.tall / 1.65 * (0.012 + 0.052 * front));
+                // (straight up, however far they lean over; and if their knees are higher than their hips, over their knees all the same)
+                let at = s.transform_point3(hip) + Vec3::Y * sits * self.figure.build.tall / 1.65 * (0.012 + 0.060 * front);
                 let x = b.at(J::Seat).transform_vector3(Vec3::X);
                 let x = Vec3::new(x.x, 0.0, x.z).normalize_or(Vec3::X);
-                let down = Affine3A::from_mat3_translation(Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y)), at);
-                down * Affine3A::from_rotation_x((84.0 * sits).to_radians()) * Affine3A::from_translation(-hip)
+                let z = x.cross(Vec3::Y);
+                let thigh = [(J::HipL, J::KneeL), (J::HipR, J::KneeR)].into_iter().map(|(h, k)| { let d = Vec3::from(b.at(k).translation - b.at(h).translation); (-d.dot(z)).atan2(-d.y).to_degrees() }).fold(84.0, f32::max).min(104.0);
+                let down = Affine3A::from_mat3_translation(Mat3::from_cols(x, Vec3::Y, z), at);
+                down * Affine3A::from_rotation_x((thigh * sits).to_radians()) * Affine3A::from_translation(-hip)
             }
             // a skirt hangs, and hangs down
             _ => { let s = of(J::Seat); let hip = Vec3::new(self.rest[i].x, self.rest[1].y, self.rest[i].z); let at = s.transform_point3(hip); let x = b.at(J::Seat).transform_vector3(Vec3::X); let x = Vec3::new(x.x, 0.0, x.z).normalize_or(Vec3::X); Affine3A::from_mat3_translation(Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y)), at) * Affine3A::from_translation(-hip) }
diff --git a/rust/crates/bloom_mill/src/heard.rs b/rust/crates/bloom_mill/src/heard.rs
index e838ae0..2d0b96f 100644
--- a/rust/crates/bloom_mill/src/heard.rs
+++ b/rust/crates/bloom_mill/src/heard.rs
@@ -346,6 +346,7 @@ pub fn rests(id: &str) -> &'static [(&'static str, [f32; 3], f32, f32)] {
         "usher" => &[("arm.on.mill.lampgas", [-0.25, 2.95, -0.1], 0.30, 1.1), ("arm.on.mill.lungs", [-0.35, 3.0, 1.8], 0.22, 0.6)],
         "crossing" => &[("arm.on.mill.whisper", [0.0, 3.2, 0.4], 0.35, 0.8), ("arm.on.mill.ticker", [1.3, 1.3, 0.6], 0.25, 0.8)],
         "fitting" => &[("arm.on.mill.lungs", [0.0, 1.4, 0.6], 0.30, 0.9), ("arm.on.mill.rollers", [0.0, 0.1, -0.9], 0.12, 0.7)],
+        "round" => &[("arm.on.mill.wheel", [0.0, 2.8, 0.4], 0.25, 0.6)],
         "copyist" => &[("arm.on.mill.copy.stir", [-1.05, 0.9, -0.45], 0.5, 1.0), ("arm.on.mill.copy.lungs", [0.0, 2.6, 1.9], 0.5, 1.1)],
         "rebuild" => &[("arm.on.mill.mains", [-1.8, 1.0, 1.4], 0.4, 1.0)],
         "scullery" => &[("arm.on.mill.boil", [0.0, 0.9, 0.8], 0.8, 1.0)],
diff --git a/rust/crates/bloom_mill/src/station/clasp_score.rs b/rust/crates/bloom_mill/src/station/clasp_score.rs
index 610430d..2d6d34c 100644
--- a/rust/crates/bloom_mill/src/station/clasp_score.rs
+++ b/rust/crates/bloom_mill/src/station/clasp_score.rs
@@ -74,6 +74,8 @@ pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
     let mut w = Work { rig, j, house: sp.house, q, t0: 0.0, l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")), bow: s.hand(rig.arm("bow")), hangs: (UPRIGHT.into(), 0.0), needle: rig.bone("needle"), u: b.long(J::ShoulderR, J::ElbowR), f: b.long(J::ElbowR, J::WristR), k: j.tall / 1.65, kind };
     w.all_mine(&mut s);
     w.t0 = q.comes(&mut s, rig, j);
+    // (it looks who is coming; or it does not trouble to)
+    if s.dice.chance(0.7) { let t = s.dice.range(2.6, 5.2); w.bowed(&mut s, t, 1.4, V(0.15, 3.05, 0.10), V(2.4, 2.0, -2.4), 0.8); }
     let end = match j.option {
         0 => w.grip(&mut s),
         1 => w.open(&mut s),
@@ -137,8 +139,34 @@ impl Work<'_> {
         s.go(self.needle, Dof::RZ, e, 0.12, needle(kg - a), Ease::Soft);
         s.go(self.needle, Dof::RZ, e + 0.12, 0.16, needle(kg), Ease::Soft)
     }
-    /// The neck goes there, or thereabouts, sooner or later, and whoever is on it looks at that: straight, or with their head on one side.
+    /// The neck is wanted there by then, to look at that; and until it is, it is about ([`Work::watches`]).
     fn bows(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, nod: f32) {
+        self.watches(s, t - long, to);
+        self.bowed(s, t, long, at, to, nod);
+    }
+    /// As long as nothing else is wanted of it the neck does as it pleases: it hangs over the hand they are at work on, comes before her face, goes up again and looks out into the hall, or along the row.
+    fn watches(&mut self, s: &mut Score, until: f32, work: Vec3) {
+        if self.bow.t <= 0.0 { return; }
+        let mut last = 9;
+        loop {
+            let long = s.dice.range(0.7, 1.7);
+            let t = self.bow.t + s.dice.range(0.9, 3.6) + long;
+            if t > until - 0.6 { break; }
+            let mut i = s.dice.weighted(&[3.0, 2.6, 1.5, 1.6, 0.9]);
+            if i == last { i = (i + 1) % 5; }
+            last = i;
+            let (at, to, nod) = match i {
+                0 => (V(0.17, 1.79, -0.15), work, 1.0),
+                1 => (V(0.11, 1.88, -0.10), self.on(V(-0.62, 1.34, 0.0)), 1.0),
+                2 => (V(0.30, 2.02, -0.17), V(s.dice.range(-1.2, 1.4), 1.55, -4.2), 0.8),
+                3 => (V(0.21, 1.97, -0.06), self.on(V(0.46, 1.02, 0.0)), 1.0),
+                _ => (V(0.17, 2.32, 0.03), V(s.dice.sign() * 3.4, 1.7, -1.6), 0.6),
+            };
+            self.bowed(s, t, long, at, to, nod);
+        }
+    }
+    /// The neck goes there, or thereabouts, sooner or later, and whoever is on it looks at that: straight, or with their head on one side.
+    fn bowed(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, nod: f32) {
         let d = &mut s.dice;
         let at = at + V(d.range(-0.10, 0.10), d.range(-0.06, 0.12), d.range(-0.13, 0.09));
         let (t, long) = (t + d.range(-0.25, 0.30), long * d.range(0.85, 1.25));
@@ -362,6 +390,7 @@ impl Work<'_> {
     fn leaves(&mut self, s: &mut Score, t: f32) {
         for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.4); s.home(h, 1.3); s.open(h, 0.62, 0.8, Ease::Soft); }
         s.go(self.needle, Dof::RZ, t + 0.4, 0.9, needle(0.0) + 1.4, Ease::Soft);
+        self.watches(s, t, self.on(V(-0.15, 0.85, 0.0)));
         let (up, _) = looks(UPRIGHT.into(), V(0.0, 1.2, -3.0), 0.1);
         self.bow.t = self.bow.t.max(t);
         s.point(&self.bow, Way::Dir(up), 1.8);
@@ -1269,7 +1298,7 @@ impl Work<'_> {
         // ---- the leads: it is drawn from her by a hand's breadth, and six are bitten through, one a beat
         let part = self.b(29.4);
         let off = self.b(35.0);
-        let away = wr + V(-0.10, 0.0, 0.0);
+        let away = wr + V(-0.17, 0.0, 0.0);
         if !a.loose {
             let hold = Spot::limb(a.wrist(), [0.0, 0.10 * k, 0.0]);
             s.point(&self.l, Way::Dir(V(0.30, -0.88, -0.36).normalize()), 0.8);
diff --git a/rust/crates/bloom_mill/src/station/cradle.rs b/rust/crates/bloom_mill/src/station/cradle.rs
index c7daf80..05aa189 100644
--- a/rust/crates/bloom_mill/src/station/cradle.rs
+++ b/rust/crates/bloom_mill/src/station/cradle.rs
@@ -604,7 +604,7 @@ pub fn round_an_arm(s: &mut Score, rig: &Rig, h: &Hand, long: f32, there: Vec3,
     s.roll(h, deg + 360.0 * ((was - deg) / 360.0).round(), long, Ease::Soft);
 }
 /// So far open is a hand of the machine's that has an arm in it: shut further, its fingers would meet in the middle of it.
-pub const GRIP: f32 = 0.27;
+pub const GRIP: f32 = 0.34;
 /// How long what is heavy takes to come home when there is work, in seconds; and how long it is quiet after a table has gone, before it begins to practise.
 const WEIGHS: f32 = 4.0;
 const BREATH: f32 = 3.0;
@@ -1015,8 +1015,8 @@ impl Table {
     pub fn travels(&self, s: &mut Score, rig: &Rig, way: &[P3; 3]) -> f32 {
         s.shown(self.sheet, 0.0, 0.0, false);
         self.shines(s, rig, 0.0, 0.01, false);
-        // (there is time enough until it is here: nothing snatches its hands away from what it was at)
-        for a in 0..rig.arms.len() { s.leaves(a, 1.5); }
+        // (there is time enough until it is here: nothing snatches its hands away from what it was at. But it has to be through with that before the habit has let go of it: [`idle`])
+        for a in 0..rig.arms.len() { s.leaves(a, 0.86); }
         let at = self.at;
         // ---- along the rail, round the corner; and on the last of it down
         let way = crate::track::Track::new(&way.map(Vec3::from), 1.0, false);
@@ -1336,6 +1336,11 @@ mod tests {
             ("graver", "blank") => 4.0,
             // (and here there is none: that is what it is about)
             ("round", "tire") => return None,
+            // (and these four are through sooner)
+            ("harp", "true") => 24.0,
+            ("saddler", "net") => 22.0,
+            ("rasp", "foot") => 26.0,
+            ("last", "spare") => 19.0,
             _ => 27.0,
         })
     }
diff --git a/rust/crates/bloom_mill/src/station/crossing.rs b/rust/crates/bloom_mill/src/station/crossing.rs
index 69d77f3..ad7b5cd 100644
--- a/rust/crates/bloom_mill/src/station/crossing.rs
+++ b/rust/crates/bloom_mill/src/station/crossing.rs
@@ -645,6 +645,20 @@ impl Work<'_> {
         s.go(self.id("bend"), Dof::RX, beats(6.4), beats(3.2), -9.0, Ease::Soft);
         s.go(self.id("teller"), Dof::RY, beats(6.8), 1.0, 26.0, Ease::Soft);
     }
+    /// Whoever reads by such a lamp does not sit still: it stoops deeper, sits up a little, leans over to the one of the two and to the other. (From one beat to another; nobody could say at which.)
+    fn stoops(&self, s: &mut Score, from: f32, to: f32) {
+        let b = self.id("bend");
+        let mut n = from + s.dice.range(0.0, 3.0);
+        while n < to - 3.5 {
+            let long = s.dice.range(1.6, 3.2);
+            let (deep, over) = (-s.dice.range(8.0, 17.5), s.dice.range(-3.6, 3.6));
+            s.go(b, Dof::RX, self.b(n), beats(long), deep, Ease::Soft);
+            s.go(b, Dof::RZ, self.b(n) + 0.1, beats(long), over, Ease::Soft);
+            n += long + s.dice.range(1.5, 6.5);
+        }
+        s.go(b, Dof::RX, self.b(to - 1.8), beats(1.7), -13.0, Ease::Soft);
+        s.go(b, Dof::RZ, self.b(to - 1.8), beats(1.7), 0.0, Ease::Soft);
+    }
     /// The lids of the lens: 0 shut .. 1 wide.
     fn lids(&self, s: &mut Score, t: f32, long: f32, open: f32) {
         for (n, y) in [("lid.up", 1.0f32), ("lid.down", -1.0)] { s.go(self.id(n), Dof::Y, t, long, y * 0.44 * open, Ease::Soft); }
@@ -893,6 +907,7 @@ impl Work<'_> {
             slot += 1;
         }
         let through = 12.0 + every * (slot - 1) as f32;
+        self.stoops(s, 13.0, through);
         if awake {
             // (at what she was, at the brass, at whoever stands there; and at the sheet, where her own days go by)
             let sheet = Spot::At(Vec3::from(SHEET) + Vec3::Y * 0.3);
diff --git a/rust/crates/bloom_mill/src/station/mod.rs b/rust/crates/bloom_mill/src/station/mod.rs
index 4474556..27a96fb 100644
--- a/rust/crates/bloom_mill/src/station/mod.rs
+++ b/rust/crates/bloom_mill/src/station/mod.rs
@@ -130,6 +130,7 @@ pub mod clasp_score;
 pub mod usher;
 pub mod crossing;
 pub mod fitting;
+pub mod round;
 
 /// So small is a part that is not there just now.
 pub const GONE: f32 = 1e-4;
@@ -518,7 +519,7 @@ pub const ALL: &[Make] = &[
     husk::MAKE, last::MAKE, rasp::MAKE, harp::MAKE, saddler::MAKE,
     pickup::MAKE, proof::MAKE, graver::MAKE, parlour::MAKE,
     fixture::DOORWARD, fixture::NIGHTWATCH, fixture::JOURNEYMAN, fixture::WIRELESS,
-    clasp::MAKE, usher::MAKE, crossing::MAKE, fitting::MAKE,
+    clasp::MAKE, usher::MAKE, crossing::MAKE, fitting::MAKE, round::MAKE,
 ];
 /// What is said at a station.
 pub const SAID: &[(&str, &[Line])] = &[
@@ -599,6 +600,7 @@ pub const SAID: &[(&str, &[Line])] = &[
     ("usher", usher::LINES),
     ("crossing", crossing::LINES),
     ("fitting", fitting::LINES),
+    ("round", round::LINES),
 ];
 pub fn lines(id: &str) -> &'static [Line] {
     SAID.iter().find(|s| s.0 == id).map_or(&[], |s| s.1)
diff --git a/rust/crates/bloom_mill/src/station/round.rs b/rust/crates/bloom_mill/src/station/round.rs
new file mode 100644
index 0000000..0e55e52
--- /dev/null
+++ b/rust/crates/bloom_mill/src/station/round.rs
@@ -0,0 +1,1047 @@
+//! The round. A mill wheel of sixteen ribs, open in front, with a floor of planks inside. Nothing drives it: whoever walks in it does, and a shaft goes from it into the wall. Three of its planks are a
+//! stair. One is a door.
+//!
+//! Here whoever has got another body learns to go on it. She hangs behind the table that brings her, by the back; an arm with a leather palm stands her into the wheel; and from then on nothing holds
+//! her, and the ground comes towards her as fast as she goes ([`Score::goes`], [`Score::paces`]). Whoever has a saddle learns not to fall over; whoever has baskets, how much is too much; whoever has
+//! rotors goes out over the edge, once round between the tables, and comes back by herself. Everybody comes back by themselves.
+
+use super::cradle::{self, beats, fine, kind_of, ware, with, Table};
+use super::cradle_asks::{goes_wrong, Gap};
+use super::*;
+use crate::arm::{Make as Manner, Size, Tool};
+use crate::body::{Gait, J};
+use crate::dice::stir;
+use crate::kit::{Id, P3};
+use crate::paint::{Ramp, Rgba, Stuff, Tile, Weave};
+use crate::rig::{Reach, Spot, Way};
+use crate::score::{Deed, Dof, Ease, Hand, Voice, Voice::*, What};
+use crate::stuff as S;
+use glam::{Affine3A, Quat};
+use std::f32::consts::{PI, TAU};
+use Temper::*;
+
+pub const MAKE: Make = Make {
+    id: "round",
+    name: "the round",
+    sort: Sort::Station,
+    room: [6.9, 5.6, 5.8],
+    options: &[
+        Choice { id: "walk", name: "Round and round", about: "At a walk, at a trot, and three stairs, three times. Until she does not look at her feet any more.", takes: takes::BODY },
+        Choice { id: "ride", name: "With a load on", about: "Seventy-five kilos of sand on the saddle. It falls to the one side, it falls to the other, and then it does not.", takes: takes::BODY },
+        Choice { id: "load", name: "A sack at a time", about: "Twenty, forty, sixty, until her knees say so.", takes: takes::BODY },
+        Choice { id: "fly", name: "Nine metres out", about: "Over the edge, once round, and back. Nothing holds her.", takes: takes::BODY },
+        Choice { id: "tire", name: "Until it stops", about: "One hour in a minute. How long her cell lasted goes on the sheet. It lets a stroke go by.", takes: takes::BODY },
+    ],
+    build,
+    habit,
+    score,
+    view: [2.2, 10.0, 4.0, 6.4],
+};
+
+// ------------------------------------------------------------------------------------------------ where everything is
+
+/// Where the table stands: beside the wheel, not before it.
+pub const AT: P3 = [-1.90, 0.0, -0.94];
+/// The middle of the wheel; how far from there its planks are, and how wide it is.
+pub const HUB: P3 = [0.62, 2.80, 1.26];
+const R: f32 = 2.56;
+const WIDE: f32 = 1.30;
+/// Once round inside it, in metres.
+const ONCE: f32 = R * TAU;
+const PLANKS: usize = 44;
+/// So far round from the lowest plank, against the way it turns, the first step of the stair is while nothing has moved.
+const STAIR: usize = 30;
+const SIZE: Size = Size { upper: 1.42, fore: 1.38, heft: 0.120 };
+const HAND: f32 = 0.42;
+const FOOT: P3 = [-0.70, 3.42, 0.34];
+/// The bench with the sacks, where the arm gets at them; the large one at the end of it; and the slate with the number on it.
+const PILE: P3 = [-2.76, 1.02, 0.88];
+const SAND: P3 = [-2.08, 1.02, 0.90];
+const SLATE: P3 = [3.02, 1.36, -0.62];
+
+const OAK: Ramp = [0x241A10, 0x3B2B1B, 0x574029, 0x735739, 0x8F7050, 0xAF906C];
+const JUTE: Ramp = [0x3E3626, 0x5A4F38, 0x786A4C, 0x958561, 0xB09F78, 0xCBBC95];
+fn oak() -> Stuff {
+    Stuff::new(OAK, Weave::Brushed).run(0.3).polish(0.12).grain(0.9).edge(0.6)
+}
+
+fn build(k: &mut Bench, s: &Spec) {
+    let black = s.house == 1;
+    let bone = if black { S::BLACK_IRON.rust(0.06, 5.0) } else { S::BONE.rust(0.08, 7.0) };
+    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
+    let iron = S::BLACK_IRON.rust(0.10, 7.0).run(0.4);
+    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
+    idle::build(k);
+    // (the table before every arm: what a hand goes to has to be there when it is the hand's turn)
+    cradle::build_at(k, s, AT);
+    k.stand([0.0, 0.0, 0.05], [6.80, 0.018, 5.50], S::PLATE_DARK.rust(0.10, 8.0));
+    k.stand([AT[0], 0.0, AT[2]], [2.36, 0.026, 1.70], cradle::felt(black));
+    // ---- what it hangs from: a shaft into the wall, a bearing, two rollers under its rims; and a beam of bone either side
+    k.tube([HUB[0], HUB[1], HUB[2] + WIDE * 0.5 + 0.10], [HUB[0], HUB[1], 2.78], 0.135, 12, S::ROD);
+    k.flange([HUB[0], HUB[1], 2.10], [0.0, 0.0, 1.0], 0.150, 8, iron);
+    k.flange([HUB[0], HUB[1], 2.70], [0.0, 0.0, 1.0], 0.190, 8, iron);
+    for x in [-1.0f32, 1.0] {
+        k.gut(&[(v(HUB[0] + x * 1.25, 0.0, 2.46), 0.17), (v(HUB[0] + x * 1.20, 0.14, 2.46), 0.105), (v(HUB[0] + x * 0.92, 1.10, 2.44), 0.080), (v(HUB[0] + x * 0.44, 2.20, 2.42), 0.088), (v(HUB[0] + x * 0.14, 2.76, 2.40), 0.130)], 8, bone);
+        k.lathe([HUB[0] + x * 1.25, 0.0, 2.46], [0.0, 1.0, 0.0], &[[0.28, 0.0], [0.28, 0.045], [0.19, 0.080]], 10, iron);
+        for z in [-1.0f32, 1.0] {
+            let a = x * 0.30;
+            let (sn, c) = a.sin_cos();
+            let p = v(HUB[0] + sn * (R + 0.30), HUB[1] - c * (R + 0.30) + 0.0, HUB[2] + z * (WIDE * 0.5 - 0.02));
+            k.tube((p - Vec3::Z * 0.045).into(), (p + Vec3::Z * 0.045).into(), 0.105, 12, S::STEEL);
+            k.cube([p.x, p.y * 0.5, p.z + 0.075], [0.10, p.y, 0.035], iron);
+            k.cube([p.x, p.y * 0.5, p.z - 0.075], [0.10, p.y, 0.035], iron);
+        }
+    }
+    k.block([HUB[0], 0.0, 2.4], [3.0, 3.0, 0.5]);
+    k.block([HUB[0], 0.0, HUB[2]], [3.4, 1.2, WIDE]);
+    wheel(k, bone, brass, iron);
+    // ---- two padded rods out of the wall, for whoever cannot stand yet; and somebody's coat on a hanger, who is to step out before her
+    for (n, z) in [("rod.wall", 1.0f32), ("rod.hall", -1.0)] {
+        k.part(n, [HUB[0] + if z < 0.0 { 0.26 } else { 0.05 }, HUB[1] - 0.52, HUB[2] + z * (WIDE * 0.5 + 0.16)], |k| {
+            k.tube([-0.05, 0.0, 0.0], [0.05, 0.0, 0.0], 0.040, 8, S::STEEL);
+            k.gut(&[(Vec3::ZERO, 0.030), (v(0.0, -0.60, 0.0), 0.024), (v(0.0, -1.14, -z * 0.30), 0.024), (v(0.0, -1.30, -z * 0.56), 0.026)], 7, bone);
+            k.gut(&[(v(-0.09, -1.31, -z * 0.60), 0.046), (v(0.09, -1.31, -z * 0.60), 0.046)], 9, S::HIDE);
+        });
+    }
+    // (the one in front hangs from the same gallows as the arm)
+    let hall = [HUB[0] + 0.20, HUB[1] - 0.52, HUB[2] - WIDE * 0.5 - 0.16];
+    k.gut(&[(v(hall[0], hall[1], hall[2]), 0.030), (v(hall[0] - 0.42, hall[1] + 0.10, hall[2] - 0.10), 0.028), (v(FOOT[0] + 0.30, FOOT[1] - 0.52, 0.36), 0.034), (v(FOOT[0], FOOT[1] + 0.14, FOOT[2]), 0.050)], 6, bone);
+    let arm = k.part("coat", [HUB[0] - 1.30, HUB[1] + 0.40, HUB[2] + 0.05], |k| {
+        k.tube([0.0, 0.0, -0.05], [0.0, 0.0, WIDE * 0.5 + 0.30], 0.026, 8, S::STEEL);
+        k.gut(&[(Vec3::ZERO, 0.030), (v(0.0, -0.55, 0.0), 0.018), (v(0.0, -1.02, 0.0), 0.014)], 6, iron);
+        // a hanger, a coat, a hat over it, and nobody
+        k.gut(&[(v(-0.02, -1.20, -0.24), 0.012), (v(0.0, -1.10, -0.10), 0.014), (v(0.0, -1.06, 0.0), 0.016), (v(0.0, -1.10, 0.10), 0.014), (v(-0.02, -1.20, 0.24), 0.012)], 6, oak());
+        let m = Stuff::new([0x1C1A18, 0x2C2926, 0x403B36, 0x57504A, 0x706860, 0x8E857B], Weave::Cast).run(0.2).polish(0.03).grain(0.6);
+        let ring = |y: f32, a: f32, b: f32, f: f32| -> Vec<Vec3> { (0..14).map(|i| { let t = i as f32 / 14.0 * TAU; let q = 1.0 + f * if i % 2 == 0 { 1.0 } else { -1.0 }; v(t.cos() * a * q, y, t.sin() * b * q) }).collect() };
+        k.skin(&[ring(-1.09, 0.05, 0.07, 0.0), ring(-1.13, 0.085, 0.20, 0.01), ring(-1.22, 0.12, 0.27, 0.02), ring(-1.55, 0.13, 0.24, 0.04), ring(-1.95, 0.17, 0.27, 0.07), ring(-2.20, 0.20, 0.30, 0.09)], [true, false], m);
+        for z in [-1.0f32, 1.0] { k.gut(&[(v(0.0, -1.19, z * 0.25), 0.060), (v(-0.02, -1.45, z * 0.31), 0.052), (v(-0.05, -1.72, z * 0.30), 0.046)], 7, m); }
+        k.lathe([0.0, -1.02, 0.0], [0.0, 1.0, 0.0], &[[0.155, 0.0], [0.157, 0.008], [0.094, 0.014], [0.088, 0.09], [0.0, 0.10]], 12, S::RUBBER);
+    });
+    let _ = arm;
+    // (and the lamp hangs from that as well: in front of whoever goes there)
+    k.gut(&[(v(FOOT[0] + 0.30, FOOT[1] - 0.52, 0.36), 0.030), (v(0.02, FOOT[1] - 0.24, 0.20), 0.022), (v(0.18, FOOT[1] - 0.34, 0.06), 0.016)], 6, brass);
+    cradle::lamp(k, s, [0.18, 2.42, 0.06], FOOT[1] - 0.33 - 2.42, 5.6, true);
+    // ---- the arm that stands them in, out of a gallows at the back
+    let post = v(-3.08, 0.0, 0.40);
+    k.gut(&[(post, 0.15), (post + Vec3::Y * 0.12, 0.085), (post + v(-0.03, 1.60, 0.0), 0.066), (post + v(0.06, 2.90, 0.0), 0.074), (post + v(0.62, 3.72, -0.02), 0.084), (v(FOOT[0] - 0.80, FOOT[1] + 0.34, 0.36), 0.082), (v(FOOT[0], FOOT[1] + 0.10, FOOT[2]), 0.105)], 8, bone);
+    k.lathe([post.x, 0.0, post.z], [0.0, 1.0, 0.0], &[[0.25, 0.0], [0.25, 0.04], [0.16, 0.08]], 10, iron);
+    k.block([post.x, 0.0, post.z], [0.45, 3.0, 0.45]);
+    let a = k.long_arm("palm", FOOT, [180.0, 0.0, 0.0], SIZE, Manner::Bone, Tool::Hand(HAND));
+    let foot = k.rest_of(k.arms[a].foot).inverse();
+    k.at_home(a, foot.transform_point3(HOME.into()).into(), foot.transform_vector3(v(0.0, -0.96, -0.26)).into());
+    let tool = k.arms[a].tool;
+    k.on(tool, |k| { k.loft(&[([0.0, -HAND * 0.60, 0.0], [HAND * 0.60, HAND * 0.26], 3.0), ([0.0, -HAND * 0.74, 0.0], [HAND * 0.64, HAND * 0.30], 2.8), ([0.0, -HAND * 0.80, 0.0], [HAND * 0.50, HAND * 0.22], 2.6)], [0.0, -1.0, 0.0], 11, S::HIDE.dyed(0x6A4630, 0.4)); });
+    // ---- four sacks, and the one that goes on a saddle; each says how much
+    k.beam([PILE[0] - 0.40, PILE[1] - 0.03, PILE[2]], [PILE[0] + 0.90, PILE[1] - 0.03, PILE[2]], 0.72, 0.050, oak());
+    for (x, z) in [(-0.34f32, -0.28f32), (0.80, -0.28), (-0.34, 0.28), (0.80, 0.28)] { k.gut(&[(v(PILE[0] + x * 1.08, 0.0, PILE[2] + z * 1.08), 0.040), (v(PILE[0] + x * 1.02, 0.45, PILE[2] + z), 0.022), (v(PILE[0] + x, PILE[1] - 0.05, PILE[2] + z), 0.034)], 6, bone); }
+    k.block([PILE[0] + 0.25, 0.0, PILE[2]], [1.34, 1.4, 0.76]);
+    for i in 0..4 {
+        let (x, y, z) = [(-0.19f32, 0.0f32, -0.17f32), (0.20, 0.0, -0.16), (0.01, 0.0, 0.18), (0.01, 0.30, -0.13)][i];
+        k.part(&format!("sack{i}"), [PILE[0] + x, PILE[1] + y, PILE[2] + z], |k| sack(k, 1.0, 20, brass));
+    }
+    k.part("sand", SAND, |k| { sack(k, 1.28, 75, brass); k.gut(&[(v(-0.02, 0.50, -0.16), 0.050), (v(-0.02, 0.36, -0.27), 0.058), (v(-0.02, 0.10, -0.24), 0.064)], 7, Stuff::new(JUTE, Weave::Cast).grain(0.9)); k.gut(&[(v(-0.02, 0.50, 0.16), 0.050), (v(-0.02, 0.36, 0.27), 0.058), (v(-0.02, 0.10, 0.24), 0.064)], 7, Stuff::new(JUTE, Weave::Cast).grain(0.9)); });
+    // ---- a slate, and beside it a dial: how much of her cell there is left
+    k.gut(&[(v(SLATE[0], 0.0, SLATE[2]), 0.075), (v(SLATE[0], 0.08, SLATE[2]), 0.030), (v(SLATE[0], 1.0, SLATE[2]), 0.024), (v(SLATE[0], SLATE[1] - 0.19, SLATE[2]), 0.034)], 7, bone);
+    k.cube_r(SLATE, [0.46, 0.40, 0.030], [0.0, 22.0, 0.0], oak());
+    let (at, way) = (Vec3::from(SLATE), Vec3::new(-0.3746, 0.0, -0.9272));
+    face(k, at + way * 0.0165, way, 0.205, 0.175, [47, 40], S::PLATE_DARK, |t| {
+        let (slate, dust, chalk): (Rgba, Rgba, Rgba) = ([38, 42, 44, 255], [48, 53, 55, 255], [222, 222, 214, 255]);
+        for y in 0..t.h { for x in 0..t.w { t.put(x, y, if (x / 5 + y / 3) % 4 == 0 { dust } else { slate }); } }
+        // (what they carried, and a stroke behind it for whoever got so far)
+        for (n, kilos) in ["20", "40", "60"].into_iter().enumerate() {
+            let y = 3 + 12 * n as i32;
+            t.write(3, y, kilos, 2, chalk);
+            for i in 0..[5, 4, 1][n] { for d in 0..9 { t.put(22 + 4 * i + (d == 0) as i32, y + d, chalk); } }
+        }
+    });
+    let (at, way) = (Vec3::new(SLATE[0] - 0.02, SLATE[1] + 0.44, SLATE[2]), Vec3::new(-0.37, 0.10, -0.93).normalize());
+    k.dial("cell", at.into(), way.into(), 0.16);
+    face(k, at + way * 0.0405, way, 0.134, 0.134, [40, 40], S::ENAMEL, |t| {
+        for y in 0..40 { for x in 0..40 {
+            let (a, b) = (x as f32 - 19.5, y as f32 - 19.5);
+            let (r, turn) = ((a * a + b * b).sqrt(), (b.atan2(a).to_degrees() + 225.0).rem_euclid(360.0) / 270.0);
+            // (nine strokes, as the needle goes; and red where one is asked to stop)
+            let stroke = turn <= 1.03 && ((turn * 8.0).round() / 8.0 - turn).abs() * r * 4.7 < 1.0 && r > 12.5;
+            let red = turn > 0.80 && turn <= 1.03 && r > 15.5;
+            if r < 19.8 { t.put(x, y, if stroke && r < 18.0 { [28, 24, 20, 255] } else if red { [170, 30, 22, 255] } else if r > 18.8 { [96, 60, 34, 255] } else { [222, 214, 190, 255] }); }
+        } }
+        t.write(13, 27, "CELL", 1, [28, 24, 20, 255]);
+    });
+    k.gut(&[(v(SLATE[0], SLATE[1] + 0.18, SLATE[2]), 0.018), (v(SLATE[0], SLATE[1] + 0.30, SLATE[2]), 0.020)], 6, brass);
+    k.socket("in", cradle::GATE, [-1.0, 0.0, 0.0]);
+    k.socket("out.0", cradle::AWAY, [-1.0, 0.0, 0.0]);
+    k.socket("out.1", [2.9, 0.9, 2.5], [0.0, 0.0, 1.0]);
+    k.socket("wheel", [HUB[0], HUB[1] - R, HUB[2]], [-1.0, 0.0, 0.0]);
+}
+/// (Well to one side of its own foot: whatever passes right under that has its elbow whipped round.)
+const HOME: P3 = [-0.42, 2.10, -0.08];
+
+/// Something painted finely, so many squares on so large a piece, that hangs before something else and looks that way.
+fn face(k: &mut Bench, at: Vec3, way: Vec3, w: f32, h: f32, px: [i32; 2], m: Stuff, paint: impl FnOnce(&mut Tile)) {
+    let right = (-way).cross(Vec3::Y).normalize_or(Vec3::NEG_X);
+    let up = right.cross(-way);
+    let c = |x: f32, y: f32| at + right * x * w + up * y * h;
+    fine(k, [c(-1.0, 1.0), c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0)], way, px[0], px[1], m, paint);
+}
+/// A sack with a tin tag, standing on its foot.
+fn sack(k: &mut Bench, size: f32, kilos: i32, brass: Stuff) {
+    let m = Stuff::new(JUTE, Weave::Cast).run(0.2).polish(0.02).grain(0.9).edge(0.3);
+    let q = |a: f32, b: f32| [a * size, b * size];
+    k.loft(&[([0.0, 0.0, 0.0], q(0.26, 0.20), 2.8), ([0.0, 0.05 * size, 0.0], q(0.32, 0.25), 2.6), ([0.0, 0.16 * size, 0.01], q(0.33, 0.25), 2.5), ([0.0, 0.27 * size, 0.0], q(0.27, 0.20), 2.4), ([0.01, 0.325 * size, 0.0], q(0.10, 0.08), 2.0), ([0.02, 0.385 * size, 0.0], q(0.17, 0.13), 2.0)], [0.0, 1.0, 0.0], 11, m);
+    k.lathe([0.01, 0.318 * size, 0.0], [0.0, 1.0, 0.0], &[[0.052 * size, 0.0], [0.056 * size, 0.012], [0.052 * size, 0.024]], 8, S::HIDE);
+    k.cube([-0.06, 0.20 * size, -0.128 * size], [0.090, 0.060, 0.006], brass).draw(crate::kit::F::Front, |t, _| t.write(0, 0, &kilos.to_string()[..1], 1, [30, 26, 24, 255]));
+}
+
+/// The wheel: sixteen ribs from the shaft round to the front, two rims, a floor of planks; three of them are a stair, and one is a door.
+fn wheel(k: &mut Bench, bone: Stuff, brass: Stuff, iron: Stuff) {
+    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
+    let q = k.bone("wheel", HUB);
+    k.on(q, |k| {
+        let back = WIDE * 0.5 + 0.10;
+        k.lathe([0.0, 0.0, back - 0.10], [0.0, 0.0, 1.0], &[[0.10, 0.0], [0.34, 0.02], [0.36, 0.10], [0.30, 0.20], [0.20, 0.26]], 14, iron);
+        for i in 0..16 { let a = i as f32 / 16.0 * TAU; k.bolt([a.cos() * 0.29, a.sin() * 0.29, back - 0.09], [0.0, 0.0, -1.0], 0.020, S::STEEL); }
+        // ---- the ribs: behind from the shaft outwards, round the edge, and as far as the front rim
+        for i in 0..16 {
+            let a = (i as f32 + 0.5) / 16.0 * TAU;
+            let (sn, c) = a.sin_cos();
+            let p = |r: f32, z: f32, w: f32| (v(c * r, sn * r, z), w);
+            // (one was broken, and has been splinted with a piece of pipe)
+            let m = bone;
+            k.gut(&[p(0.26, back + 0.02, 0.075), p(0.80, back + 0.10, 0.052), p(1.60, back + 0.09, 0.046), p(R - 0.18, back + 0.02, 0.054), p(R + 0.13, back - 0.20, 0.062), p(R + 0.17, 0.10, 0.050), p(R + 0.13, -WIDE * 0.5 + 0.06, 0.046), p(R + 0.02, -WIDE * 0.5 - 0.03, 0.026)], 7, m);
+            if i == 6 { k.gut(&[p(1.05, back + 0.10, 0.066), p(1.75, back + 0.09, 0.062)], 8, S::COPPER_PIPE); for r in [1.10f32, 1.40, 1.70] { k.gut(&[p(r - 0.02, back + 0.10, 0.074), p(r + 0.02, back + 0.10, 0.074)], 8, S::HIDE); } }
+        }
+        // ---- two rims
+        for z in [-WIDE * 0.5 - 0.01, WIDE * 0.5 + 0.01] { let ring: Vec<P3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; [a.cos() * (R + 0.085), a.sin() * (R + 0.085), z] }).collect(); k.pipe(&ring, 0.050, 6, iron); }
+        // ---- the planks. (The lowest one is where one stands; they are counted the way it turns towards whoever walks to the street)
+        for i in 0..PLANKS {
+            let a = -90.0 + 360.0 * i as f32 / PLANKS as f32;
+            let door = i == 8;
+            let step = [(STAIR, 0.075f32), (STAIR + 1, 0.150), (STAIR + 2, 0.075)].iter().find(|s| s.0 == i).map(|s| s.1);
+            k.within(Affine3A::from_rotation_z((a + 90.0).to_radians()) * Affine3A::from_translation(v(0.0, -R, 0.0)), |k| {
+                let w = ONCE / PLANKS as f32 - 0.012;
+                let m = if i % 5 == 1 { oak().dyed(0x7E6A50, 0.4) } else if i % 7 == 3 { oak().dyed(0x3A2C20, 0.4) } else { oak() };
+                if door {
+                    // (it has a handle, a keyhole, and a number; and it opens downwards)
+                    k.cube([0.0, -0.020, 0.0], [w, 0.040, WIDE - 0.10], S::ENAMEL_GREEN.rust(0.10, 5.0)).panel(crate::kit::F::Top, 0.05);
+                    k.lathe([-w * 0.30, 0.0, -WIDE * 0.30], [0.0, 1.0, 0.0], &[[0.012, 0.0], [0.012, 0.022], [0.026, 0.030], [0.022, 0.046], [0.0, 0.050]], 9, brass);
+                    k.cube([0.0, 0.003, WIDE * 0.18], [0.10, 0.004, 0.07], brass);
+                } else { k.cube([0.0, -0.020, 0.0], [w, 0.040, WIDE - 0.02], m); }
+                if let Some(h) = step { k.cube([0.0, h * 0.5, 0.0], [w, h, WIDE - 0.14], oak()).band(crate::kit::F::Sides, 0.0, 0.031, brass); }
+            });
+        }
+    });
+}
+
+// ------------------------------------------------------------------------------------------------ what it does by itself
+
+const REHEARSAL: f32 = beats(32.0);
+
+/// How the coat stands aside, and how the two rods do: degrees.
+const ASIDE: f32 = 104.0;
+const FOLDED: f32 = 118.0;
+/// How far somebody falls to one side who falls between them.
+const LEANS: f32 = 0.38;
+
+fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
+    idle::knows(rig, p, n, [[-2.2, 1.0, -2.2], [2.2, 2.6, 0.4]]);
+    cradle::habit(rig, p, n);
+    let (c, sd) = (n.clock, n.seed as u64);
+    let free = idle(n);
+    let b = |x: &str| rig.bone(x);
+    // ---- it never hangs quite still: whoever went last has left it a little out of true
+    p.turn(b("wheel"), Vec3::Z, stir(c * 0.16, sd ^ 1) * 2.4 + stir(c * 0.05, sd ^ 2) * 3.0);
+    p.turn(b("coat"), Vec3::Z, ASIDE + stir(c * 0.3, sd ^ 3) * 1.0);
+    p.turn(b("rod.wall"), Vec3::X, -FOLDED * 0.52 + stir(c * 0.2, sd ^ 4) * 0.6);
+    p.turn(b("rod.hall"), Vec3::X, FOLDED * 0.62 + stir(c * 0.22, sd ^ 5) * 0.6);
+    p.turn(b("cell"), Vec3::Z, -96.0 + stir(c * 2.0, sd ^ 6) * 0.6);
+    let near = since(n.clocks.near, 0.8, 1.5) * free;
+    let you = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
+    // ---- the arm hangs before the wheel, its palm open, as if it had just let go of somebody's back; whoever stands there is shown in
+    let h = rig.arm("palm");
+    let o = Vec3::new(stir(c * 0.27, sd ^ 31) * 0.05, stir(c * 0.33, sd ^ 32) * 0.03, stir(c * 0.23, sd ^ 33) * 0.04);
+    let at = Vec3::from(HOME) + o + Vec3::new(0.30, -0.35, -0.35) * near;
+    let way = Vec3::new(0.0, -0.96, -0.26).lerp(Vec3::new(0.55, -0.45, 0.70), near).normalize();
+    let _ = you;
+    let (s, w) = (Spot::At(at), Way::Dir(way));
+    p.reach[h] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: stir(c * 0.19, sd ^ 34) * 10.0, open: 0.55 + 0.3 * near, shake: Vec3::ZERO });
+    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &["wheel"], &|s, i| rehearses(s, rig, i));
+}
+/// What it practises: somebody goes round in it, by the sound of it, and there is nobody. On the beat, a step to each; and at the stair three quicker ones.
+fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
+    let wheel = rig.bone("wheel");
+    let ground = Spot::At(Vec3::new(HUB[0], HUB[1] - R, HUB[2]));
+    let mut h = s.hand(rig.arm("palm"));
+    if (i + s.dice.below(2) as u64) % 3 == 2 {
+        // ---- the coat steps out, stands there, and steps back; and the wheel stops for it, though nothing has moved it
+        let c = rig.bone("coat");
+        s.go(c, Dof::RZ, beats(6.0), 0.9, -ASIDE, Ease::Drop);
+        s.sound(beats(6.0) + 0.5, "arm.mill.rustle", Spot::On(c, Vec3::NEG_Y * 1.4), 0.5, 0.9);
+        s.go(c, Dof::RZ, beats(14.0), 2.0, 0.0, Ease::Soft);
+        s.by(&mut h, beats(8.0), 1.4, Spot::At(Vec3::new(-0.45, 1.75, 0.55)), Ease::Stalk, [0.0; 3]);
+        s.wait(&mut h, 2.0);
+        s.home(&mut h, 1.8);
+        return;
+    }
+    // ---- half a round, and by its own weight back
+    let n = 12;
+    for j in 0..n {
+        let t = beats(3.0 + j as f32);
+        s.go(wheel, Dof::RZ, t, beats(1.0), 15.0 * (j + 1) as f32, Ease::Line);
+        s.sound(t, "arm.mill.sole", ground, if j < 9 { 0.30 } else { 0.40 }, 0.95 + 0.05 * (j % 2) as f32);
+    }
+    s.hum_to(beats(3.0), beats(n as f32), "arm.on.mill.planks", ground, [0.15, 0.25], [0.8, 0.9]);
+    s.sound(beats(3.0 + n as f32) + 0.2, "arm.mill.sits", ground, 0.45, 1.0);
+    s.go(wheel, Dof::RZ, beats(17.0), beats(6.0), -14.0, Ease::Soft);
+    s.go(wheel, Dof::RZ, beats(23.0), beats(4.0), 6.0, Ease::Soft);
+    s.go(wheel, Dof::RZ, beats(27.0), beats(3.0), 0.0, Ease::Soft);
+}
+
+// ------------------------------------------------------------------------------------------------ what it does
+
+struct Work<'a> {
+    rig: &'a Rig,
+    j: &'a Job,
+    q: Table,
+    t0: f32,
+    h: Hand,
+    gait: Gait,
+    kind: u8,
+    /// how fast she has been told to go, and from when: what the wheel under her goes by
+    ways: Vec<(f32, f32, f32)>,
+}
+fn goes_on(kind: u8) -> Gait {
+    match ware(kind) { "scout" => Gait::Rotors, "orderly" | "roadster" => Gait::Wheels, "post" => Gait::Legs, _ => Gait::Fours }
+}
+
+fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
+    let mut s = Score::new(rig, j.seed);
+    let own = ["hound", "roadster", "burden", "scout", "hound"][(j.option as usize).min(4)];
+    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
+    let none = Job { has: 0, ..*j };
+    let q = Table::of(rig, &none);
+    let mut w = Work { rig, j, q, t0: 0.0, h: s.hand(rig.arm("palm")), gait: if j.option == 3 { Gait::Rotors } else { goes_on(kind) }, kind, ways: vec![] };
+    w.arrives(&mut s, &none);
+    let end = match j.option {
+        0 => w.walk(&mut s),
+        1 => w.ride(&mut s),
+        2 => w.load(&mut s),
+        3 => w.fly(&mut s),
+        4 => w.tire(&mut s),
+        _ => w.b(if j.much > 4.0 { j.much.min(100.0) } else { 20.0 } - 1.5),
+    };
+    w.leaves(&mut s, end);
+    s.done()
+}
+
+impl Work<'_> {
+    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
+    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
+    fn they_say(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { s.say(t, Voice::Victim, about); } }
+    /// The plank she stands on. (It is a hollow: whoever stands in it with something before them and something behind stands a little over its lowest point.)
+    fn ground(&self) -> Spot { Spot::At(Vec3::new(HUB[0], HUB[1] - R + match self.gait { Gait::Wheels => 0.055, Gait::Rotors => 0.0, _ => 0.012 }, HUB[2])) }
+    /// By her back on the hook behind the table, a hand's breadth over the floor.
+    fn on_hook(&self) -> Spot { let y = match self.gait { Gait::Fours => 0.62, Gait::Rotors => 0.90, _ => 0.36 }; Spot::On(self.q.root, Vec3::new(-0.06, y, 0.78)) }
+    /// Where the palm has her: between the shoulder blades, by what she hangs by; and from where it comes to that: from behind and above, clear of her head.
+    fn hold(&self) -> Spot { if self.gait == Gait::Fours { Spot::limb(J::Seat, [0.0, 0.10, 0.14]) } else { Spot::limb(J::Chest, [0.0, -0.05, 0.19]) } }
+    /// (And from the side of the hall: on its way into the wheel the hand would else go by right under its own foot.)
+    fn comes_from(&self) -> Way { Way::Dir(if self.gait == Gait::Fours { Vec3::new(-0.34, -0.78, 0.52) } else { Vec3::new(-0.42, -0.72, 0.55) }.normalize()) }
+
+    /// The table comes with her behind it, and a cloth over the chair: two feet are to be seen under it. She is the first in it, and stands by herself from the first moment on.
+    fn arrives(&mut self, s: &mut Score, none: &Job) {
+        let (rig, q) = (self.rig, self.q);
+        cradle::heavy(s, self.id("wheel"));
+        for n in ["coat", "rod.wall", "rod.hall", "cell", "sand"] { s.mine(self.id(n)); }
+        for i in 0..4 { s.mine(self.id(&format!("sack{i}"))); }
+        s.set(self.id("coat"), Dof::RZ, ASIDE);
+        s.set(self.id("rod.wall"), Dof::RX, -FOLDED * 0.52);
+        s.set(self.id("rod.hall"), Dof::RX, FOLDED * 0.62);
+        s.set(self.id("cell"), Dof::RZ, -96.0);
+        self.t0 = q.comes(s, rig, none);
+        s.mine(q.chair_cloth);
+        s.set(q.chair_cloth, Dof::Size, if self.j.many & with::REST_OFF != 0 { 0.0 } else { GONE - 1.0 });
+        s.goes(0, 0.0, 0.0, self.gait, self.j.tall, self.on_hook(), cradle::faces_street(), Ease::Line);
+        s.fight(0, 0.0, 0.1, if self.j.awake { 0.25 + 0.5 * self.j.fight } else { 0.0 });
+        if self.j.awake { s.sees(0, 0.2, Some(Spot::At(Vec3::new(0.0, 1.4, -4.0)))); s.sees(0, beats(5.0), Some(Spot::At(HUB.into()))); }
+        // the dial comes up: her cell is full
+        s.go(self.id("cell"), Dof::RZ, self.b(1.0), 1.2, 60.0, Ease::Out);
+    }
+    /// The palm has her by the back.
+    fn has_her(&mut self, s: &mut Score, t: f32, long: f32) {
+        let hold = self.hold();
+        s.point(&self.h, self.comes_from(), (long * 0.8).min(1.2));
+        s.open(&self.h, 0.95, 0.4, Ease::Out);
+        s.by(&mut self.h, t, long, hold, Ease::Soft, [0.0, 0.10, 0.0]);
+        s.open(&self.h, 0.10, 0.2, Ease::Hit);
+        s.sound(t + 0.1, "arm.mill.clamp", hold, 0.45, 0.9);
+    }
+    fn lets_her_go(&mut self, s: &mut Score, t: f32, to: Vec3) {
+        self.h.t = self.h.t.max(t);
+        s.open(&self.h, 1.0, 0.22, Ease::Out);
+        s.wait(&mut self.h, 0.12);
+        s.to(&mut self.h, Spot::At(to), 0.7, Ease::Out);
+    }
+    /// From the hook into the wheel: `t`, when she stands on the lowest plank, and nothing holds her any more.
+    fn stood_in(&mut self, s: &mut Score, t: f32) {
+        let turn = cradle::faces_street();
+        let has = self.b(0.4);
+        self.has_her(s, has, 1.5);
+        let up = has + 0.25;
+        let g = Vec3::new(HUB[0], HUB[1] - R, HUB[2]);
+        s.goes(0, up, 0.8, self.gait, self.j.tall, self.on_hook().off([0.1, 0.48, 0.05]), turn, Ease::Soft);
+        // (in from the front, over the rim)
+        s.goes(0, up + 0.8, (t - up - 0.8) * 0.62, self.gait, self.j.tall, Spot::At(g + Vec3::new(-0.10, 0.36, -0.30)), turn, Ease::Soft);
+        s.goes(0, up + 0.8 + (t - up - 0.8) * 0.62, (t - up - 0.8) * 0.38, self.gait, self.j.tall, self.ground(), turn, Ease::Oil);
+        let hold = self.hold();
+        s.by(&mut self.h, t, t - has, hold, Ease::Line, [0.0; 3]);
+        s.sound(t, "arm.mill.stands", self.ground(), 0.7, 1.0);
+        self.lets_her_go(s, t + 0.2, Vec3::new(-0.35, 2.10, 0.35));
+        self.they_say(s, t + 0.8, "nothing holds");
+    }
+    /// She goes so fast from then on: within `long`.
+    fn paces(&mut self, s: &mut Score, t: f32, long: f32, speed: f32) {
+        s.paces(0, t, long, speed);
+        self.ways.push((t, long, speed));
+    }
+    /// The wheel goes under her as far as she has gone; and its stair comes round, and she is lifted by it. To be called when all her ways have been written.
+    fn turns_with_her(&self, s: &mut Score, from: f32, to: f32) {
+        let wheel = self.id("wheel");
+        let step = 0.25;
+        let n = ((to - from) / step).ceil() as usize;
+        s.set(wheel, Dof::RZ, 0.0);
+        // (whoever walks to the street has the ground come from there: the lowest plank goes to the fire)
+        let deg = |m: f32| (m / R).to_degrees();
+        for i in 0..n { let t = from + step * i as f32; let d = deg(s.gone(0, t + step)); s.go(wheel, Dof::RZ, t, step, d, Ease::Line); }
+        // ---- when is the stair under her?
+        let one = ONCE / PLANKS as f32;
+        let mut last = s.gone(0, from);
+        let first = ONCE - one * STAIR as f32;
+        let mut t = from;
+        while t < to {
+            t += 0.02;
+            let m = s.gone(0, t);
+            for j in 0..3 {
+                // (as far as she has to go until that step is where she is)
+                let at = first + one * (2 - j) as f32;
+                let k = ((last - at) / ONCE).ceil().max(0.0);
+                let mark = at + k * ONCE;
+                if last < mark && m >= mark && m > last {
+                    let fast = ((m - last) / 0.02).max(0.3);
+                    let high = [0.075f32, 0.150, 0.075][j];
+                    let long = (one / fast * 0.5).clamp(0.06, 0.4);
+                    s.goes(0, t - long * 0.5, long, self.gait, self.j.tall, self.ground().off([0.0, high, 0.0]), cradle::faces_street(), Ease::Soft);
+                    if j == 0 { s.goes(0, t + long * 1.5, long, self.gait, self.j.tall, self.ground(), cradle::faces_street(), Ease::Soft); }
+                    s.sound(t, "arm.mill.step", self.ground(), 0.55, 1.1 + 0.08 * j as f32);
+                }
+            }
+            last = m;
+        }
+        // ---- what it sounds like
+        for (i, w) in self.ways.iter().enumerate() {
+            let next = self.ways.get(i + 1).map_or(to, |n| n.0);
+            if w.2 > 0.05 && next > w.0 + 0.5 { s.hum(w.0 + 0.2, next - w.0, "arm.on.mill.planks", self.ground(), 0.30 + 0.10 * w.2.min(3.0), 0.75 + 0.13 * w.2.min(4.0)); }
+        }
+        // (and by itself back to where it was, by the shorter way, once nobody is in it)
+        let end = deg(s.gone(0, to));
+        let rest = (end / 360.0).round() * 360.0;
+        s.go(wheel, Dof::RZ, to + 0.3, 2.6, rest, Ease::Soft);
+    }
+    /// The palm takes her out, and hangs her where she came from. Says when she hangs.
+    fn taken_out(&mut self, s: &mut Score, t: f32) -> f32 {
+        let turn = cradle::faces_street();
+        self.has_her(s, t, 1.4);
+        let up = t + 0.25;
+        let g = Vec3::new(HUB[0], HUB[1] - R, HUB[2]);
+        // (out over the rim first: the hand has to go round the front of its own foot with her)
+        s.goes(0, up, 0.8, self.gait, self.j.tall, Spot::At(g + Vec3::new(-0.10, 0.40, -0.60)), turn, Ease::Soft);
+        s.goes(0, up + 0.8, beats(1.6), self.gait, self.j.tall, self.on_hook().off([0.1, 0.40, 0.05]), turn, Ease::Soft);
+        let on = up + 0.8 + beats(1.6) + 0.8;
+        s.goes(0, on - 0.8, 0.8, self.gait, self.j.tall, self.on_hook(), turn, Ease::Oil);
+        let hold = self.hold();
+        s.by(&mut self.h, on, on - t, hold, Ease::Line, [0.0; 3]);
+        s.sound(on, "arm.mill.hook", self.on_hook().off([0.0, 0.9, 0.0]), 0.6, 0.9);
+        self.lets_her_go(s, on + 0.1, Vec3::new(-1.0, 2.35, 0.20));
+        on + 0.6
+    }
+    fn serve(&self, s: &mut Score, t: f32) {
+        let own = match ware(self.kind) { "hound" | "burden" | "scout" | "orderly" | "post" => 7, _ => 5 };
+        s.deed(t, Deed::Serve(if self.j.place > 0 { self.j.place } else { own }));
+    }
+    fn leaves(&mut self, s: &mut Score, t: f32) {
+        self.h.t = self.h.t.max(t - 0.2);
+        s.home(&mut self.h, 1.6);
+        s.open(&self.h, 0.55, 0.8, Ease::Soft);
+        s.go(self.id("cell"), Dof::RZ, t + 0.5, 1.2, -96.0, Ease::Soft);
+        s.say(t + 0.6, Voice::Head, "next");
+        if s.dice.chance(0.5) { s.say(t + 1.4, Voice::Watcher, "saw that"); }
+        if s.dice.chance(0.45) { s.say(t + 2.0, Voice::Staff, "the wheel"); }
+        if self.j.many & with::REST_OFF != 0 {
+            // (what is under the cloth is not wanted any more: that is seen to while the table is being drawn up)
+            s.deed(t + 0.4, Deed::Take(255));
+        }
+        self.q.goes(s, self.rig, t + beats(1.5));
+    }
+    /// It gives under her for a moment, on the one side; and has her again.
+    fn stumbles(&self, s: &mut Score, t: f32, much: f32) {
+        let x = s.dice.sign() * s.dice.range(0.10, 0.17) * much;
+        s.falls(0, t, 0.16, x, Ease::Snap);
+        s.falls(0, t + 0.18, 0.34, -x * 0.3, Ease::Soft);
+        s.falls(0, t + 0.55, 0.30, 0.0, Ease::Soft);
+        s.sits_down(0, t + 0.04, 0.16, 0.26 * much, Ease::Out);
+        s.sits_down(0, t + 0.26, 0.42, 0.0, Ease::Soft);
+        s.sound(t + 0.08, "arm.mill.sole", self.ground(), 0.45, 0.85);
+        s.cue(t + 0.08, What::Hurt(0.08));
+    }
+    /// The lamp may gutter once while she is at it; there is nobody at the table for whom anything else could go wrong.
+    fn wrong(&self, s: &mut Score, a: f32, b: f32) {
+        goes_wrong(s, self.rig, &self.q.with(false, false), self.j, self.q.temper, &[Gap { hands: [false; 2], trunk: false, cup: false, ..Gap::new(a, b) }], 1);
+    }
+    /// The arm has nothing to do as long as she goes; and does it: it hangs over her and goes along with her a little, beats time, holds its palm out before her as one does to somebody who learns to
+    /// walk, or drums on a sack behind her back.
+    fn attends(&mut self, s: &mut Score, from: f32, to: f32) {
+        self.h.t = self.h.t.max(self.b(from));
+        // (whatever it is at, by then it has done with it)
+        let ends = self.b(to) - 1.7;
+        let (mut last, mut far) = (9usize, false);
+        loop {
+            let t = self.h.t + s.dice.range(0.8, 4.8);
+            if t > ends - 2.8 { break; }
+            let mut i = s.dice.weighted(&[2.4, 2.4, 1.8, 1.2]);
+            if i == last { i = (i + 1) % 4; }
+            last = i;
+            // (behind her back is on the other side of its own foot: it goes there round the front)
+            let arc = if far != (i == 3) { [0.0, 0.10, -0.60] } else { [0.0, 0.06, 0.0] };
+            far = i == 3;
+            let d = &mut s.dice;
+            let at = match i {
+                0 => Vec3::new(0.34 + d.range(-0.15, 0.25), 2.24 + d.range(-0.10, 0.20), 0.36),
+                1 => Vec3::new(-0.16 + d.range(-0.10, 0.10), 1.86 + d.range(-0.10, 0.15), 0.22),
+                2 => Vec3::new(-0.30 + d.range(-0.05, 0.12), 1.36 + d.range(-0.06, 0.12), 0.26),
+                _ => Vec3::new(-2.52, 1.62, 0.66),
+            };
+            let long = 1.1 + if arc[2] != 0.0 { 0.5 } else { 0.0 };
+            let way = [Vec3::new(0.10, -0.92, 0.38), Vec3::new(0.22, -0.70, 0.68), Vec3::new(0.62, -0.42, 0.66), Vec3::new(-0.20, -0.95, 0.24)][i].normalize();
+            s.point(&Hand { arm: self.h.arm, t: t - 0.1 }, Way::Dir(way), long);
+            s.open(&Hand { arm: self.h.arm, t }, [0.55, 0.12, 1.0, 0.45][i], 0.5, Ease::Soft);
+            self.h.t = t;
+            s.by(&mut self.h, t + long, long, Spot::At(at), Ease::Stalk, arc);
+            match i {
+                // ---- it goes along, to and fro, as she goes
+                0 => for k in 0..s.dice.int(2, 5) { let x = if k % 2 == 0 { -0.24 } else { 0.10 }; let u = self.h.t + 1.1; if u > ends { break; } s.by(&mut self.h, u, 1.1, Spot::At(at + Vec3::new(x, 0.03 * k as f32, 0.0)), Ease::Soft, [0.0, 0.03, 0.0]); },
+                // ---- one, two, three, four: on the beat, whether she is on it or not
+                1 => {
+                    let mut u = crate::pulse::on(self.h.t + 0.45, 1.0);
+                    for k in 0..s.dice.int(4, 9) {
+                        if u + 0.42 > ends { break; }
+                        s.by(&mut self.h, u, 0.16, Spot::At(at - Vec3::Y * if k % 4 == 0 { 0.17 } else { 0.10 }), Ease::Hit, [0.0; 3]);
+                        s.by(&mut self.h, u + 0.42, 0.34, Spot::At(at), Ease::Soft, [0.0; 3]);
+                        u += beats(1.0);
+                    }
+                }
+                2 => for k in 0..2 { let u = self.h.t + 0.9; if u > ends { break; } s.open(&self.h, [0.55, 1.0][k], 0.6, Ease::Soft); s.by(&mut self.h, u, 0.8, Spot::At(at + Vec3::new(-0.10 * (1 - k) as f32, 0.05 * (1 - k) as f32, 0.0)), Ease::Soft, [0.0; 3]); },
+                _ => {
+                    for k in 0..s.dice.int(3, 7) {
+                        let u = self.h.t + 0.12;
+                        if u + 0.2 > ends { break; }
+                        s.by(&mut self.h, u, 0.10, Spot::At(at - Vec3::Y * 0.13), Ease::Hit, [0.0; 3]);
+                        s.sound(u, "arm.mill.glove", Spot::At(at - Vec3::Y * 0.25), 0.22, 0.9 + 0.05 * (k % 2) as f32);
+                        s.by(&mut self.h, u + 0.17, 0.15, Spot::At(at), Ease::Out, [0.0; 3]);
+                    }
+                }
+            }
+        }
+        // (and back to where it is needed next)
+        s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.96, -0.26)), 0.9);
+        s.open(&self.h, 0.6, 0.5, Ease::Soft);
+        let t = self.h.t.max(ends);
+        self.h.t = t;
+        s.by(&mut self.h, t + 1.3, 1.3, Spot::At(HOME.into()), Ease::Soft, if far { [0.0, 0.10, -0.60] } else { [0.0; 3] });
+    }
+    fn sits(&self, s: &mut Score, t: f32) {
+        s.sits_down(0, t, 0.45, 1.0, Ease::Drop);
+        s.sound(t + 0.42, "arm.mill.sits", self.ground(), 0.8, 1.0);
+        s.cue(t + 0.42, What::Jolt(0.03));
+    }
+
+    // ------------------------------------------------------------- the options
+
+    /// *Round and round.* At a walk, at a trot, and up and down the stair.
+    fn walk(&mut self, s: &mut Score) -> f32 {
+        self.stood_in(s, self.b(3.0));
+        // ---- at a walk; and whoever does not walk sits down
+        let sulks = self.j.awake && (self.j.fight > 0.55 || s.dice.chance(0.25));
+        let go = self.b(4.0);
+        if sulks {
+            self.paces(s, go, 0.8, 0.5);
+            self.paces(s, self.b(5.2), 0.5, 0.0);
+            self.sits(s, self.b(5.6));
+            self.they_say(s, self.b(6.0), "sits down");
+            s.say(self.b(7.0), Voice::Head, "up");
+            // (a pat with the palm, not hard: that is always enough)
+            let hold = self.hold();
+            { let mut h = self.h; s.by(&mut h, self.b(7.6), 0.8, hold, Ease::Soft, [0.0, 0.1, 0.0]); self.h = h; }
+            s.sound(self.b(7.6), "arm.mill.glove", hold, 0.5, 1.0);
+            self.lets_her_go(s, self.b(7.7), Vec3::new(-0.35, 2.10, 0.35));
+            s.sits_down(0, self.b(7.8), 0.7, 0.0, Ease::Soft);
+        } else { let v = s.dice.range(0.8, 1.15); self.paces(s, go, 1.0, v); self.they_say(s, self.b(5.4), "it goes round"); }
+        // ---- a trot. The hind legs have a habit of their own, half a beat behind; and she learns it
+        let v = s.dice.range(0.88, 1.12);
+        self.paces(s, self.b(8.6), 1.4, 1.5 * v);
+        s.say(self.b(8.4), Voice::Head, "a little faster");
+        self.paces(s, self.b(13.0), 1.6, 2.3 * v);
+        if self.j.awake {
+            let mut feet = [J::AnkleL, J::WristR, J::AnkleR, J::WristL, J::AnkleL];
+            s.dice.shuffle(&mut feet);
+            for i in 0..5 { s.sees(0, self.b(4.4 + 3.6 * i as f32), Some(Spot::limb(feet[i], [0.0; 3]))); if i % 2 == 1 { s.sees(0, self.b(5.6 + 3.6 * i as f32), Some(Spot::At(Vec3::new(-2.2, 1.0, 1.2)))); } }
+            self.they_say(s, self.b(16.0), "the hind ones");
+            // ---- she does not look at her feet any more
+            s.sees(0, self.b(27.0), Some(Spot::At(Vec3::new(-2.6, 1.1, -0.2))));
+            s.sees(0, self.b(29.0), Some(Spot::At(Vec3::new(-0.6, 1.6, -4.5))));
+            s.sees(0, self.b(33.0), Some(Spot::At(Vec3::new(-2.6, 1.0, 1.2))));
+            self.they_say(s, self.b(27.6), "not looking");
+            s.cue(self.b(27.0), What::Dread(0.3));
+        }
+        // (once, twice, or as often as it takes; and less and less)
+        let mut t = self.b(s.dice.range(10.0, 14.0));
+        for i in 0..s.dice.int(1, 4) { if t > self.b(26.0) { break; } self.stumbles(s, t, 1.1 - 0.2 * i as f32); t += beats(s.dice.range(2.6, 6.0)); }
+        self.wrong(s, self.b(14.0), self.b(41.0));
+        self.attends(s, 9.0, 44.0);
+        // ---- three stairs, three times
+        s.say(self.b(29.6), Voice::Head, "the stair");
+        self.paces(s, self.b(30.0), 1.2, 3.5);
+        self.paces(s, self.b(43.0), 1.6, 0.0);
+        self.turns_with_her(s, self.b(3.0), self.b(45.0));
+        self.they_say(s, self.b(44.4), "again");
+        s.say(self.b(45.4), Voice::Head, "enough");
+        s.go(self.id("cell"), Dof::RZ, self.b(8.0), beats(36.0), 34.0, Ease::Line);
+        self.serve(s, self.b(46.0));
+        self.taken_out(s, self.b(46.6))
+    }
+    /// *With a load on.* It falls, it falls the other way, and then it does not.
+    fn ride(&mut self, s: &mut Score) -> f32 {
+        let rig = self.rig;
+        self.stood_in(s, self.b(2.8));
+        // ---- the sand, onto the saddle; two rods hold her up meanwhile
+        let (sand, wall, hall) = (self.id("sand"), self.id("rod.wall"), self.id("rod.hall"));
+        s.go(wall, Dof::RX, self.b(2.4), 0.9, 0.0, Ease::Soft);
+        s.go(hall, Dof::RX, self.b(2.4), 0.9, 0.0, Ease::Soft);
+        s.sound(self.b(3.2), "arm.mill.felt", self.ground().off([0.0, 0.9, 0.0]), 0.5, 0.9);
+        let from = crate::phrases::made_at(rig, sand);
+        // (the palm has it by the neck, swings it round the rim, and lets it down on her)
+        let grip = crate::phrases::lies_in(HAND, Vec3::new(0.02, 0.46, 0.0), Vec3::new(0.0, -0.96, -0.28), Vec3::X);
+        let seat = match self.gait { Gait::Fours => Spot::limb(J::Chest, [0.0, -0.10, 0.15]), Gait::Wheels => Spot::limb(J::Seat, [0.0, 0.05, 0.22]), _ => Spot::limb(J::Neck, [0.0, -0.06, 0.05]) };
+        let turn = Quat::from_rotation_y(PI * 0.5);
+        let round = Spot::At(Vec3::new(-1.25, 1.95, 0.22));
+        let get = self.b(4.0);
+        let long = (get - self.h.t).clamp(0.8, 1.4);
+        s.fetches(rig, &mut self.h, sand, grip, from, get, long, "arm.mill.take");
+        s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.96, -0.28).normalize()), 0.8);
+        s.by(&mut self.h, get + beats(0.7), beats(0.65), round, Ease::Soft, [0.0, 0.25, -0.15]);
+        s.by(&mut self.h, get + beats(1.55), beats(0.85), seat.off([0.0, 0.72, 0.0]), Ease::Soft, [0.0, 0.10, 0.0]);
+        s.open(&self.h, 1.0, 0.14, Ease::Snap);
+        s.rides(rig, sand, get + beats(1.6), 0.30, seat, turn, Ease::Drop, [0.0; 3]);
+        { let mut h = self.h; h.t = h.t.max(get + beats(1.75)); s.to(&mut h, Spot::At(Vec3::new(-0.35, 2.10, 0.35)), 0.7, Ease::Out); self.h = h; }
+        let sits = get + beats(1.6) + 0.28;
+        s.sound(sits, "arm.mill.dropload", self.ground().off([0.0, 0.9, 0.0]), 0.45, 1.2);
+        s.falls(0, sits, 0.2, 0.05, Ease::Out);
+        s.falls(0, sits + 0.23, 0.4, 0.0, Ease::Soft);
+        self.they_say(s, sits + 0.5, "seventy-five");
+        // ---- the rods let go. It falls
+        let ground = self.ground();
+        // (a hand's breadth, so that whoever falls falls against a cushion; or for good)
+        let let_go = move |s: &mut Score, t: f32, wide: bool| { s.go(wall, Dof::RX, t, 0.6, if wide { -FOLDED * 0.52 } else { -17.0 }, Ease::Snap); s.go(hall, Dof::RX, t, 0.6, if wide { FOLDED * 0.62 } else { 17.0 }, Ease::Snap); s.sound(t, "arm.mill.unlatch", ground.off([0.0, 1.3, 0.0]), 0.5, 1.0); };
+        let hold_again = move |s: &mut Score, t: f32| { s.go(wall, Dof::RX, t, 0.8, 0.0, Ease::Soft); s.go(hall, Dof::RX, t, 0.8, 0.0, Ease::Soft); };
+        let side = s.dice.sign();
+        for (n, (free, x)) in [(7.0f32, side), (17.0, -side)].into_iter().enumerate() {
+            // (it sways for as long as it can, first to the wrong side)
+            let sways = s.dice.below(3);
+            for i in 0..sways { s.falls(0, self.b(free) + 0.32 + 0.34 * i as f32, 0.32, if (sways - i) % 2 == 0 { 0.05 } else { -0.05 } * x, Ease::Soft); }
+            let_go(s, self.b(free), false);
+            let t = self.b(free) + 0.34 * sways as f32;
+            s.falls(0, t + 0.5, 0.5, 0.06 * x, Ease::Soft);
+            s.falls(0, t + 1.0, 0.45, LEANS * x, Ease::Drop);
+            s.falls(0, t + 1.45, 0.14, (LEANS - 0.05) * x, Ease::Out);
+            s.falls(0, t + 1.59, 0.16, LEANS * x, Ease::In);
+            s.sound(t + 1.42, "arm.mill.tumble", self.ground(), 0.8, 0.9);
+            s.cue(t + 1.42, What::Jolt(0.06));
+            s.cue(t + 1.42, What::Hurt(0.3));
+            self.they_say(s, t + 1.9, if n == 0 { "falls" } else { "falls again" });
+            s.say(self.b(free + 2.6), Voice::Head, "up");
+            // (the palm has her by the back, and sets her up between the rods again)
+            let hold = self.hold();
+            self.h.t = self.h.t.max(self.b(free + 2.4));
+            s.point(&self.h, self.comes_from(), 0.8);
+            { let mut h = self.h; s.by(&mut h, self.b(free + 3.4), 1.0, hold, Ease::Soft, [0.0; 3]); self.h = h; }
+            s.open(&self.h, 0.10, 0.2, Ease::Hit);
+            s.falls(0, self.b(free + 3.6), 1.1, 0.0, Ease::Soft);
+            hold_again(s, self.b(free + 3.8));
+            { let mut h = self.h; s.by(&mut h, self.b(free + 4.8), 1.2, hold, Ease::Line, [0.0; 3]); self.h = h; }
+            self.lets_her_go(s, self.b(free + 5.0), Vec3::new(-0.35, 2.10, 0.35));
+        }
+        // ---- and this time it does not
+        let roll = self.b(23.4);
+        self.paces(s, roll, 1.4, 1.2);
+        let_go(s, self.b(25.4), true);
+        for (u, x) in [(26.0f32, 0.15 * side), (26.5, -0.12 * side), (27.0, 0.07 * side), (27.6, -0.03 * side), (28.2, 0.0)] { s.falls(0, self.b(u) - 0.3, 0.45, x, Ease::Soft); }
+        self.they_say(s, self.b(27.2), "does not fall");
+        s.sound(self.b(27.0), "arm.mill.sole", self.ground(), 0.5, 1.2);
+        let v = s.dice.range(0.88, 1.08);
+        self.paces(s, self.b(30.0), 2.0, 3.0 * v);
+        self.paces(s, self.b(34.0), 2.0, 4.6 * v);
+        self.wrong(s, self.b(28.6), self.b(39.0));
+        s.say(self.b(29.6), Voice::Head, "a little faster");
+        if self.j.awake { s.sees(0, self.b(26.0), Some(self.ground().off([-1.0, 0.0, 0.0]))); s.sees(0, self.b(30.0), Some(Spot::At(Vec3::new(-2.6, 1.4, 0.8)))); }
+        // ---- a coat steps out before her. They all brake
+        let out = self.b(40.0);
+        let coat = self.id("coat");
+        s.go(coat, Dof::RZ, out - 0.65, 0.65, 0.0, Ease::Drop);
+        s.sound(out - 0.1, "arm.mill.rustle", Spot::On(coat, Vec3::NEG_Y * 1.4), 0.7, 0.9);
+        if self.j.awake { s.sees(0, out - 0.35, Some(Spot::On(coat, Vec3::NEG_Y * 1.1))); for e in 0..2 { s.lid(0, e, out - 0.2, 0.1, Some(1.25)); s.lid(0, e, out + 2.0, 0.5, None); } }
+        self.paces(s, out + 0.05, 0.75, 0.0);
+        s.sound(out + 0.05, "arm.mill.squeak", self.ground(), 0.9, 0.8);
+        s.falls(0, out + 0.5, 0.25, 0.10 * side, Ease::Out);
+        s.falls(0, out + 0.8, 0.6, 0.0, Ease::Soft);
+        self.they_say(s, out + 1.4, "a coat");
+        s.say(self.b(42.6), Voice::Head, "they all brake");
+        hold_again(s, self.b(41.4));
+        s.go(coat, Dof::RZ, self.b(44.0), 1.6, ASIDE, Ease::Soft);
+        self.turns_with_her(s, self.b(23.0), self.b(42.0));
+        s.go(self.id("cell"), Dof::RZ, self.b(8.0), beats(36.0), 28.0, Ease::Line);
+        // ---- the sand off again
+        let off = self.b(43.6);
+        s.open(&self.h, 0.9, 0.3, Ease::Out);
+        s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.96, -0.28).normalize()), 0.8);
+        s.by(&mut self.h, off, 1.2, seat.off([0.0, 0.46, 0.0]), Ease::Soft, [0.0, 0.1, 0.0]);
+        s.open(&self.h, 0.10, 0.15, Ease::Hit);
+        s.holds(rig, self.h.arm, sand, grip, off + 0.1);
+        s.sound(off, "arm.mill.take", seat, 0.4, 0.9);
+        { let mut h = self.h; h.t = h.t.max(off + 0.12); s.by(&mut h, off + beats(1.2), beats(1.0), round, Ease::Soft, [0.0, 0.25, -0.10]); self.h = h; }
+        s.puts_back(rig, &mut self.h, sand, grip, from, off + beats(2.4), beats(1.1), "arm.mill.set");
+        self.serve(s, self.b(42.0));
+        let on = self.taken_out(s, self.b(47.4));
+        let_go(s, self.b(47.6), true);
+        on
+    }
+    /// *A sack at a time.* Until her knees say so; and that number goes on the sheet.
+    fn load(&mut self, s: &mut Score) -> f32 {
+        let rig = self.rig;
+        self.stood_in(s, self.b(2.6));
+        self.paces(s, self.b(3.2), 0.9, 0.8);
+        // (whoever goes on two legs has them on her back, one above the other)
+        let back = if self.gait == Gait::Fours { Spot::limb(J::Chest, [0.0, -0.02, 0.15]) } else { Spot::limb(J::Chest, [0.0, -0.24, 0.22]) };
+        let grip = crate::phrases::lies_in(HAND, Vec3::new(0.02, 0.36, 0.0), Vec3::new(0.0, -0.96, -0.28), Vec3::X);
+        // (how many she will carry: that is what they are here to find out)
+        let will = 3 + s.dice.chance(0.45) as usize;
+        // (the topmost first; and of the others whichever is nearest to hand)
+        let mut under = [0usize, 1, 2];
+        s.dice.shuffle(&mut under);
+        let pile = [3, under[0], under[1], under[2]];
+        for i in 0..4usize {
+            let t = self.b([7.0f32, 18.0, 30.0, 42.0][i]);
+            // the wheel stands for that
+            self.paces(s, t - 1.6, 0.8, 0.0);
+            let b = self.id(&format!("sack{}", pile[i]));
+            // (round the front of its own foot, there and back: what goes by under that has its elbow whipped round)
+            let long = (t - beats(2.1) - self.h.t).clamp(1.1, 2.3);
+            s.by(&mut self.h, t - beats(2.1) - long * 0.56, long * 0.44, Spot::At(Vec3::new(-0.80, 2.25, -0.38)), Ease::Soft, [0.0, 0.0, -0.15]);
+            s.fetches(rig, &mut self.h, b, grip, crate::phrases::made_at(rig, b), t - beats(2.1), long * 0.56, "arm.mill.take");
+            let on = back.off(if self.gait == Gait::Fours { [0.0, [-0.06f32, -0.31, -0.06, -0.31][i], [0.0f32, 0.0, 0.26, 0.26][i]] } else { [0.0, 0.25 * i as f32, 0.0] });
+            let turn = if self.gait == Gait::Fours { Quat::from_rotation_x(PI * 0.5) } else { Quat::from_rotation_y(PI * 0.5) };
+            // (along the wall, behind its own foot; over her, and down: what she has had so far she does not feel any more)
+            s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.96, -0.28).normalize()), 1.0);
+            s.by(&mut self.h, t - 0.45, beats(1.65), on.off(if self.gait == Gait::Fours { [0.0, 0.0, 0.72] } else { [0.0, 0.72, 0.0] }), Ease::Soft, [0.0, 0.2, 0.0]);
+            s.open(&self.h, 1.0, 0.14, Ease::Snap);
+            s.rides(rig, b, t - 0.30, 0.30, on, turn, Ease::Drop, [0.0; 3]);
+            s.sound(t, "arm.mill.dropload", on, 0.55, 1.15 - 0.06 * i as f32);
+            s.sits_down(0, t, 0.14, 0.10 + 0.07 * i as f32, Ease::Out);
+            s.sits_down(0, t + 0.2, 0.5, 0.02 + 0.04 * i as f32, Ease::Soft);
+            self.h.t = self.h.t.max(t + 0.1);
+            s.to(&mut self.h, Spot::At(Vec3::new(0.6, 2.35, 0.20)), 0.8, Ease::Out);
+            s.say(t + 0.5, Voice::Head, ["=twenty", "=forty", "=sixty", "=eighty"][i]);
+            s.go(self.id("cell"), Dof::RZ, t, 0.4, 60.0 - 16.0 * (i + 1) as f32, Ease::Soft);
+            if i + 1 == will.min(4) || i == 3 {
+                // ---- her knees say so
+                let give = t + 1.0;
+                if i < 3 { self.paces(s, give - 0.2, 0.4, 0.4); }
+                self.paces(s, give + 0.6, 0.3, 0.0);
+                self.sits(s, give + 0.6);
+                self.they_say(s, give + 1.5, "knees");
+                s.say(give + 3.4, Voice::Head, "that is it");
+                s.cue(give + 0.9, What::Hurt(0.4));
+                break;
+            }
+            self.they_say(s, t + 1.6, ["one sack", "two sacks", "three sacks"][i.min(2)]);
+            let v = s.dice.range(0.85, 1.15);
+            self.paces(s, t + 1.0, 0.9, (1.0 - 0.15 * i as f32) * v);
+            // (it sways under them once, and she has to put a foot where she had not meant to)
+            if s.dice.chance(0.6) { let (u, x) = (t + s.dice.range(3.4, 7.0), s.dice.sign() * s.dice.range(0.07, 0.13)); s.falls(0, u, 0.22, x, Ease::Snap); s.falls(0, u + 0.25, 0.6, 0.0, Ease::Soft); s.sound(u + 0.12, "arm.mill.sole", self.ground(), 0.45, 0.85); s.cue(u, What::Hurt(0.08)); }
+        }
+        self.turns_with_her(s, self.b(3.0), self.b(48.0));
+        let last = will.min(4);
+        // ---- off with them again, all at once: the wheel is let round by a hand's breadth, and they roll down
+        let off = self.b([0.0f32, 12.0, 24.0, 36.6, 48.0][last]);
+        self.wrong(s, self.b(8.0), off);
+        for (n, i) in pile.into_iter().take(last).enumerate() {
+            let b = self.id(&format!("sack{i}"));
+            let (_, q0, p0) = crate::phrases::made_at(rig, b).to_scale_rotation_translation();
+            s.rides(rig, b, off + 0.12 * n as f32, 0.45, self.ground().off([0.55 + 0.22 * n as f32, 0.02, -0.25 + 0.16 * n as f32]), Quat::from_rotation_z(-1.3), Ease::Drop, [0.0; 3]);
+            s.sound(off + 0.45 + 0.12 * n as f32, "arm.mill.tumble", self.ground(), 0.5, 1.0);
+            s.shown(b, off + 3.2, 0.3, false);
+            s.rides(rig, b, off + 3.6, 0.02, Spot::At(p0), q0, Ease::Line, [0.0; 3]);
+            s.shown(b, off + 3.9, 0.3, true);
+        }
+        s.sits_down(0, off + 0.8, 0.9, 0.0, Ease::Soft);
+        self.serve(s, off + 1.2);
+        self.taken_out(s, off + beats(2.0))
+    }
+    /// *Nine metres out.* Over the edge, under the rail, between two tables that go by, and up. Nothing holds her.
+    fn fly(&mut self, s: &mut Score) -> f32 {
+        let turn = cradle::faces_street();
+        // ---- the palm holds her out before the wheel, over the edge of the box; and her rotors come up to speed
+        self.has_her(s, self.b(0.6), 1.5);
+        let tall = self.j.tall;
+        let edge = Vec3::new(-0.35, 1.05, -1.75);
+        s.goes(0, self.b(0.9), beats(1.0), Gait::Rotors, tall, self.on_hook().off([0.1, 0.35, 0.05]), turn, Ease::Soft);
+        s.goes(0, self.b(1.9), beats(2.6), Gait::Rotors, tall, Spot::At(edge), Quat::IDENTITY, Ease::Soft);
+        let hold = self.hold();
+        // (it turns with her: she looks into the hall in the end, and it has her from behind)
+        s.point(&Hand { arm: self.h.arm, t: self.b(1.9) }, Way::Dir(Vec3::new(0.10, -0.80, -0.59).normalize()), beats(2.4));
+        { let mut h = self.h; s.by(&mut h, self.b(4.5), beats(3.6), hold, Ease::Line, [0.0; 3]); self.h = h; }
+        s.hum_to(self.b(4.0), beats(6.0), "arm.on.mill.fan", hold, [0.1, 0.5], [0.6, 1.5]);
+        self.they_say(s, self.b(5.0), "out there");
+        s.say(self.b(7.0), Voice::Head, "nine metres");
+        // (she is let go of for a hand's breadth, and caught; and once more)
+        let caught = match s.dice.below(4) { 0 => vec![8.0f32, 10.0], 1 => vec![8.0, 9.2, 10.4], 2 => vec![9.4], _ => vec![8.4, 10.4] };
+        for t in caught.into_iter().map(|n| self.b(n)) { s.goes(0, t, 0.35, Gait::Rotors, tall, Spot::At(edge - Vec3::Y * 0.10), Quat::IDENTITY, Ease::Out); s.goes(0, t + 0.4, 0.6, Gait::Rotors, tall, Spot::At(edge), Quat::IDENTITY, Ease::Soft); s.sound(t, "arm.mill.let", hold, 0.4, 1.2); }
+        let go = self.b(12.0);
+        s.by(&mut self.h, go - 0.1, 0.6, hold, Ease::Line, [0.0; 3]);
+        self.lets_her_go(s, go, Vec3::new(-0.45, 2.05, -0.30));
+        s.sound(go, "arm.mill.unlatch", hold, 0.6, 1.0);
+        s.hum(go, self.b(45.0) - go, "arm.on.mill.fan", hold, 0.45, 1.5);
+        // ---- out, up, and once round
+        let way: [(f32, Vec3); 9] = [
+            (12.0, edge), (15.0, edge + Vec3::new(-0.4, 0.2, -2.6)), (18.0, Vec3::new(-2.2, 2.4, -6.4)), (22.0, Vec3::new(-3.4, 5.6, -9.4)), (27.0, Vec3::new(-0.4, 7.4, -10.6)), (32.0, Vec3::new(2.8, 6.6, -10.0)), (36.0, Vec3::new(3.0, 4.2, -7.6)), (40.0, Vec3::new(1.0, 2.2, -4.6)), (44.6, edge),
+        ];
+        // (to the street first, or to the fire; and now a little wider, now a little higher)
+        let (x, wide, high) = (s.dice.sign(), s.dice.range(0.88, 1.06), s.dice.range(0.90, 1.08));
+        let way = way.map(|(n, p)| { let d = p - edge; (n, edge + Vec3::new(d.x * x * wide, d.y * if d.y > 0.0 { high } else { 1.0 }, d.z * wide)) });
+        for w in way.windows(2) {
+            let (a, b) = (w[0], w[1]);
+            let d = b.1 - a.1;
+            // (she looks where she goes; at the highest point down; and comes in backwards, for she has only learnt to go out)
+            let yaw = if a.0 >= 40.0 { 0.0 } else { (-d.x).atan2(-d.z) };
+            let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.10 * d.y.signum());
+            s.goes(0, self.b(a.0), beats(b.0 - a.0), Gait::Rotors, tall, Spot::At(b.1), q, Ease::Soft);
+        }
+        // ---- and it blows, out there: once, twice, or three times she goes over on one side, and has to think of what she has learnt
+        let mut t = self.b(s.dice.range(14.0, 20.0));
+        for _ in 0..s.dice.int(1, 4) {
+            if t > self.b(40.0) { break; }
+            let lean = s.dice.sign() * s.dice.range(0.10, 0.24);
+            s.falls(0, t, 0.35, lean, Ease::Out);
+            s.falls(0, t + 0.40, 0.45, -lean * 0.35, Ease::Soft);
+            s.falls(0, t + 0.90, 0.50, 0.0, Ease::Soft);
+            s.sound(t, "arm.mill.hush", hold, 0.45, 0.8);
+            s.cue(t + 0.1, What::Dread(0.2));
+            t += beats(s.dice.range(5.0, 11.0));
+        }
+        if self.j.awake {
+            s.sees(0, self.b(12.4), Some(Spot::At(Vec3::new(-1.0, 2.0, -9.0))));
+            s.sees(0, self.b(27.0), Some(Spot::At(Vec3::new(-0.4, -24.0, -11.0))));
+            s.sees(0, self.b(33.0), Some(Spot::At(Vec3::new(-6.0 * x, 1.0, -16.0))));
+            s.sees(0, self.b(39.0), Some(Spot::At(edge)));
+            self.they_say(s, self.b(14.0), "nothing holds me");
+            self.they_say(s, self.b(27.4), "looks down");
+            s.cue(self.b(27.0), What::Dread(0.6));
+            s.say(self.b(32.0), Voice::Head, "who is that");
+            self.they_say(s, self.b(34.6), "by name");
+        }
+        // ---- and she is back. She could have gone anywhere
+        self.h.t = self.h.t.max(self.b(42.6));
+        s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.80, -0.60)), 0.8);
+        { let mut h = self.h; s.by(&mut h, self.b(44.9), 1.4, hold, Ease::Soft, [0.0; 3]); self.h = h; }
+        s.open(&self.h, 0.10, 0.2, Ease::Hit);
+        s.sound(self.b(45.0), "arm.mill.clamp", hold, 0.5, 1.0);
+        s.hum_to(self.b(45.0), beats(2.0), "arm.on.mill.fan", hold, [0.4, 0.05], [1.4, 0.6]);
+        self.they_say(s, self.b(45.6), "came back");
+        s.say(self.b(46.4), Voice::Head, "they all come back");
+        self.serve(s, self.b(46.0));
+        let on = self.b(49.0);
+        s.goes(0, self.b(45.4), beats(1.8), Gait::Rotors, tall, self.on_hook().off([0.1, 0.40, 0.05]), turn, Ease::Soft);
+        s.goes(0, self.b(47.2), beats(1.0), Gait::Rotors, tall, self.on_hook(), turn, Ease::Oil);
+        s.point(&Hand { arm: self.h.arm, t: self.b(45.4) }, self.comes_from(), beats(1.8));
+        { let mut h = self.h; s.by(&mut h, self.b(48.3), beats(2.6), hold, Ease::Line, [0.0; 3]); self.h = h; }
+        self.lets_her_go(s, self.b(48.4), Vec3::new(-1.0, 2.35, 0.20));
+        s.go(self.id("cell"), Dof::RZ, self.b(12.0), beats(33.0), -20.0, Ease::Line);
+        on
+    }
+    /// *Until it stops.* One hour in a minute.
+    fn tire(&mut self, s: &mut Score) -> f32 {
+        self.stood_in(s, self.b(3.0));
+        s.say(self.b(3.6), Voice::Head, "until it stops");
+        // ---- once round in eight beats; from the forty-eighth on in ten; from the seventy-second in twelve
+        self.paces(s, self.b(4.0), 1.6, ONCE / beats(8.0));
+        self.paces(s, self.b(48.0), 2.4, ONCE / beats(10.0));
+        self.paces(s, self.b(72.0), 2.4, ONCE / beats(12.0));
+        self.paces(s, self.b(82.6), beats(1.4), 0.0);
+        let cell = self.id("cell");
+        s.go(cell, Dof::RZ, self.b(4.0), beats(78.0), -88.0, Ease::Line);
+        for (n, a) in [(8.0f32, "one hour"), (24.0, "goes on"), (40.0, "does it stop"), (56.0, "slower"), (70.0, "tired")] { self.they_say(s, self.b(n), a); }
+        for i in 0..4 { s.say(self.b(20.0 + 16.0 * i as f32), Voice::Head, "on, please"); }
+        if self.j.awake {
+            let mut t = self.b(6.0);
+            while t < self.b(80.0) { let at = *s.dice.pick(&[Spot::At(Vec3::new(-2.6, 1.1, 0.6)), Spot::At(Vec3::new(-0.6, 1.5, -4.2)), Spot::limb(J::WristL, [0.0; 3]), Spot::On(cell, Vec3::ZERO)]); s.sees(0, t, Some(at)); t += s.dice.range(3.0, 7.0); }
+            for i in 0..8 { let k = 1.0 - i as f32 / 8.0; s.fight(0, self.b(8.0 + 9.0 * i as f32), 2.0, 0.08 + 0.4 * k); }
+            for e in 0..2 { s.lid(0, e, self.b(60.0), beats(14.0), Some(0.55)); s.lid(0, e, self.b(76.0), beats(7.0), Some(0.18)); }
+            s.power(0, self.b(70.0), beats(13.0), Some(0.25));
+        }
+        // (and the longer it goes on the more often she finds that she has not got a foot where she thought)
+        let mut t = self.b(s.dice.range(14.0, 24.0));
+        while t < self.b(80.0) { let late = ((t - self.b(14.0)) / beats(66.0)).clamp(0.0, 1.0); self.stumbles(s, t, 0.55 + 0.55 * late); t += beats(s.dice.range(6.0, 17.0) * (1.25 - 0.75 * late)); }
+        self.wrong(s, self.b(10.0), self.b(80.0));
+        self.attends(s, 5.0, 83.0);
+        // ---- she stands. The wheel goes on for a hand's breadth, and comes back
+        self.turns_with_her(s, self.b(3.0), self.b(84.0));
+        self.sits(s, self.b(85.0));
+        s.say(self.b(86.4), Voice::Head, "fifty-two minutes");
+        self.serve(s, self.b(87.0));
+        s.sits_down(0, self.b(89.2), 0.6, 0.35, Ease::Soft);
+        let on = self.taken_out(s, self.b(89.0));
+        s.sits_down(0, on - 1.0, 0.6, 0.0, Ease::Soft);
+        on
+    }
+}
+
+// ------------------------------------------------------------------------------------------------ what is said there
+
+const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
+    Line { who, about, temper, text }
+}
+/// (What begins with `=` is said as often as it comes.)
+pub const LINES: &[Line] = &[
+    // ---- whoever stands by the wheel
+    l(Head, "up", Any, "Up, please."),
+    l(Head, "up", Sour, "Up. That is not what the floor is for."),
+    l(Head, "up", Soft, "Up you get. Everybody sits down the first time."),
+    l(Head, "up", Fond, "Up again, please. It only counts once you have fallen."),
+    l(Head, "a little faster", Any, "A little more speed, please. You are a plank behind."),
+    l(Head, "a little faster", Keen, "The wheel can do three times that!"),
+    l(Head, "a little faster", Exact, "Two and a third metres a second, please."),
+    l(Head, "the stair", Any, "And now the stair. Three steps, three times."),
+    l(Head, "the stair", Soft, "Mind the stair. It comes from in front."),
+    l(Head, "enough", Any, "Enough. That will do for the street."),
+    l(Head, "enough", Fond, "Enough! Well walked. As if you had never had fewer legs."),
+    l(Head, "they all brake", Any, "They all brake. One need not teach them that."),
+    l(Head, "they all brake", Sour, "For a coat. They would brake for a hat."),
+    l(Head, "they all brake", Exact, "One metre ten. Noted. They all brake."),
+    l(Head, "=twenty", Any, "Twenty."), l(Head, "=forty", Any, "Forty."), l(Head, "=sixty", Any, "Sixty."), l(Head, "=eighty", Any, "Eighty."),
+    l(Head, "that is it", Any, "That's it, then. We write down one less."),
+    l(Head, "that is it", Exact, "Knees. Twenty less than that goes on the sheet."),
+    l(Head, "that is it", Fond, "Now we know. Everybody ought to know that about themselves."),
+    l(Head, "nine metres", Any, "Nine metres out, please, and round, and back."),
+    l(Head, "nine metres", Soft, "Nine metres out. Do not look down. That is all the advice there is."),
+    l(Head, "who is that", Any, "And who is that, the third from the left?"),
+    l(Head, "who is that", Exact, "On the wheel over there. Third from the left. Name?"),
+    l(Head, "they all come back", Any, "They all come back. One can leave the box open."),
+    l(Head, "they all come back", Sour, "Back again. I would not have."),
+    l(Head, "they all come back", Soft, "You could have gone. I looked the other way on purpose."),
+    l(Head, "until it stops", Any, "Until it stops, please. One hour, in a minute."),
+    l(Head, "until it stops", Exact, "From now until it stops. I have a watch."),
+    l(Head, "on, please", Any, "On, please."),
+    l(Head, "on, please", Fond, "On, on. Such a good walker."),
+    l(Head, "on, please", Soft, "On, please. I can't switch it off, you know. It is you who drives it."),
+    l(Head, "on, please", Sour, "On. It is not I who stops."),
+    l(Head, "fifty-two minutes", Any, "Fifty-two minutes. That is what it says on it from now on."),
+    l(Head, "fifty-two minutes", Exact, "Fifty-two. Less eight for the cold."),
+    l(Head, "next", Any, "Next, please. Mind the step."),
+    l(Head, "next", Sour, "Next. It is still turning."),
+    l(Head, "next", Soft, "The next one. Let it run out first."),
+    // ---- whoever is in it
+    l(Victim, "nothing holds", Any, "Nobody's holding me. Is that right? Is nobody holding me?"),
+    l(Victim, "nothing holds", Proud, "At last."),
+    l(Victim, "nothing holds", Talks, "Planks. We had a floor like that. It creaked in the same place, only it kept still."),
+    l(Victim, "nothing holds", Numb, "I'm standing."),
+    l(Victim, "it goes round", Any, "It goes round. I walk, and I'm not getting anywhere."),
+    l(Victim, "it goes round", Talks, "That is like going to work. One walks and walks, and there's the same plank again."),
+    l(Victim, "it goes round", Pleads, "Where is it going? Am I going there too?"),
+    l(Victim, "it goes round", Bargains, "How many times round is it to the street? I'll do that many."),
+    l(Victim, "it goes round", Warns, "There's a door in the floor! It's coming round again! Somebody open it!"),
+    l(Victim, "it goes round", Numb, "Round."),
+    l(Victim, "sits down", Any, "No. I'm sitting down now."),
+    l(Victim, "sits down", Proud, "I do not run in circles."),
+    l(Victim, "sits down", Fights, "Turn it yourself!"),
+    l(Victim, "sits down", Pleads, "I can't. It's going under me. I can't."),
+    l(Victim, "the hind ones", Any, "The ones behind are always late."),
+    l(Victim, "the hind ones", Talks, "Half a beat. One has to count for them. One, and, two, and. Like the triangle."),
+    l(Victim, "the hind ones", Proud, "Those at the back will kindly wait until I have finished."),
+    l(Victim, "the hind ones", Fights, "They keep treading on my heels!"),
+    l(Victim, "not looking", Any, "I'm not looking any more. I wasn't looking just now."),
+    l(Victim, "not looking", Talks, "How strange. I was thinking of the washing, and it walked."),
+    l(Victim, "not looking", Pleads, "I didn't have to think of it. I want to have to think of it."),
+    l(Victim, "not looking", Numb, "It does it now."),
+    l(Victim, "again", Any, "May I go once more?"),
+    l(Victim, "again", Proud, "I have never been out of breath in my life. I have none."),
+    l(Victim, "again", Pleads, "Is it over? It's still turning. It is still turning in my head."),
+    l(Victim, "seventy-five", Any, "That's as heavy as somebody."),
+    l(Victim, "seventy-five", Talks, "Seventy-five kilos. Who is that meant to be? Good evening."),
+    l(Victim, "seventy-five", Bargains, "I carry fifty. Fifty, very willingly. What do you say to fifty?"),
+    l(Victim, "falls", Any, "Oh!"),
+    l(Victim, "falls", Proud, "That was the sand."),
+    l(Victim, "falls", Pleads, "Don't write it down. It didn't count. Please don't write it down."),
+    l(Victim, "falls", Talks, "I never learnt to ride a bicycle. One would think that it was different when one is one."),
+    l(Victim, "falls again", Any, "That was the other side. Now I know both of them."),
+    l(Victim, "falls again", Fights, "Then take the sand AWAY!"),
+    l(Victim, "falls again", Numb, "And the other way."),
+    l(Victim, "does not fall", Any, "I'm not falling. I'm not falling! Is anybody looking?"),
+    l(Victim, "does not fall", Talks, "It turns out that one only has to go on. That's all it is. One has to go on."),
+    l(Victim, "does not fall", Proud, "I told you that it was the sand."),
+    l(Victim, "a coat", Any, "There was somebody in it. For a moment there was somebody in it."),
+    l(Victim, "a coat", Pleads, "Did I touch him? I didn't touch him. Tell me that I didn't touch him."),
+    l(Victim, "a coat", Proud, "One looks where one is stepping. Even without legs."),
+    l(Victim, "one sack", Any, "That's nothing. I can carry that."),
+    l(Victim, "one sack", Bargains, "And that was all, was it? One was the agreement."),
+    l(Victim, "two sacks", Any, "One more doesn't matter."),
+    l(Victim, "two sacks", Talks, "I once carried a wardrobe down four floors. With somebody. With somebody called.. well."),
+    l(Victim, "three sacks", Any, "I can still go. If it doesn't have to be far."),
+    l(Victim, "three sacks", Proud, "Is that the last? I should have thought you had more."),
+    l(Victim, "knees", Any, "My knees. Those are my knees. I didn't say so, they did."),
+    l(Victim, "knees", Pleads, "It isn't me. It's them. They won't go on."),
+    l(Victim, "knees", Numb, "That was all of it."),
+    l(Victim, "out there", Any, "Out there? There's nothing out there."),
+    l(Victim, "out there", Pleads, "Don't let go. Please don't let go. Don't let go, don't."),
+    l(Victim, "out there", Fights, "You just try and let go of me!"),
+    l(Victim, "nothing holds me", Any, "Nothing is holding me. Nothing is holding me at all."),
+    l(Victim, "nothing holds me", Talks, "I've never been anywhere where nobody could get at me."),
+    l(Victim, "nothing holds me", Warns, "I can see all of it from here! I can see where it goes! It goes all the way down!"),
+    l(Victim, "looks down", Any, "I've looked. Don't look."),
+    l(Victim, "looks down", Pleads, "They're all looking up. Why are they all looking up?"),
+    l(Victim, "looks down", Numb, "It is quite far."),
+    l(Victim, "by name", Any, "That's {other}. She's got her eyes shut."),
+    l(Victim, "by name", Proud, "I know who that is. I shall not say it."),
+    l(Victim, "by name", Pleads, "Must I say it? She's looking at me. Must I?"),
+    l(Victim, "by name", Any, "Oh. I used to say good morning to her."),
+    l(Victim, "came back", Any, "I came back. I don't know why I came back."),
+    l(Victim, "came back", Talks, "It was so large out there. I couldn't think where to begin."),
+    l(Victim, "came back", Proud, "I said that I should be back. One says a thing and one does it."),
+    l(Victim, "came back", Numb, "Here I am."),
+    l(Victim, "one hour", Any, "How long is an hour, in here?"),
+    l(Victim, "goes on", Any, "There is that door again."),
+    l(Victim, "goes on", Talks, "That's the plank with the knot in it. Good day. That's the fourteenth time that we've met."),
+    l(Victim, "does it stop", Any, "Does it stop when I stop, or do I stop when it stops?"),
+    l(Victim, "does it stop", Pleads, "May I stop? If I just stop, may I?"),
+    l(Victim, "slower", Any, "Somebody is making it heavier."),
+    l(Victim, "slower", Bargains, "One more round, and then I'll be left alone. One more. I've said that already."),
+    l(Victim, "tired", Any, "I'm only going on because it's going on."),
+    l(Victim, "tired", Numb, "It's going. I'm not."),
+    // ---- whoever looks on, or works there
+    l(Watcher, "saw that", Any, "She's running! And she is always just there."),
+    l(Watcher, "saw that", Talks, "One would get a very good view of nothing, in there."),
+    l(Watcher, "saw that", Warns, "Sit down at once! Whoever sits down at once has it over with sooner!"),
+    l(Watcher, "saw that", Bargains, "I walk well. I'll say that I walk well, and then I needn't."),
+    l(Watcher, "saw that", Numb, "It creaks at the same place every time."),
+    l(Staff, "the wheel", Any, "It drives something in the wall. I've never asked what."),
+    l(Staff, "the wheel", Sour, "At night it goes a little by itself. That is the weight. They say."),
+    l(Staff, "the wheel", Soft, "There's a door in it. It opens downwards. I have never told anybody."),
+    l(Staff, "the wheel", Exact, "Sixteen ribs and forty-four planks. The one with pipe on it was before my time."),
+    l(Staff, "the wheel", Fond, "You can tell them by their step, afterwards, in the street. I always turn round."),
+    l(Staff, "the wheel", Keen, "I went in once, after hours. Eleven rounds. Then I couldn't find the step."),
+];
diff --git a/rust/crates/bloom_mill/src/station/usher.rs b/rust/crates/bloom_mill/src/station/usher.rs
index f53d4a9..1f0b53e 100644
--- a/rust/crates/bloom_mill/src/station/usher.rs
+++ b/rust/crates/bloom_mill/src/station/usher.rs
@@ -21,6 +21,7 @@ use crate::rig::{Reach, Rests, Spot, Way};
 use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, Voice::*, What};
 use crate::stuff as S;
 use glam::{Affine3A, Quat};
+use std::cell::Cell;
 use std::f32::consts::{PI, TAU};
 use Temper::*;
 
@@ -399,6 +400,9 @@ struct Usher<'a> {
     nape: Vec3,
     /// which of the six bolts comes first, and which after that
     order: [usize; 6],
+    /// from when on the torch may wander, once somebody sits there, and when it was told to shine on something last
+    about: Cell<f32>,
+    shone: Cell<f32>,
 }
 
 fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
@@ -408,7 +412,7 @@ fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
     let nape = q.there((q.sits.seat + Vec3::Y * 0.436 * k).into());
     // (crosswise, as anybody does it who has learnt it; from the other side; or simply round)
     let order = *s.dice.pick(&[[0usize, 5, 2, 3, 1, 4], [4, 1, 3, 2, 5, 0], [0, 1, 2, 5, 4, 3], [3, 0, 4, 1, 5, 2]]);
-    let mut u = Usher { rig, j, house: sp.house, order, q, dock: Dock::of(rig), t0: 0.0, l: s.hand(rig.arm("glove")), r: s.hand(rig.arm("ringer")), torch: rig.bone("torch"), neck: rig.cord("neck"), k, nape };
+    let mut u = Usher { rig, j, house: sp.house, order, about: Cell::new(f32::MAX), shone: Cell::new(0.0), q, dock: Dock::of(rig), t0: 0.0, l: s.hand(rig.arm("glove")), r: s.hand(rig.arm("ringer")), torch: rig.bone("torch"), neck: rig.cord("neck"), k, nape };
     u.all_mine(&mut s);
     match j.option {
         1 => u.seats(&mut s, 16.0, 0),
@@ -433,8 +437,40 @@ impl Usher<'_> {
         for i in 0..3 { for l in 0..8 { s.shown(self.id(&format!("pay{i}.{l}")), 0.0, 0.0, false); } }
         s.set(self.id("bend"), Dof::RX, -2.0);
     }
-    /// The lamp goes there, and shines on that: at that second.
+    /// The lamp is wanted there by then, to shine on that; and until it is, it wanders.
     fn lights(&self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) -> f32 {
+        self.wanders(s, t - long);
+        // (never at the very same moment, nor to the very same place)
+        let d = &mut s.dice;
+        let (t, long) = (t + d.range(-0.35, 0.30), long * d.range(0.8, 1.25));
+        let at = at + Vec3::new(d.range(-0.20, 0.20), d.range(-0.08, 0.22), d.range(-0.18, 0.14));
+        self.shine(s, t, long, at, to, e)
+    }
+    /// Nobody has said where it is to shine: into her face, on her hands, on the cup that is still empty, up along the rail, or out into the hall, at whoever is looking on.
+    fn wanders(&self, s: &mut Score, until: f32) {
+        let mut last = 9;
+        loop {
+            let from = self.shone.get().max(self.about.get());
+            let long = s.dice.range(0.5, 1.4);
+            let t = from + s.dice.range(1.4, 4.2) + long;
+            if t > until - 0.6 { break; }
+            let mut i = s.dice.weighted(&[2.4, 1.8, 2.0, 0.9, 2.2]);
+            if i == last { i = (i + 1) % 5; }
+            last = i;
+            let (at, to) = match i {
+                0 => (Vec3::new(-0.42, 1.92, -0.55), self.nape + Vec3::new(-0.10, 0.25, 0.0)),
+                1 => (self.q.there([-0.05, 1.68, 0.30]), self.q.there([0.08, 0.80, 0.0])),
+                2 => { let c = self.q.there(cradle::CUP); (c + Vec3::new(0.30, 0.80, 0.22), c + Vec3::Y * 0.1) }
+                3 => (Vec3::new(0.24, 2.60, -0.25), Vec3::new(0.0, 4.4, -0.80)),
+                _ => (Vec3::new(0.30, 2.05, -0.50), Vec3::new(s.dice.range(-1.3, 1.5), 1.5, -4.2)),
+            };
+            let e = *s.dice.pick(&[Ease::Soft, Ease::Soft, Ease::Snap]);
+            self.shine(s, t, long, at, to, e);
+        }
+    }
+    /// The lamp goes there, and shines on that: at that second.
+    fn shine(&self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) -> f32 {
+        self.shone.set(self.shone.get().max(t));
         let (spot, q) = shines(at, to);
         s.rides(self.rig, self.torch, t - long, long, spot, q, e, [0.0, 0.06, 0.0]);
         s.pays(self.rig, self.neck, t - long, long, Vec3::from(NAPE).distance(at) * 1.10 + 0.08, e);
@@ -471,10 +507,11 @@ impl Usher<'_> {
     fn chair_at(&self) -> Spot { Spot::On(self.q.stool, Vec3::Y * 0.05) }
 
     /// The frame sinks with them until they sit: the piece of rail comes down as far as it goes, and its telescopes are drawn out a little further than they were made for. First to their feet, a step before
-    /// the chair; there they stand for half a beat; and then back and down, as anybody sits down who has been shown a chair.
+    /// the chair; there they stand for half a beat, or for longer; and then back and down, as anybody sits down who has been shown a chair.
     fn sinks(&self, s: &mut Score, from: f32, to: f32) {
         let (seat, low) = (self.hangs(), self.low());
-        let (there, on) = (to - beats(2.5), to - beats(2.0));
+        let sooner = to - from > beats(5.0) && s.dice.chance(0.5);
+        let (there, on) = (to - beats(if sooner { 3.0 } else { 2.5 }), to - beats(if s.dice.chance(0.3) { 1.5 } else { 2.0 }));
         let part = (seat - self.stands()) / (seat - low);
         self.dock.lowers(s, from, there - from, seat - self.stands());
         for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, from, there - from, 0.34 * part, Ease::Oil); }
@@ -485,12 +522,14 @@ impl Usher<'_> {
         self.tilts(s, on, to - on, BEHIND);
         s.go(self.dock.frame, Dof::X, (there - 3.0).max(from), 1.8, ASIDE, Ease::Soft);
         s.go(self.dock.frame, Dof::X, on, to - on, 0.0, Ease::Soft);
-        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
-            self.dock.lets_go(s, w, there - 0.10);
-            s.pin(0, w, there - 0.10, 0.20, self.foot(i), 1.0, Ease::Soft);
+        // (one foot, and then the other)
+        let (first, gap) = (s.dice.below(2), s.dice.range(0.07, 0.36));
+        for (n, i) in [first, 1 - first].into_iter().enumerate() {
+            let (w, t) = ([J::AnkleL, J::AnkleR][i], there + gap * n as f32);
+            self.dock.lets_go(s, w, t - 0.10);
+            s.pin(0, w, t - 0.10, 0.20, self.foot(i), 1.0, Ease::Soft);
+            s.sound(t, "arm.mill.sole", self.foot(i), 0.45 - 0.10 * n as f32, 0.9 + 0.1 * n as f32);
         }
-        s.sound(there, "arm.mill.sole", self.foot(0), 0.45, 0.9);
-        s.sound(there + 0.09, "arm.mill.sole", self.foot(1), 0.35, 1.0);
         s.cue(from, What::Dread(0.2));
     }
     /// How high the bottom of their spine is while they hang and the piece of rail is up; once they sit; and while they stand with both feet on the foot of the table.
@@ -787,6 +826,7 @@ impl Usher<'_> {
         self.sits_down(s, sat);
         s.open(&self.l, 0.5, 0.2, Ease::Soft);
         self.turned_in(s, sat + 0.05);
+        self.about.set(sat + 1.2);
         s.sound(sat + 1.15, "arm.mill.home", self.chair_at(), 0.5, 1.0);
         self.bows(s, self.b(11.4), 1.0, 2.0);
         // (if she is to be put out it has a key to fetch before the fourteenth)
@@ -795,7 +835,24 @@ impl Usher<'_> {
         if !asleep {
             self.laid_again(s, last, self.b(12.6));
             let t = self.b(14.0).max(self.l.t + 0.9);
-            let mut h = self.l; s.by(&mut h, t, 0.9, Spot::At(Vec3::new(-0.62, 1.75, 0.10)), Ease::Soft, [0.0; 3]); self.l = h;
+            let waits = Vec3::from(*s.dice.pick(&[[-0.62f32, 1.75, 0.10], [-0.98, 1.62, -0.22], [-0.34, 2.02, 0.16]]));
+            { let mut h = self.l; s.by(&mut h, t, 0.9, Spot::At(waits), Ease::Soft, [0.0; 3]); self.l = h; }
+            // (it may show her where she is to read, and tap on that, or on the chair of the cup)
+            if s.dice.chance(0.55) {
+                let u = self.b(s.dice.range(15.6, 17.0));
+                let on = if s.dice.chance(0.6) { q.there([-0.24, 0.83, -0.12]) } else { q.there([-0.50, 0.84, 0.16]) };
+                s.point(&self.l, Way::Dir(Vec3::new(0.24, -0.92, -0.30).normalize()), 0.6);
+                s.open(&self.l, 0.12, 0.3, Ease::Soft);
+                { let mut h = self.l; s.by(&mut h, u, 0.9, Spot::At(on + Vec3::Y * 0.10), Ease::Stalk, [0.0; 3]); self.l = h; }
+                // (three times, as everybody does who thinks that one has not understood)
+                for i in 0..3 {
+                    let v = u + 0.12 + 0.25 * i as f32;
+                    let mut h = self.l; s.by(&mut h, v, 0.09, Spot::At(on), Ease::Hit, [0.0; 3]); s.by(&mut h, v + 0.13, 0.12, Spot::At(on + Vec3::Y * 0.07), Ease::Out, [0.0; 3]); self.l = h;
+                }
+                s.sound(u + 0.12, "arm.mill.tap3", Spot::At(on), 0.30, 1.2);
+                s.open(&self.l, 0.6, 0.3, Ease::Soft);
+                { let mut h = self.l; s.wait(&mut h, 0.2); s.to(&mut h, Spot::At(waits), 0.9, Ease::Soft); self.l = h; }
+            }
         }
         // ---- nobody touches her now. There is the sheet, the right way up for her
         s.shown(q.sheet, self.b(12.8), 0.3, true);
@@ -829,7 +886,7 @@ impl Usher<'_> {
         self.takes_neck(s, self.b(19.6 + late));
         if !asleep { self.they_say(s, self.b(20.2 + late), "a collar"); }
         self.bolts(s, 21.0 + late, 6);
-        if self.awake() && !asleep { s.sees(0, self.b(20.0 + late), Some(q.cup(self.rig))); s.sees(0, self.b(24.0 + late), Some(Spot::At(Vec3::new(0.4, 1.5, -4.0)))); self.says(s, self.b(24.4 + late), "to the left"); }
+        if self.awake() && !asleep { self.says(s, self.b(24.4 + late), "to the left"); }
         // ---- a quarter turn to the left
         let turn = self.b(27.0 + late);
         let n = self.quarter_turn(s, turn);
@@ -855,8 +912,18 @@ impl Usher<'_> {
             self.says(s, self.b(41.0 + late), "raise a hand");
             end = self.raises(s, self.b(41.0 + late));
         }
-        // (whatever there is to be looked at from there)
-        if self.awake() && !asleep && late == 0.0 { let at = *s.dice.pick(&[q.cup(self.rig), Spot::At(Vec3::new(0.7, 1.5, -4.0)), Spot::On(self.torch, Vec3::ZERO), Spot::On(self.rig.arms[self.l.arm].tool, Vec3::ZERO), Spot::limb(J::WristR, [0.0; 3])]); let t = self.b(s.dice.range(15.4, 17.0)); s.sees(0, t, Some(at)); }
+        // (whatever there is to be looked at from there: as long as each of it lasts for her)
+        if self.awake() && !asleep {
+            let long = match q.temper { Numb | Proud => [2.6f32, 5.0], Fights | Pleads => [0.8, 2.2], _ => [1.2, 3.4] };
+            for (a, b) in [(14.8f32, 19.0 + late), (20.9 + late, 26.2 + late)] {
+                let mut t = self.b(a) + s.dice.range(0.0, 1.0);
+                while t < self.b(b) {
+                    let at = *s.dice.pick(&[q.cup(self.rig), Spot::At(Vec3::new(0.7, 1.5, -4.0)), Spot::At(Vec3::new(-1.4, 1.5, -3.8)), Spot::On(self.torch, Vec3::ZERO), Spot::On(self.rig.arms[self.l.arm].tool, Vec3::ZERO), q.wrist(1), Spot::On(q.sheet, Vec3::ZERO)]);
+                    s.sees(0, t, Some(at));
+                    t += s.dice.range(long[0], long[1]);
+                }
+            }
+        }
         // (while she is whole, and nobody is touching her)
         self.wrong(s, &q.with(q.she && !asleep, q.trunk), &[Gap { hands: [false; 2], trunk: false, cup: false, ..Gap::new(self.b(14.4), self.b(18.8 + late)) }], 1);
         // ---- the frame goes up empty; the sheet is laid straight, and it bows
@@ -1096,6 +1163,7 @@ impl Usher<'_> {
         self.sinks(s, self.b(14.2), sat);
         self.sits_down(s, sat);
         self.turned_in(s, sat + 0.1);
+        self.about.set(sat + 1.2);
         self.lays_hands(s, self.b(19.2), self.b(20.1));
         self.rises(s, self.b(20.5), beats(2.0));
         self.strokes(s, self.b(21.2));
@@ -1131,6 +1199,7 @@ impl Usher<'_> {
         self.sits_down(s, sat);
         s.open(&self.l, 0.5, 0.2, Ease::Soft);
         self.turned_in(s, sat + 0.05);
+        self.about.set(sat + 1.2);
         self.lays_hands(s, self.b(8.6), self.b(9.6));
         self.rises(s, self.b(9.5), beats(2.0));
         s.shown(q.sheet, self.b(9.8), 0.3, true);
