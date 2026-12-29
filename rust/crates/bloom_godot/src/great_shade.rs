//! The one great lamp of a great house, and whatever goes by before it.
//!
//! It hangs beside the neck of the great furnace, behind the wheels, and looks down the whole hall at the bare wall and the round window: so whoever hangs up there goes by on that wall as well, as high as a house, and
//! smaller again as they go. And when the furnace is tapped it goes out up there and on in her mouth, for as long as that takes, and then it is whoever crosses the floor before the fires.
//!
//! It is a lamp of the engine's, the only one that has a tile of the shadow picture to itself; its edges are hard, for so are the blocks it falls on. Everything that throws a shadow in it is drawn coarsely, or is
//! one of many (`works_many.rs`): at that distance a dot of it is as large as a hand.

use crate::conv;
use crate::great::{self, Great};
use crate::mill::Kind;
use crate::mill_air::Cone;
use crate::mill_lamps::LAMP;
use crate::works::{light_of, Here, Moment};
use bloom_mill::pulse::{gear, Pulse};
use bloom_mill::station::{self, Now};
use glam::{Affine3A, Mat3, Vec3};
use godot::classes::light_3d::Param;
use godot::classes::viewport::PositionalShadowAtlasQuadrantSubdiv as Tiles;
use godot::classes::{SpotLight3D, Viewport};
use godot::prelude::*;

/// A place at which it hangs: from where, at what, in the house's own room; what colour it is there, and how strong.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub from: Vec3, pub at: Vec3, pub hue: [f32; 3], pub power: f32 }
/// How far it reaches, metres, and half how wide it is, degrees.
const REACH: f32 = 95.0;
const WIDE: f32 = 50.0;
/// So many beats out of every [`gear::TAP`] it is in her mouth.
pub const TAPPED: f64 = 40.0;

/// Which beat of the house it is, to a hair.
pub fn beat(h: &Here) -> f64 {
    Pulse::default().at_secs(h.now)
}
/// How much of it there is up beside her neck, and how much in her mouth, 0 .. 1 each: it goes from the one to the other within a beat, and is nowhere for a moment.
fn where_it_is(beat: f64) -> [f32; 2] {
    let u = beat.max(0.0) % gear::TAP as f64;
    let k = |on: f64, off: f64| ((u - on).min(off - u).clamp(0.0, 1.0)) as f32;
    [k(TAPPED + 0.5, gear::TAP as f64 - 0.5), k(0.0, TAPPED - 0.5)]
}

/// How much of it there is up there just now, behind whoever hangs on the wheels.
pub fn up_there(beat: f64) -> f32 {
    where_it_is(beat)[0]
}

/// The lantern that one sees burn there, on an arm beside her neck; for the time of the tap it shuts its leaves. It is nobody's station (`station/old.rs`), and so it is hung up here.
const LANTERN: &str = "lantern";

