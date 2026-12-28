//! Taking the roofs off, for whoever looks down on it all.
//!
//! The shaders leave out whatever is more than so far above the ground it stands on
//! (`lid.gdshaderinc`). How high the ground is they read from a small picture of the country round
//! whatever is looked at, which is drawn on another thread and again whenever one has moved on.
//! Solid blocks have two shaders, for one that can be cut costs a good deal more to draw.

use crate::conv;
use crate::world::BloomWorld;
use godot::classes::base_material_3d::{CullMode, Flags as MatFlag, ShadingMode};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, RenderingServer, ResourceLoader, Shader, StandardMaterial3D};
use godot::prelude::*;
use parking_lot::Mutex;
use std::sync::Arc;

/// So many points to a side, and so many metres between two of them.
const N: usize = 160;
const STEP: f32 = 2.0;
/// How far above its ground a house is cut.
const ABOVE: f32 = 1.95;
/// And how far below it there is darkness: solid things have nothing inside them, and through
/// one that is cut one would look out at the sky on the other side of the world.
const BELOW: f32 = 12.0;

/// Heights, and whether there is a house, for each point; and where the first of them is.
struct Relief {
    high: Vec<f32>,
    built: Vec<bool>,
    at: (f32, f32),
}

#[derive(Default)]
pub struct Lid {
    on: bool,
    /// where the picture there is begins
    at: Option<(f32, f32)>,
    asked: bool,
    done: Arc<Mutex<Option<Relief>>>,
    /// the heights themselves, for whoever points at something, and how far above them the cut is
    land: Vec<f32>,
    above: f32,
    dark: Option<Gd<MeshInstance3D>>,
}

impl Lid {
    /// How high the cut is over a point.
    fn over(&self, x: f32, z: f32) -> Option<f32> {
        let (x0, z0) = self.at?;
        let (i, k) = (((x - x0) / STEP).floor(), ((z - z0) / STEP).floor());
        (i >= 0.0 && k >= 0.0 && i < N as f32 && k < N as f32).then(|| self.land[k as usize * N + i as usize] + self.above)
    }
}

/// A black sheet that lies under the country like its own shadow. (A point every eight metres is
/// plenty for something nobody looks at.)
fn darkness(h: &[f32], x: f32, z: f32) -> Gd<ArrayMesh> {
    const EACH: usize = 4;
    const M: usize = N / EACH;
    let at = |i: usize| ((i * EACH) as f32 + 0.5) * STEP;
    let v: Vec<Vector3> = (0..M * M).map(|i| Vector3::new(x + at(i % M), h[i / M * EACH * N + i % M * EACH] - BELOW, z + at(i / M))).collect();
    let ix: Vec<i32> = (0..M - 1)
        .flat_map(|k| (0..M - 1).map(move |i| (k * M + i) as i32))
        .flat_map(|a| { let n = M as i32; [a, a + 1, a + n, a + 1, a + n + 1, a + n] })
        .collect();
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(v).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(ix).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    let mut s = StandardMaterial3D::new_gd();
    s.set_shading_mode(ShadingMode::UNSHADED);
    s.set_cull_mode(CullMode::DISABLED);
    s.set_albedo(Color::from_rgb(0.004, 0.005, 0.006));
    s.set_flag(MatFlag::DISABLE_FOG, true);
    m.surface_set_material(0, &s);
    m
}

