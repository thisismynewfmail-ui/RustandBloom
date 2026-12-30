//! The boards over the boxes of a great house (`civ/own/great/boards.rs`): who is in there just now, in four numbers of half a metre. A board turns over when somebody else stands in its box; and as everybody on a wall stands in their next box
//! in the same moment, ninety of them turn over at once, and one hears it all over the hall.
//!
//! All of them together are one heap of cards. Each is told what there was on it, what there is, and since when; and then the leaves fall by themselves, through every number between the two (`godot/shaders/great_boards.gdshader`). As long
//! as nobody comes and nobody goes they cost nothing.

use crate::conv;
use crate::great::{black, Great};
use crate::works::{Here, Moment, WAY};
use bloom_core::civ::own::great::boards::{boards, SIZE};
use bloom_core::civ::own::mill::layout;
use bloom_core::life::mill::look::Station;
use glam::{Affine3A, Quat, Vec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, Image, ImageTexture, MultiMesh, MultiMeshInstance3D, ShaderMaterial};
use godot::prelude::*;

/// So many of them there are at the most: the glass has room for no more.
const MOST: usize = 112;
/// If nobody has come into a box for so long, seconds, there is nothing on its board any more: that is a little longer than somebody needs for the way from one box to the next.
const GONE: f32 = 29.5;
/// The last leaf of a board has fallen so long after the first, seconds.
const TURNS: f32 = 1.4;
/// So far off one hears them, metres: they are everywhere.
const COMES: f32 = 9.0;
/// No number.
const NONE: f32 = -1.0;

/// Ten numbers as somebody has painted them with a broad brush and a ruler, six squares wide and ten high.
const NUMERALS: [[&str; 10]; 10] = [
    [".####.", "##..##", "##..##", "##..##", "##..##", "##..##", "##..##", "##..##", "##..##", ".####."],
    ["..##..", ".###..", "####..", "..##..", "..##..", "..##..", "..##..", "..##..", "..##..", "######"],
    [".####.", "##..##", "....##", "....##", "...##.", "..##..", ".##...", "##....", "##....", "######"],
    [".####.", "##..##", "....##", "....##", "..###.", "....##", "....##", "....##", "##..##", ".####."],
    ["...##.", "..###.", "..###.", ".####.", ".#.##.", "##.##.", "######", "...##.", "...##.", "...##."],
    ["######", "##....", "##....", "#####.", "....##", "....##", "....##", "....##", "##..##", ".####."],
    [".####.", "##..##", "##....", "##....", "#####.", "##..##", "##..##", "##..##", "##..##", ".####."],
    ["######", "....##", "....##", "...##.", "...##.", "..##..", "..##..", ".##...", ".##...", ".##..."],
    [".####.", "##..##", "##..##", "##..##", ".####.", "##..##", "##..##", "##..##", "##..##", ".####."],
    [".####.", "##..##", "##..##", "##..##", "##..##", ".#####", "....##", "....##", "##..##", ".####."],
];
/// A leaf with a number on it, in squares; and there is one more of them than there are numbers, with nothing on it.
const LEAF: [usize; 2] = [10, 14];

/// All of them beside one another, as the glass wants them: white where there is paint.
fn painted() -> Vec<u8> {
    let w = LEAF[0] * (NUMERALS.len() + 1);
    let mut v = vec![0u8; w * LEAF[1]];
    for (n, rows) in NUMERALS.iter().enumerate() { for (y, row) in rows.iter().enumerate() { for (x, c) in row.bytes().enumerate() { if c == b'#' { v[(y + 2) * w + n * LEAF[0] + 2 + x] = 255; } } } }
    v
}
/// The number that belongs on the board of a box: that of whoever is in it. As long as somebody is on their way into it there is still the one of whoever was in it before.
fn who_is_in(s: Option<&Station>, was: f32) -> f32 {
    let Some(s) = s else { return NONE };
    match s.doing.as_ref().and_then(|d| d.who.iter().flatten().map(|p| p.plate.lot).find(|l| *l > 0)) {
        Some(l) => (l % 10_000) as f32,
        None if s.empty > GONE => NONE,
        None => was,
    }
}