#[derive(Default)]
pub struct Shade {
    light: Option<Gd<SpotLight3D>>,
    /// pictures since its leaves were turned last
    turned: u32,
    /// the picture whose first quarter it has taken for itself
    of: Option<Gd<Viewport>>,
}
impl Drop for Shade {
    fn drop(&mut self) {
        if let Some(l) = self.light.as_mut().filter(|l| l.is_instance_valid()) { l.queue_free(); }
        if let Some(v) = self.of.as_mut().filter(|v| v.is_instance_valid()) { v.set_positional_shadow_atlas_quadrant_subdiv(0, Tiles::SUBDIV_4); }
    }
}
impl Shade {
    /// The lantern itself.
    fn hangs(&mut self, h: &Here, g: &Great, m: &mut Moment) {
        // (in the hall to try things in it is one of the machines)
        if h.plan.machines.iter().any(|q| q.make == LANTERN) { return; }
        let Some(make) = station::by_id(LANTERN) else { return };
        let key = LAMP | h.no << 32 | 0xFF00;
        let kind = Kind { make: LANTERN, variant: 0, house: great::black(h.house), long: 100 };
        if !m.floor.put_under(key, kind, h.room * Affine3A::from_translation(g.shade(0).from + Vec3::Z * 0.1), None, light_of(h), m.on, false) { return; }
        self.turned += 1;
        if self.turned % 3 != 0 { return; }
        let Some(rig) = m.floor.rig(key) else { return };
        let mut pose = rig.still();
        (make.habit)(&rig, &kind.spec(), &mut pose, &Now { clock: m.clock, run: m.clock, rate: 1.0, awake: 1.0, seed: h.no as u32, beat: beat(h), ..Default::default() });
        let frame = rig.solve(&pose, &[]);
        m.floor.pose(key, &pose, &frame);
    }
    /// Once in every picture, in a great house. Says whether it burns: then whatever hangs, and the ways, throw a shadow.
    pub fn show(&mut self, h: &Here, m: &mut Moment) -> bool {
        if let Some(g) = great::known(h.house) { self.hangs(h, g, m); }
        let Some(g) = great::known(h.house).filter(|_| m.air.fine() >= 2) else {
            if let Some(l) = &mut self.light { l.set_visible(false); }
            return false;
        };
        let l = self.light.get_or_insert_with(|| {
            let mut l = SpotLight3D::new_alloc();
            l.set_as_top_level(true);
            l.set_shadow(true);
            l.set_param(Param::SPECULAR, 0.1);
            l.set_param(Param::RANGE, REACH);
            l.set_param(Param::SPOT_ANGLE, WIDE);
            l.set_param(Param::SPOT_ATTENUATION, 0.35);
            l.set_param(Param::ATTENUATION, 0.5);
            l.set_param(Param::SHADOW_BIAS, 0.08);
            l.set_param(Param::SHADOW_NORMAL_BIAS, 1.0);
            l.set_param(Param::SHADOW_BLUR, 0.0);
            m.on.add_child(&l);
            l
        });
        if self.of.is_none() {
            if let Some(mut v) = m.on.get_viewport() { v.set_positional_shadow_atlas_quadrant_subdiv(0, Tiles::SUBDIV_1); self.of = Some(v); }
        }
        let k = where_it_is(beat(h));
        let (i, much) = if k[1] > 0.0 { (1, k[1]) } else { (0, k[0]) };
        let p = Great::shade(g, i);
        let on = much > 0.01;
        if l.is_visible() != on { l.set_visible(on); }
        if !on { return false; }
        let (from, at) = (h.room.transform_point3(p.from), h.room.transform_point3(p.at));
        let z = (from - at).normalize_or(Vec3::Z);
        let x = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y }.cross(z).normalize();
        l.set_transform(conv::xf(&Affine3A::from_mat3_translation(Mat3::from_cols(x, z.cross(x), z), from), 1.0));
        let c = |v: f32| v.max(0.0).powf(1.0 / 2.2);
        l.set_color(Color::from_rgb(c(p.hue[0]), c(p.hue[1]), c(p.hue[2])));
        l.set_param(Param::ENERGY, p.power * much * m.air.dusk.shade);
        // (and one sees it: the smoke stands in its light, and whoever goes by before it is black)
        m.air.cones.push(Cone { at: from, way: -z, hue: p.hue, power: 1.6 * much * p.power, reach: 30.0, wide: (WIDE + 2.0).to_radians().cos() });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is up there or in her mouth, never in both, and out for a moment between the two; and it is in her mouth for as long as she is tapped.
    #[test]
    fn the_great_lamp_is_in_one_place_at_a_time() {
        for i in 0..5120 {
            let k = where_it_is(i as f64 * 0.1);
            assert!(k[0] * k[1] == 0.0, "at beat {}: {k:?}", i as f64 * 0.1);
        }
        assert_eq!(where_it_is(20.0), [0.0, 1.0]);
        assert_eq!(where_it_is(300.0), [1.0, 0.0]);
        assert_eq!(where_it_is(TAPPED), [0.0, 0.0]);
    }
}
