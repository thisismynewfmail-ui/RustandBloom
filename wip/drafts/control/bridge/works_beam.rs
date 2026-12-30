//! The lamp on the roof of the cabin in a great works. Whatever has been picked out on the tube of the master desk is picked out down there: a narrow light goes through the hall to it, over the walls and down their storeys, and stays on it wherever
//! it goes. Whoever it falls on looks up.
//!
//! It hangs outside, at the edge of the roof on the side where whatever it is about is, so that nothing of the cabin stands in its way; and it takes its time: as long as an arm would take that swings it round.

use crate::conv;
use crate::great::{self, Great};
use crate::mill_air::Cone;
use crate::works::{Here, Moment};
use bloom_mill::flow::{St, Tok};
use glam::{Affine3A, Mat3, Vec3};
use godot::classes::light_3d::Param;
use godot::classes::SpotLight3D;
use godot::prelude::*;

/// What has been picked out: a station, or somebody by their docket.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picked { Station(St), Whom(Tok) }

/// The middle of the cabin, in the house's own room, and how far from it the lamp hangs on its rail, on the flat; how high that is.
const CABIN: Vec3 = Vec3::new(46.0, -20.2, 54.0);
const RAIL: f32 = 6.9;
/// How wide it opens, degrees from its middle; and how far it goes, metres.
const WIDE: f32 = 3.6;
const FAR: f32 = 64.0;

#[derive(Default)]
pub struct Beam {
    light: Option<Gd<SpotLight3D>>,
    /// where it points, in the house's own room, and how strongly it burns, 0 .. 1
    at: Option<Vec3>,
    much: f32,
}
impl Drop for Beam {
    fn drop(&mut self) {
        if let Some(l) = self.light.as_mut().filter(|l| l.is_instance_valid()) { l.queue_free(); }
    }
}
/// Where it hangs for something that is there.
fn hangs(at: Vec3) -> Vec3 {
    let d = (at - CABIN).with_y(0.0).normalize_or(Vec3::NEG_Z);
    // (the roof is square, and the rail goes round it)
    CABIN + d * RAIL / d.x.abs().max(d.z.abs()).max(0.7071)
}
/// So much of the way it goes over in a picture that takes so long: from one side of the hall to the other in about a second.
fn swings(was: Vec3, to: Vec3, dt: f32) -> Vec3 {
    let k = 1.0 - (-dt * 4.2).exp();
    was.lerp(to, k)
}
impl Beam {
    /// Once in every picture, of a great house.
    pub fn show(&mut self, h: &Here, g: &Great, what: Option<Picked>, m: &mut Moment) {
        let to = what.and_then(|w| match w {
            Picked::Station(s) => g.plan.machines.get(s as usize).map(|q| q.spot([0.0, 1.3, -0.3])),
            Picked::Whom(t) => {
                let on = h.look.ways.iter().find_map(|w| w.on.iter().find(|p| p.1.tok == t).map(|p| (w, p)));
                // (on a rail it is the middle of whoever hangs from it, and not the hook)
                on.map(|(w, p)| g.net.way(w.tr).at(p.0).0 - Vec3::Y * if w.id.starts_with("river") { -0.2 } else { 1.5 })
                    .or_else(|| h.look.stations.iter().find(|s| s.doing.as_ref().is_some_and(|d| d.who.iter().flatten().any(|p| p.tok == t))).and_then(|s| g.plan.machines.get(s.st as usize)).map(|q| q.spot([0.0, 1.3, -0.3])))
            }
        });
        self.much = (self.much + if to.is_some() { m.dt * 2.4 } else { -m.dt * 1.6 }).clamp(0.0, 1.0);
        if let Some(to) = to { self.at = Some(self.at.map_or(to, |was| swings(was, to, m.dt))); }
        let (Some(at), true) = (self.at, self.much > 0.0) else {
            self.at = None;
            if let Some(l) = self.light.as_mut().filter(|l| l.is_visible()) { l.set_visible(false); }
            return;
        };
        let from = hangs(at);
        let way = h.room.transform_vector3((at - from).normalize_or(Vec3::NEG_Y));
        let (from, to) = (h.room.transform_point3(from), h.room.transform_point3(at));
        let hue = if great::black(h.house) == 1 { [1.0, 0.50, 0.40] } else { [0.92, 1.0, 0.90] };
        let l = self.light.get_or_insert_with(|| {
            let mut l = SpotLight3D::new_alloc();
            l.set_as_top_level(true);
            l.set_param(Param::SPECULAR, 0.25);
            l.set_param(Param::ATTENUATION, 0.35);
            l.set_param(Param::SPOT_ATTENUATION, 1.4);
            l.set_param(Param::SPOT_ANGLE, WIDE);
            l.set_param(Param::RANGE, FAR);
            let c = |v: f32| v.powf(1.0 / 2.2);
            l.set_color(Color::from_rgb(c(hue[0]), c(hue[1]), c(hue[2])));
            m.on.add_child(&l);
            l
        });
        l.set_visible(true);
        let z = -way;
        let x = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y }.cross(z).normalize();
        l.set_transform(conv::xf(&Affine3A::from_mat3_translation(Mat3::from_cols(x, z.cross(x), z), from), 1.0));
        // (the further it is, the more it takes to be seen there at all)
        let far = from.distance(to);
        l.set_param(Param::ENERGY, self.much * (7.0 + 0.28 * far));
        // ---- and what one sees of it in the air
        m.air.cones.push(Cone { at: from, way, hue, power: 1.5 * self.much, reach: far.min(46.0), wide: (WIDE + 0.6).to_radians().cos() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever it points, it hangs beside the cabin and not in it, on the side where that is.
    #[test]
    fn nothing_of_the_cabin_stands_in_its_way() {
        for (x, z, y) in [(74.0, 30.0, -6.0), (18.0, 78.0, -41.0), (46.0, 84.7, -48.0), (46.0, 27.9, 12.0), (19.0, 54.0, -20.0)] {
            let at = Vec3::new(x, y, z);
            let from = hangs(at);
            for i in 0..=60 {
                let p = from.lerp(at, i as f32 / 60.0);
                let inside = (p.x - 46.0).abs() < 6.0 && (p.z - 54.0).abs() < 6.0 && (-28.0..-20.8).contains(&p.y);
                assert!(!inside, "to {at} it goes through the cabin at {p}");
            }
        }
    }
    /// It is there within two seconds, from wherever it was.
    #[test]
    fn it_swings_over_and_is_there() {
        let (mut p, to) = (Vec3::new(74.0, -6.0, 30.0), Vec3::new(18.0, -41.0, 78.0));
        for _ in 0..120 { p = swings(p, to, 1.0 / 60.0); }
        assert!(p.distance(to) < 0.1, "{p}");
    }
}
