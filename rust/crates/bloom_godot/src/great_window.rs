//! The window of a great house over the street: whoever goes round on the wheels in there goes by on it, one in every bar of two beats, as high as a house.
//!
//! In the hall itself that is the great lamp and its shadow picture (`great_shade.rs`). Out here there is no hall: from the street it is not even loaded. So the window is told where whoever hangs on the wheels is, what of
//! that falls on the glass is worked out here ([`falls_on`]), and the glass draws them (`godot/shaders/great_window.gdshader`).

use crate::conv;
use crate::great::Great;
use crate::great_shade::{beat, up_there, Place};
use crate::works::{Here, Moment};
use bloom_core::life::mill::look::Seen;
use glam::{Affine3A, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{MeshInstance3D, QuadMesh, ShaderMaterial};
use godot::prelude::*;

/// So many of them are on it at a time, at the most.
const SHADES: usize = 16;
/// The middle of whoever hangs in a frame, under its rail, metres.
const MIDDLE: f32 = 1.85;

/// A window: its middle, in the house's own room, as one sees it from the street; half as wide and as high as it is; is it round? How far it is from bar to bar: nought, if it stands behind panes and bars that the house has already; and
/// less than that, if there is no glass at all and it burns behind it: then one sees nothing but whoever goes by before that.
#[derive(Clone, Copy, Debug)]
pub struct Window { pub at: Vec3, pub half: Vec2, pub round: bool, pub bars: f32 }

/// Where the middle of somebody falls on the glass, metres from the middle of that, and how many times as large as they are: the lamp stands at `lamp`, they hang under a rail at `p`. Nothing, if they are not between the
/// two, or go by beside it.
pub fn falls_on(w: &Window, lamp: Vec3, p: Vec3) -> Option<(Vec2, f32)> {
    let p = p - Vec3::Y * MIDDLE;
    if p.z < w.at.z + 0.5 || p.z > lamp.z - 1.5 { return None; }
    let k = (lamp.z - w.at.z) / (lamp.z - p.z);
    let q = lamp + (p - lamp) * k - w.at;
    let on = q.x.abs() < w.half.x + 0.6 * k && q.y.abs() < w.half.y + 1.6 * k;
    on.then_some((Vec2::new(q.x, q.y), k))
}

#[derive(Default)]
pub struct Glass {
    node: Option<(Gd<MeshInstance3D>, Gd<ShaderMaterial>)>,
    many: usize,
}
impl Drop for Glass {
    fn drop(&mut self) {
        if let Some((n, _)) = self.node.as_mut().filter(|n| n.0.is_instance_valid()) { n.queue_free(); }
    }
}
impl Glass {
    /// Once in every picture, of a great house.
    pub fn show(&mut self, h: &Here, g: &Great, m: &mut Moment) {
        let Some(w) = &g.window else { return };
        let (_, mat) = self.node.get_or_insert_with(|| {
            let mut mesh = QuadMesh::new_gd();
            mesh.set_size(Vector2::new(w.half.x * 2.0, w.half.y * 2.0));
            let mut mat = crate::world::shader("res://shaders/great_window.gdshader");
            mat.set_shader_parameter("size", &Vector4::new(w.half.x, w.half.y, w.round as u8 as f32, w.bars).to_variant());
            let hue = g.shade(0).hue;
            mat.set_shader_parameter("lamp", &Vector4::new(hue[0], hue[1], hue[2], 1.0).to_variant());
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&mesh);
            n.set_material_override(&mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_as_top_level(true);
            // (it looks at the street: a card looks along its own z)
            n.set_transform(conv::xf(&(h.room * Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(std::f32::consts::PI), w.at)), 1.0));
            m.on.add_child(&n);
            (n, mat)
        });
        // ---- how strong the lamp is that stands behind it: it goes out when she is tapped
        let lit = up_there(beat(h));
        let mut out = PackedVector4Array::new();
        let lamp: &Place = g.shade(0);
        for (way, on) in h.look.ways.iter().filter(|w| w.id.starts_with("great") || w.id.starts_with("small")).map(|w| (w.tr, &w.on)) {
            for (s, p) in on.iter().filter(|q| !matches!(q.1.is, Seen::Empty)) {
                let _ = p;
                if out.len() >= SHADES { break; }
                // (the picture is a hair behind the word, and here nobody sees that)
                if let Some((q, k)) = falls_on(w, lamp.from, g.net.way(way).at(*s).0) { out.push(Vector4::new(-q.x, q.y, k, lit)); }
            }
        }
        let many = out.len();
        if many > 0 || self.many > 0 {
            while out.len() < SHADES { out.push(Vector4::ZERO); }
            mat.set_shader_parameter("shades", &out.to_variant());
        }
        self.many = many;
        let hue = lamp.hue;
        mat.set_shader_parameter("lamp", &Vector4::new(hue[0], hue[1], hue[2], 0.10 + 0.90 * lit).to_variant());
        mat.set_shader_parameter("fires", &(if lit > 0.5 { 0.35 } else { 0.9 } * m.air.fume().1).to_variant());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> (Window, Vec3) {
        (Window { at: Vec3::new(46.0, 19.0, 25.0), half: Vec2::splat(7.0), round: true, bars: 3.0 }, Vec3::new(54.0, 18.5, 78.1))
    }
    /// Whoever hangs right before the glass is as large on it as they are; half way to the lamp they are twice as large; behind the lamp, and out in the street, there is nothing of them.
    #[test]
    fn whoever_goes_by_is_larger_the_nearer_the_lamp() {
        let (w, l) = window();
        let near = falls_on(&w, l, Vec3::new(46.0, 20.05, 26.0)).unwrap();
        assert!((near.1 - 1.0).abs() < 0.03, "{near:?}");
        let half = falls_on(&w, l, Vec3::new(50.0, 20.05, (78.1 + 25.0) * 0.5)).unwrap();
        assert!((half.1 - 2.0).abs() < 0.01 && half.0.x.abs() < 0.1, "{half:?}");
        assert!(falls_on(&w, l, Vec3::new(50.0, 20.05, 80.0)).is_none() && falls_on(&w, l, Vec3::new(46.0, 20.05, 20.0)).is_none());
        assert!(falls_on(&w, l, Vec3::new(62.0, 20.05, 40.0)).is_none(), "beside it nobody is seen");
    }
}
