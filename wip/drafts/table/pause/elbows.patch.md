diff --git a/rust/crates/bloom_core/src/anim/grasp.rs b/rust/crates/bloom_core/src/anim/grasp.rs
index e1e419a..bbff28d 100644
--- a/rust/crates/bloom_core/src/anim/grasp.rs
+++ b/rust/crates/bloom_core/src/anim/grasp.rs
@@ -113,6 +113,7 @@ impl Hold {
             bent: h.bent,
             palm: h.palm.map(|p| p.map(|(way, much)| (room.transform_vector3(way), much))),
             sits: h.sits,
+            elbows: h.elbows,
         }
     }
 }
diff --git a/rust/crates/bloom_core/src/anim/held.rs b/rust/crates/bloom_core/src/anim/held.rs
index cf7e14d..95140b0 100644
--- a/rust/crates/bloom_core/src/anim/held.rs
+++ b/rust/crates/bloom_core/src/anim/held.rs
@@ -75,6 +75,8 @@ pub struct Hold {
     pub palm: [Option<(Vec3, f32)>; 2],
     /// they sit on something, 0 .. 1: their thighs lie on it, level, the knees together, and their skirt over their knees
     pub sits: f32,
+    /// their elbows are up and out, 0 .. 1, as far as something has their wrists: whoever leans far over a table does not go through the edge of it
+    pub elbows: f32,
 }
 impl Hold {
     fn numb(&self, s: Seat) -> bool {
@@ -83,7 +85,7 @@ impl Hold {
 }
 impl Default for Hold {
     fn default() -> Hold {
-        Hold { seat: Affine3A::from_translation(Vec3::Y), neck: false, pins: vec![], fight: 0.0, sees: None, fold: 0.0, play: [0.0; 4], lifts: 0.0, floor: None, fist: [None; 2], numb: 0, mask: Mask::default(), asks: None, bent: [[None; 4]; 2], palm: [None; 2], sits: 0.0 }
+        Hold { seat: Affine3A::from_translation(Vec3::Y), neck: false, pins: vec![], fight: 0.0, sees: None, fold: 0.0, play: [0.0; 4], lifts: 0.0, floor: None, fist: [None; 2], numb: 0, mask: Mask::default(), asks: None, bent: [[None; 4]; 2], palm: [None; 2], sits: 0.0, elbows: 0.0 }
     }
 }
 
@@ -1524,7 +1526,8 @@ impl Animator {
                 // (limp, an elbow falls; and whoever pulls turns it out)
                 let pulls = beside(base * stands_out(arm, side, base.inverse() * line, g.want.flare[i]), line).normalize_or(own_pole);
                 let hangs = if arm { beside(down, line) + beside(own_pole, line) * 0.35 } else { beside(own_pole, line) + beside(down, line) * 0.35 }.normalize_or(own_pole);
-                falls.lerp(hangs.lerp(pulls, might).normalize_or(pulls), ease(firm)).normalize_or(pulls).cross(line)
+                let folds = falls.lerp(hangs.lerp(pulls, might).normalize_or(pulls), ease(firm)).normalize_or(pulls);
+                if arm && h.elbows > 0.0 { folds.lerp(beside(base * Vec3::new(side * 0.8, 1.3, 1.0), line).normalize_or(folds), ease(h.elbows)).normalize_or(folds).cross(line) } else { folds.cross(line) }
             } else if arm {
                 falls.cross(line)
             } else {
@@ -2186,6 +2189,18 @@ pub mod tests {
                 let palm = a.node().unwrap().transform_vector3(r * Vec3::X);
                 assert!(palm.dot(down) > 0.9, "{class:?} at {t:.2}: the palm looks {palm:.2}");
             });
+            // ---- and with their elbows up, if a machine says so: higher than they would have them, and the wrist where it was
+            let on = Vec3::from(seat.translation) + seat.transform_vector3(Vec3::new(-0.18, 0.12, -0.26) * a.shape.s);
+            let mut high = |elbows: f32| {
+                let mut y = 0.0;
+                go(&mut a, &m, 3.0, &mut |_| Hold { seat, pins: vec![Pin { on: B::HandL, off: Vec3::ZERO, at: on, firm: 1.0 }], elbows, fight: 0.4, ..Default::default() }, &|_| {}, &mut |a, t| if t > 2.0 {
+                    y = at(a, B::FArmL).y;
+                    assert!((at(a, B::HandL) - on).length() < 0.03, "{class:?} at {t:.2}: their wrist is somewhere else");
+                });
+                y
+            };
+            let (low, up) = (high(0.0), high(1.0));
+            assert!(up > low + 0.03, "{class:?}: their elbow is at {low:.2}, and with it up at {up:.2}");
         }
     }
 
