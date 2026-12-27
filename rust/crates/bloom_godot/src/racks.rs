//! What hangs in the racks of a gunsmith's and a watch house, lies in the cases of a museum, and in the black glass
//! where a star came down: the very weapons that are there. Which they are the stage knows (`Stage::on_show`), and how
//! they lie on what is a matter of the furniture (`counter::laid_out`); one that has been sold since is gone from its
//! pegs. A piece of furniture gets them all at once, when the gunsmith has finished the last of them.

use crate::arms::{self, Arm};
use crate::conv;
use crate::sim::Sim;
use bloom_arms::Piece;
use bloom_core::life::counter::laid_out;
use bloom_core::world::chunk::Store;
use glam::Vec3;
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// How far off they are still worth hanging up, metres. (Through a shop window from across the street.)
const FAR: f32 = 26.0;

struct Holder {
    root: Gd<Node3D>,
    arms: Vec<Arm>,
    /// which place each of them has
    list: Vec<(u8, Piece)>,
    kind: u16,
    pos: Vec3,
    light: Vector4,
    hung: bool,
    wanted: bool,
}

#[derive(Default)]
pub struct Racks {
    up: FxHashMap<u32, Holder>,
    look: f32,
}

fn light_at(store: &Store, q: Vec3) -> Vector4 {
    let c = (q + Vec3::Y * 0.6).floor().as_ivec3();
    let l = store.light(c.x, c.y, c.z);
    let q = |s: u32| (l >> s & 15) as f32 / 15.0;
    Vector4::new(q(8), q(4), q(0), q(12))
}

impl Racks {
    pub fn show(&mut self, dt: f32, cam: Vec3, parent: &mut Gd<Node3D>, store: &Store, sim: &Sim) {
        self.look -= dt;
        if self.look <= 0.0 {
            // (if somebody is busy with the stage it can wait for the next frame)
            if let Some(st) = sim.stage.try_lock() {
                let v = st.on_show(cam, FAR);
                drop(st);
                self.look = 0.45;
                self.survey(v, parent, store);
            }
        }
        // one piece of furniture a frame
        let Some(h) = self.up.values_mut().filter(|h| !h.hung).find(|h| h.list.iter().filter(|p| arms::look(&p.1, false).is_none()).count() == 0) else { return };
        h.hung = true;
        h.arms.clear();
        let at = laid_out(h.kind, &h.list);
        for ((_, p), at) in h.list.iter().zip(at) {
            let mut a = Arm::default();
            a.rest(&mut h.root, at.map(|_| *p), at.unwrap_or_default(), h.light, 1, false);
            h.arms.push(a);
        }
    }

    fn survey(&mut self, v: Vec<(bloom_core::world::props::Prop, Vec<(u8, Piece)>)>, parent: &mut Gd<Node3D>, store: &Store) {
        self.up.values_mut().for_each(|h| h.wanted = false);
        for (q, list) in v {
            let pos: Vec3 = q.pos.into();
            let light = light_at(store, pos);
            let same = self.up.get_mut(&q.id).filter(|h| h.kind == q.kind && h.pos == pos);
            match same {
                Some(h) => {
                    h.wanted = true;
                    if h.list != list || h.light != light {
                        // (what hung there stays until the rest is ready)
                        (h.list, h.light, h.hung) = (list, light, false);
                    }
                }
                None if list.is_empty() => {}
                None => {
                    let mut root = Node3D::new_alloc();
                    root.set_position(conv::v3(pos));
                    root.set_rotation(Vector3::new(0.0, q.yaw, 0.0));
                    parent.add_child(&root);
                    if let Some(h) = self.up.insert(q.id, Holder { root, arms: vec![], list, kind: q.kind, pos, light, hung: false, wanted: true }) {
                        h.root.free();
                    }
                }
            }
        }
        self.up.retain(|_, h| {
            if !h.wanted {
                h.arms.clear();
                h.root.queue_free();
            }
            h.wanted
        });
    }
}