fn solid(open: bool) -> Option<Gd<Shader>> {
    ResourceLoader::singleton().load(if open { "res://shaders/voxel_open.gdshader" } else { "res://shaders/voxel_solid.gdshader" }).and_then(|r| r.try_cast::<Shader>().ok())
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Take the roofs off, looking at `focus`, or put them on again. To be called again and again
    /// while they are off: raising `focus` above the ground lifts the cut by as much, a storey at
    /// a time.
    #[func]
    fn lid(&mut self, off: bool, focus: Vector3) {
        let Some(land) = self.land.clone() else { return };
        let mut rs = RenderingServer::singleton();
        if !off {
            if self.lid.on {
                self.lid.on = false;
                if let Some(d) = &mut self.lid.dark {
                    d.set_visible(false);
                }
                rs.global_shader_parameter_set("lid_at", &Vector4::ZERO.to_variant());
                self.solid_shader(false);
            }
            return;
        }
        let half = N as f32 * STEP * 0.5;
        let done = self.lid.done.lock().take();
        if let Some(Relief { high: h, built, at: (x, z) }) = done {
            let bytes: Vec<u8> = h.iter().zip(&built).flat_map(|(v, b)| [v.to_le_bytes(), (*b as u8 as f32).to_le_bytes()]).flatten().collect();
            if let Some(t) = Image::create_from_data(N as i32, N as i32, false, Format::RGF, &PackedByteArray::from(bytes)).and_then(|i| ImageTexture::create_from_image(&i)) {
                rs.global_shader_parameter_set("lid_land", &t.to_variant());
                let sheet = darkness(&h, x, z);
                if self.lid.dark.is_none() {
                    let mut d = MeshInstance3D::new_alloc();
                    d.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                    self.base_mut().add_child(&d);
                    self.lid.dark = Some(d);
                }
                if let Some(d) = &mut self.lid.dark {
                    d.set_mesh(&sheet);
                }
                (self.lid.at, self.lid.land) = (Some((x, z)), h);
            }
            self.lid.asked = false;
        }
        let near = self.lid.at.is_some_and(|(x, z)| (x + half - focus.x).abs().max((z + half - focus.z).abs()) < half * 0.4);
        if !near && !self.lid.asked {
            self.lid.asked = true;
            let (out, land) = (self.lid.done.clone(), land.clone());
            let (x0, z0) = (((focus.x - half) / STEP).floor() * STEP, ((focus.z - half) / STEP).floor() * STEP);
            bloom_core::crew::run("roofer", move || {
                // each point stands for the middle of its texel
                let at = |i: usize| (i as f32 + 0.5) * STEP;
                let spots = || (0..N * N).map(|i| (x0 + at(i % N), z0 + at(i / N)));
                let high = spots().map(|(x, z)| land.level(x, z)).collect();
                let built = spots().map(|(x, z)| land.lot_at(x as i32, z as i32).is_some()).collect();
                *out.lock() = Some(Relief { high, built, at: (x0, z0) });
            });
        }
        let Some((x, z)) = self.lid.at else { return };
        if !self.lid.on {
            self.lid.on = true;
            if let Some(d) = &mut self.lid.dark {
                d.set_visible(true);
            }
            self.solid_shader(true);
        }
        // whole storeys, so that the cut does not creep up a wall
        let up = ((focus.y - land.level(focus.x, focus.z)) / 4.0 + 0.35).floor().max(0.0) * 4.0;
        self.lid.above = ABOVE + up;
        rs.global_shader_parameter_set("lid_at", &Vector4::new(x, z, 1.0 / (N as f32 * STEP), self.lid.above).to_variant());
    }

    /// How far along a line of sight it gets below the cut: nothing above that is there to be
    /// pointed at.
    #[func]
    fn lid_to(&self, from: Vector3, dir: Vector3) -> f32 {
        if !self.lid.on || dir.y >= -0.02 {
            return 0.0;
        }
        let d = dir.normalized();
        let mut t = 0.0;
        while t < 400.0 {
            let p = from + d * t;
            match self.lid.over(p.x, p.z) {
                Some(h) if p.y > h => t += ((p.y - h) * 0.35).clamp(0.1, 6.0),
                _ => break,
            }
        }
        t
    }
    /// What a place is called: the town, or the sort of country.
    #[func]
    fn name_at(&self, p: Vector3) -> GString {
        let Some(l) = &self.land else { return GString::new() };
        match l.town_at(p.x as i32, p.z as i32) {
            Some(t) => GString::from(l.history.places[t.place as usize].name.as_str()),
            None => "open country".into(),
        }
    }

    /// How high the ground is out of doors at a point.
    #[func]
    fn land_at(&self, p: Vector3) -> f32 {
        self.land.as_ref().map_or(conv::g3(p).y, |l| l.level(p.x, p.z))
    }
}

impl BloomWorld {
    fn solid_shader(&self, open: bool) {
        if let (Some(mut m), Some(s)) = (self.terrain.as_ref().and_then(|t| t.bind().solid.clone()), solid(open)) {
            m.set_shader(&s);
        }
        if let Some(mut t) = self.terrain.clone() {
            t.bind_mut().see_all(open);
        }
    }
}
