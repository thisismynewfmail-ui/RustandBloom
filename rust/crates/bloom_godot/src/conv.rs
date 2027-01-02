//! Conversions between core data and Godot resources.

use bloom_core::body::mesh::Surf;
use bloom_core::color::Canvas;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, RenderingServer};
use godot::prelude::*;

pub fn v3(v: glam::Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
pub fn g3(v: Vector3) -> glam::Vec3 {
    glam::Vec3::new(v.x, v.y, v.z)
}

/// The lamps and the sky where something is, as the shaders have them.
pub fn cell(l: &bloom_core::world::lit::Lit) -> Vector4 {
    let c = l.cell;
    Vector4::new(c[0], c[1], c[2], c[3])
}
/// Tell something that moves how it is lit, and what has come down on it.
pub fn lit(m: &mut Gd<MeshInstance3D>, l: &bloom_core::world::lit::Lit) {
    m.set_instance_shader_parameter("cell_light", &cell(l).to_variant());
    m.set_instance_shader_parameter("lamp_from", &Vector4::new(l.from.x, l.from.y, l.from.z, l.sun).to_variant());
    m.set_instance_shader_parameter("weathered", &Vector4::new(l.wet, l.snow, l.dust, 0.0).to_variant());
}

/// Put something that is drawn on these layers: which cameras see it, and which lamps shine on it. Whatever is drawn already changes its layers by this and by nothing else.
///
/// The engine writes down for each lamp which bodies it shines on, and for each body which lamps; and when it strikes that out again it looks at the layers of both, as they are by then. Up to 4.7 it does
/// not mind if a body has changed its layers in between (`RendererSceneCull::instance_set_layer_mask`; it does since 4.8): the lamp goes, what is written down about it stays with the body, and when the
/// body moves next the game ends. That was so on every page about an android: the lamp that stands beside whoever is behind the glass shines on one layer only, on which they are for as long as the page
/// is open. So the body is taken out of the picture for the moment in which that happens, and everything about it is struck out while it still fits.
pub fn layers(node: &mut Gd<MeshInstance3D>, mask: u32) {
    if node.get_layer_mask() == mask {
        return;
    }
    let (mut rs, me) = (RenderingServer::singleton(), node.get_instance());
    rs.instance_set_visible(me, false);
    node.set_layer_mask(mask);
    rs.instance_set_visible(me, node.is_visible_in_tree());
}

/// A skinning matrix with its translation brought from texels to metres.
pub fn xf(m: &glam::Affine3A, scale: f32) -> Transform3D {
    let (x, y, z, t) = (m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis, m.translation);
    Transform3D::new(
        Basis::from_cols(Vector3::new(x.x, x.y, x.z), Vector3::new(y.x, y.y, y.z), Vector3::new(z.x, z.y, z.z)),
        Vector3::new(t.x, t.y, t.z) * scale,
    )
}

/// And back: whatever only turns, moves and stretches, in the engine's own measure.
pub fn af(t: &Transform3D) -> glam::Affine3A {
    glam::Affine3A::from_cols(g3(t.basis.col_a()).into(), g3(t.basis.col_b()).into(), g3(t.basis.col_c()).into(), g3(t.origin).into())
}

/// Bare faces as a mesh, each moved out by `off` the way it looks: for marks on things, which need no picture on them.
pub fn faces(q: &[([glam::Vec3; 4], glam::Vec3)], off: f32) -> Option<Gd<ArrayMesh>> {
    if q.is_empty() {
        return None;
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(q.iter().flat_map(|(p, n)| p.map(|p| v3(p + *n * off))).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(q.iter().flat_map(|(_, n)| [v3(*n); 4]).collect::<Vec<_>>()).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from((0..q.len() as i32).flat_map(|i| [0, 2, 1, 0, 3, 2].map(|k| i * 4 + k)).collect::<Vec<_>>()).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    Some(m)
}

/// Append a skinned surface. Returns its index.
pub fn add_skinned(mesh: &mut Gd<ArrayMesh>, s: &Surf) -> i32 {
    add(mesh, s, true)
}
/// The same for something that does not move: it has no use for bones.
pub fn add_still(mesh: &mut Gd<ArrayMesh>, s: &Surf) -> i32 {
    add(mesh, s, false)
}
fn add(mesh: &mut Gd<ArrayMesh>, s: &Surf, bones: bool) -> i32 {
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arrays(s, bones).upcast_any_array());
    mesh.get_surface_count() - 1
}
/// One with a line round it (`bloom_core::body::real`): which way that goes from each corner is written where others have a tangent.
pub fn add_inked(mesh: &mut Gd<ArrayMesh>, s: &Surf, ink: &[[f32; 4]], bones: bool) -> i32 {
    let mut a = arrays(s, bones);
    if ink.len() == s.pos.len() {
        a.set(ArrayType::TANGENT.ord() as usize, &PackedFloat32Array::from(ink.iter().flatten().copied().collect::<Vec<_>>()).to_variant());
    }
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    mesh.get_surface_count() - 1
}
/// A surface as the engine takes it: an array of arrays.
pub fn arrays(s: &Surf, bones: bool) -> VarArray {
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
    if bones {
        a.set(
            ArrayType::BONES.ord() as usize,
            &PackedInt32Array::from(s.bone.iter().flat_map(|b| b.map(|x| x as i32)).collect::<Vec<_>>()).to_variant(),
        );
        a.set(
            ArrayType::WEIGHTS.ord() as usize,
            &PackedFloat32Array::from(s.wgt.iter().flat_map(|w| *w).collect::<Vec<_>>()).to_variant(),
        );
    }
    a.set(
        ArrayType::INDEX.ord() as usize,
        &PackedInt32Array::from(s.idx.iter().map(|i| *i as i32).collect::<Vec<_>>()).to_variant(),
    );
    let _ = ArrayFormat::VERTEX;
    a
}

pub fn image(c: &Canvas, mips: bool) -> Gd<Image> {
    let data = PackedByteArray::from(c.bytes());
    // (whoever painted it may have made the smaller ones already: `body::real::with_smaller`)
    if c.px.len() > (c.w * c.h) as usize {
        return Image::create_from_data(c.w, c.h, true, Format::RGBA8, &data).expect("canvas size matches its data");
    }
    let mut i = Image::create_from_data(c.w, c.h, false, Format::RGBA8, &data).expect("canvas size matches its data");
    if mips {
        i.generate_mipmaps();
    }
    i
}

pub fn texture(c: &Canvas, mips: bool) -> Gd<ImageTexture> {
    ImageTexture::create_from_image(&image(c, mips)).expect("valid image")
}