struct One { st: usize, at: Vec3, right: bool, was: f32, shows: f32, since: f32, lit: f32 }

#[derive(Default)]
pub struct Boards {
    node: Option<(Gd<MultiMeshInstance3D>, Gd<ShaderMaterial>)>,
    all: Vec<One>,
    /// a clock of their own, seconds
    now: f32,
    /// has one been in there in the last picture? Whoever has only just come in finds everything as it is
    here: bool,
}
impl Drop for Boards {
    fn drop(&mut self) {
        if let Some((n, _)) = self.node.as_mut().filter(|n| n.0.is_instance_valid()) { n.queue_free(); }
    }
}
impl Boards {
    fn hangs(&mut self, h: &Here, g: &Great, m: &mut Moment) {
        // (in a hall in which the machines stand otherwise than in the house there are none)
        let stands = layout(h.house);
        let same = |id: &str| g.plan.machines.iter().position(|q| q.id == id && stands.machine(id).is_some_and(|w| w.at.translation.distance(q.at.translation) < 0.1));
        let all: Vec<_> = boards(h.house).iter().filter_map(|b| Some((same(b.of)?, b))).take(MOST).collect();
        let mut many = MultiMesh::new_gd();
        many.set_transform_format(TransformFormat::TRANSFORM_3D);
        many.set_mesh(&mesh());
        many.set_instance_count(all.len() as i32);
        for (i, (_, b)) in all.iter().enumerate() { many.set_instance_transform(i as i32, conv::xf(&(h.room * faces(b.at, b.left)), 1.0)); }
        let mut mat = crate::world::shader("res://shaders/great_boards.gdshader");
        let (w, tall) = ((LEAF[0] * (NUMERALS.len() + 1)) as i32, LEAF[1] as i32);
        if let Some(t) = Image::create_from_data(w, tall, false, Format::R8, &PackedByteArray::from(painted().as_slice())).and_then(|i| ImageTexture::create_from_image(&i)) { mat.set_shader_parameter("numerals", &t.to_variant()); }
        // (the left wall is warm and the right one cold, as all the lamps there are; in the black house the left one is red)
        if black(h.house) == 1 { mat.set_shader_parameter("lamp_left", &Vector3::new(1.0, 0.20, 0.08).to_variant()); }
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&many);
        node.set_material_override(&mat);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        node.set_as_top_level(true);
        m.on.add_child(&node);
        self.all = all.into_iter().map(|(st, b)| One { st, at: h.room.transform_point3(b.at), right: !b.left, was: NONE, shows: NONE, since: -99.0, lit: -1.0 }).collect();
        self.node = Some((node, mat));
    }
    /// Once in every picture, of a great house. `lit`: how much light a lamp at such a place has just now.
    pub fn show(&mut self, h: &Here, g: &Great, lit: &dyn Fn(Vec3) -> f32, m: &mut Moment) {
        if self.node.is_none() { self.hangs(h, g, m); }
        // ---- from the street nobody sees into the hall
        let (lo, hi) = g.inside();
        let p = h.room.inverse().transform_point3(m.eye);
        let inside = p.cmpge(lo - 1.0).all() && p.cmple(hi + 1.0).all();
        let fresh = inside && !std::mem::replace(&mut self.here, inside);
        let Some((node, mat)) = &mut self.node else { return };
        if node.is_visible() != inside { node.set_visible(inside); }
        if !inside { return; }
        self.now += m.dt;
        let mut told = fresh;
        for o in &mut self.all {
            if h.news || fresh {
                let s = h.look.stations.get(o.st).filter(|s| s.st as usize == o.st).or_else(|| h.look.stations.iter().find(|s| s.st as usize == o.st));
                let is = who_is_in(s, o.shows);
                if is != o.shows {
                    (o.was, o.shows, o.since) = if fresh { (is, is, self.now - 99.0) } else { (o.shows, is, self.now) };
                    told = true;
                }
            }
            let l = lit(o.at);
            if (l - o.lit).abs() > 0.02 { o.lit = l; told = true; }
        }
        if told {
            let mut v: Vec<Vector4> = self.all.iter().map(|o| Vector4::new(o.was, o.shows, o.since, o.lit.clamp(0.0, 1.5) + if o.right { 2.0 } else { 0.0 })).collect();
            v.resize(MOST, Vector4::ZERO);
            mat.set_shader_parameter("shows", &PackedVector4Array::from(v).to_variant());
        }
        mat.set_shader_parameter("now", &self.now.to_variant());
        // ---- and what one hears of it
        let turn: Vec<&One> = self.all.iter().filter(|o| o.was != o.shows && self.now - o.since < TURNS).collect();
        let Some(near) = turn.iter().map(|o| o.at).min_by(|a, b| a.distance_squared(m.eye).total_cmp(&b.distance_squared(m.eye))) else { return };
        let from = m.eye + (near - m.eye).clamp_length_max(COMES);
        let loud = (0.16 + 0.05 * turn.len() as f32).min(0.85);
        for (k, high) in [1.0, 1.27, 0.82].into_iter().enumerate().take(1 + turn.len() / 8) { m.hums.push((WAY | h.no << 32 | 0x3800_0001 + k as u64, "arm.on.mill.drums", from, loud * [1.0, 0.8, 0.8][k], high)); }
    }
}
/// How a board hangs whose face is there: on the left wall it looks to the right hand of whoever comes in from the street and goes to the fires, on the right wall to the left.
fn faces(at: Vec3, left: bool) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(if left { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 }), at)
}

