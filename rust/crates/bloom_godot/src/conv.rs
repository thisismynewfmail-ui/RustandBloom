//! Conversions between core data and Godot resources.

use bloom_core::body::mesh::Surf;
use bloom_core::color::Canvas;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture};
use godot::prelude::*;

pub fn v3(v: glam::Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
pub fn g3(v: Vector3) -> glam::Vec3 {
    glam::Vec3::new(v.x, v.y, v.z)
}

/// Tell something that moves how it is lit, and what has come down on it.
pub fn lit(m: &mut Gd<godot::classes::MeshInstance3D>, l: &bloom_core::world::lit::Lit) {
    let c = l.cell;
    m.set_instance_shader_parameter("cell_light", &Vector4::new(c[0], c[1], c[2], c[3]).to_variant());
    m.set_instance_shader_parameter("lamp_from", &Vector4::new(l.from.x, l.from.y, l.from.z, l.sun).to_variant());
    m.set_instance_shader_parameter("weathered", &Vector4::new(l.wet, l.snow, l.dust, 0.0).to_variant());
}

/// A skinning matrix with its translation brought from texels to metres.
pub fn xf(m: &glam::Affine3A, scale: f32) -> Transform3D {
    let (x, y, z, t) = (m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis, m.translation);
    Transform3D::new(
        Basis::from_cols(Vector3::new(x.x, x.y, x.z), Vector3::new(y.x, y.y, y.z), Vector3::new(z.x, z.y, z.z)),
        Vector3::new(t.x, t.y, t.z) * scale,
    )
}

/// Append a skinned surface. Returns its index.
pub fn add_skinned(mesh: &mut Gd<ArrayMesh>, s: &Surf) -> i32 {
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let p3 = |v: &Vec<[f32; 3]>| PackedVector3Array::from(v.iter().map(|p| Vector3::new(p[0], p[1], p[2])).collect::<Vec<_>>());
    a.set(ArrayType::VERTEX.ord() as usize, &p3(&s.pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &p3(&s.nrm).to_variant());
    a.set(
        ArrayType::TEX_UV.ord() as usize,
        &PackedVector2Array::from(s.uv.iter().map(|p| Vector2::new(p[0], p[1])).collect::<Vec<_>>()).to_variant(),
    );
    a.set(
        ArrayType::COLOR.ord() as usize,
        &PackedColorArray::from(s.col.iter().map(|c| Color::from_rgba8(c[0], c[1], c[2], c[3])).collect::<Vec<_>>()).to_variant(),
    );
    a.set(
        ArrayType::BONES.ord() as usize,
        &PackedInt32Array::from(s.bone.iter().flat_map(|b| b.map(|x| x as i32)).collect::<Vec<_>>()).to_variant(),
    );
    a.set(
        ArrayType::WEIGHTS.ord() as usize,
        &PackedFloat32Array::from(s.wgt.iter().flat_map(|w| *w).collect::<Vec<_>>()).to_variant(),
    );
    a.set(
        ArrayType::INDEX.ord() as usize,
        &PackedInt32Array::from(s.idx.iter().map(|i| *i as i32).collect::<Vec<_>>()).to_variant(),
    );
    let _ = ArrayFormat::VERTEX;
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    mesh.get_surface_count() - 1
}

pub fn image(c: &Canvas, mips: bool) -> Gd<Image> {
    let data = PackedByteArray::from(c.bytes());
    let mut i = Image::create_from_data(c.w, c.h, false, Format::RGBA8, &data).expect("canvas size matches its data");
    if mips {
        i.generate_mipmaps();
    }
    i
}

pub fn texture(c: &Canvas, mips: bool) -> Gd<ImageTexture> {
    ImageTexture::create_from_image(&image(c, mips)).expect("valid image")
}
