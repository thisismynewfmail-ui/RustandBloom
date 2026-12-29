//! What has come off somebody who was awake, and does not know it yet.
//!
//! A part that lies about is a mesh that does not move (`parts.rs`). For as long as there is still something going on in one
//! (`Stage::quick`) it has a second shape, the same arm with its hand closed or the same leg with its foot drawn up
//! (`droid::form::clenched`), and whoever draws it lets it go to and fro between the two (`_stir` in `fx.gd`). It is worked out on a
//! thread of its own the first time anybody asks: until then it lies there like any other.

use crate::parts::seen;
use crate::world::BloomWorld;
use crate::{conv, rig};
use bloom_core::droid::form::{self, Loose};
use bloom_core::world::parts;
use crossbeam_channel::{bounded, Receiver, TryRecvError};
use glam::Vec3;
use godot::builtin::AnyArray;
use godot::classes::mesh::{ArrayType, BlendShapeMode, PrimitiveType};
use godot::classes::ArrayMesh;
use godot::prelude::*;
use std::cell::RefCell;

/// A part as it lies, and where every corner of it is when it closes its hand, and which way it looks there.
type Both = Box<(Loose, Vec<(Vec3, Vec3)>)>;
enum Job {
    Drawing(Receiver<Both>),
    Drawn(Gd<ArrayMesh>),
}
/// How many of these are kept. (There are never many at once: it is over in half a minute.)
const MOST: usize = 24;
thread_local! {
    static JOBS: RefCell<Vec<(i64, Job)>> = const { RefCell::new(vec![]) };
}
/// Before the engine goes, everything that is its goes back.
pub fn give_back() {
    drop(JOBS.with(|v| std::mem::take(&mut *v.borrow_mut())));
}

fn hung_up(b: Both) -> Option<Gd<ArrayMesh>> {
    let (mut q, shut) = *b;
    // (the same piece out of the same sheet as the one that lies still)
    let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
    if q.body.idx.is_empty() || shut.len() != q.body.pos.len() {
        return None;
    }
    let v3 = |v: &mut dyn Iterator<Item = Vec3>| PackedVector3Array::from(v.map(conv::v3).collect::<Vec<_>>()).to_variant();
    let mut other = VarArray::new();
    other.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    other.set(ArrayType::VERTEX.ord() as usize, &v3(&mut shut.iter().map(|q| q.0)));
    other.set(ArrayType::NORMAL.ord() as usize, &v3(&mut shut.iter().map(|q| q.1)));
    let mut shapes: Array<AnyArray> = Array::new();
    shapes.push(other.upcast_any_array());
    let mut mesh = ArrayMesh::new_gd();
    mesh.set_blend_shape_mode(BlendShapeMode::NORMALIZED);
    mesh.add_blend_shape("shut");
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &conv::arrays(&q.body, false).upcast_any_array()).blend_shapes(&shapes).done();
    let mut skin = rig::skins()[0].duplicate_resource();
    skin.set_shader_parameter("atlas", &conv::texture(&sheet, true).to_variant());
    mesh.surface_set_material(0, &skin);
    // (it reaches a little further than it did)
    let more = Vec3::splat(0.12);
    mesh.set_custom_aabb(Aabb::new(conv::v3(q.lo - more), conv::v3(q.hi - q.lo + more * 2.0)));
    Some(mesh)
}

#[godot_api(secondary)]
impl BloomWorld {
    /// A part that has not stopped yet, by the number it is known by (`look`): the mesh of it with a second shape to it, `shut`, for
    /// `set_blend_shape_value(0, 0..1)`. Nothing, for as long as it takes to draw: until then it is the one that lies still.
    #[func]
    fn part_restless(look: i64) -> Option<Gd<ArrayMesh>> {
        JOBS.with_borrow_mut(|v| {
            let Some(k) = v.iter().position(|j| j.0 == look) else {
                let l = seen(look)?;
                let (tell, hears) = bounded(1);
                bloom_core::crew::run("fitter", move || {
                    let q = form::loose(&l);
                    let shut = form::clenched(&l, &q);
                    let _ = tell.send(Box::new((q, shut)));
                });
                if v.len() >= MOST {
                    v.remove(0);
                }
                v.push((look, Job::Drawing(hears)));
                return None;
            };
            if let Job::Drawn(m) = &v[k].1 {
                return Some(m.clone());
            }
            let Job::Drawing(hears) = &v[k].1 else { return None };
            match hears.try_recv() {
                Ok(b) => {
                    let m = hung_up(b)?;
                    v[k].1 = Job::Drawn(m.clone());
                    Some(m)
                }
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    v.remove(k);
                    None
                }
            }
        })
    }
}