/// So wide is a leaf, and so far from the middle of one to the middle of the next; half as high as two of them, one over the other.
const WIDE: f32 = 0.36;
const STEP: f32 = 0.40;
const HALF: f32 = 0.25;
/// One of them: a case of iron with a hood over it; in it four windows, in each of them one leaf above and one below; and one before those that falls. It looks along its z. (What a corner belongs to is said in its second pair of numbers:
/// which of the four, and 0 iron, 1 the leaf above, 2 the one below, 3 the one that falls, 4 the hood.)
fn mesh() -> Gd<ArrayMesh> {
    let mut b = Heap::default();
    let (w, h, d) = (SIZE[0] * 0.5, SIZE[1] * 0.5, SIZE[2]);
    let p = Vec3::new;
    // ---- what stands round the windows
    b.flat([-w, HALF, w, h], 0.0, 0.0, 0);
    b.flat([-w, -h, w, -HALF], 0.0, 0.0, 0);
    let edge = |i: usize| (i as f32 - 2.0) * STEP;
    for i in 0..5 {
        let (l, r) = (if i == 0 { -w } else { edge(i) - (STEP - WIDE) * 0.5 }, if i == 4 { w } else { edge(i) + (STEP - WIDE) * 0.5 });
        b.flat([l, -HALF, r, HALF], 0.0, 0.0, 0);
    }
    // ---- the case behind that, and the hood
    b.four([p(-w, -h, 0.0), p(-w, h, 0.0), p(-w, h, -d), p(-w, -h, -d)], -Vec3::X, 0);
    b.four([p(w, -h, 0.0), p(w, h, 0.0), p(w, h, -d), p(w, -h, -d)], Vec3::X, 0);
    b.four([p(-w, -h, 0.0), p(w, -h, 0.0), p(w, -h, -d), p(-w, -h, -d)], -Vec3::Y, 0);
    b.four([p(-w, -h, -d), p(w, -h, -d), p(w, h, -d), p(-w, h, -d)], -Vec3::Z, 0);
    b.four([p(-w, h, 0.0), p(w, h, 0.0), p(w, h - 0.05, 0.14), p(-w, h - 0.05, 0.14)], Vec3::new(0.0, 0.94, 0.34), 4);
    // ---- and the leaves
    for i in 0..4 {
        let x = (i as f32 - 1.5) * STEP;
        b.flat([x - WIDE * 0.5, 0.0, x + WIDE * 0.5, HALF], -0.045, i as f32, 1);
        b.flat([x - WIDE * 0.5, -HALF, x + WIDE * 0.5, 0.0], -0.045, i as f32, 2);
        b.flat([x - WIDE * 0.5, 0.0, x + WIDE * 0.5, HALF], -0.030, i as f32, 3);
    }
    b.done()
}
#[derive(Default)]
struct Heap { at: Vec<Vec3>, out: Vec<Vec3>, on: Vec<Vec2>, of: Vec<Vec2>, idx: Vec<i32> }
impl Heap {
    /// A card that looks along z, from one corner to the other. On it one counts from the left to the right, and upwards or downwards from where the leaves are folded.
    fn flat(&mut self, [x0, y0, x1, y1]: [f32; 4], z: f32, which: f32, part: u8) {
        let on = |x: f32, y: f32| Vec2::new((x - x0) / (x1 - x0), y.abs() / HALF * 0.5);
        let v = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        self.put(v.map(|(x, y)| Vec3::new(x, y, z)), Vec3::Z, v.map(|(x, y)| on(x, y)), Vec2::new(which, part as f32));
    }
    fn four(&mut self, v: [Vec3; 4], out: Vec3, part: u8) {
        self.put(v, out, [Vec2::ZERO; 4], Vec2::new(0.0, part as f32));
    }
    fn put(&mut self, v: [Vec3; 4], out: Vec3, on: [Vec2; 4], of: Vec2) {
        let i = self.at.len() as i32;
        for k in 0..4 { self.at.push(v[k]); self.out.push(out); self.on.push(on[k]); self.of.push(of); }
        self.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    fn done(self) -> Gd<ArrayMesh> {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let three = |v: Vec<Vec3>| PackedVector3Array::from(v.into_iter().map(conv::v3).collect::<Vec<_>>());
        let two = |v: Vec<Vec2>| PackedVector2Array::from(v.into_iter().map(|q| Vector2::new(q.x, q.y)).collect::<Vec<_>>());
        a.set(ArrayType::VERTEX.ord() as usize, &three(self.at).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &three(self.out).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &two(self.on).to_variant());
        a.set(ArrayType::TEX_UV2.ord() as usize, &two(self.of).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(self.idx).to_variant());
        let mut m = ArrayMesh::new_gd();
        m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number is six squares wide and ten high, no two look the same, and what is beside the last of them is empty.
    #[test]
    fn ten_numbers_are_painted() {
        assert!(NUMERALS.iter().flatten().all(|r| r.len() == 6));
        for (i, a) in NUMERALS.iter().enumerate() { for b in &NUMERALS[..i] { assert!(a.iter().zip(b).map(|(x, y)| x.bytes().zip(y.bytes()).filter(|(p, q)| p != q).count()).sum::<usize>() >= 2); } }
        let (v, w) = (painted(), LEAF[0] * 11);
        assert_eq!(v.len(), w * LEAF[1]);
        let ink = |n: usize| (0..v.len()).filter(|i| i % w / LEAF[0] == n && v[*i] > 0).count();
        assert!((0..10).all(|n| ink(n) > 20) && ink(10) == 0);
    }
    /// A board on the left wall looks to the middle of the hall, and so does one on the right; and whoever stands before either reads it from the left to the right.
    #[test]
    fn both_walls_look_into_the_hall() {
        for (a, left) in [(26.0f32, true), (66.0, false)] {
            let at = Vec3::new(92.0 - a, -8.0, 40.0);
            let t = faces(at, left);
            let out = t.transform_vector3(Vec3::Z);
            assert!((Vec3::new(46.0, -8.0, 40.0) - at).normalize().dot(out) > 0.999, "{out}");
            // (the right hand of whoever looks at it)
            let hand = (-out).cross(Vec3::Y);
            assert!(hand.dot(t.transform_vector3(Vec3::X)) > 0.999);
        }
    }
    /// Whoever is in a box is on its board. While the next one is on their way there is still the last one on it; and if nobody comes there is nothing on it after half a minute.
    #[test]
    fn whoever_is_in_there_is_on_it() {
        let s = |empty: f32| Station { st: 0, id: "strip.a", make: "strip", doing: None, halt: false, stuck: false, dark: false, still: false, heads: vec![], state: 0.0, empty };
        assert_eq!(who_is_in(Some(&s(5.0)), 417.0), 417.0);
        assert_eq!(who_is_in(Some(&s(40.0)), 417.0), NONE);
        assert_eq!(who_is_in(None, 417.0), NONE);
    }
}
