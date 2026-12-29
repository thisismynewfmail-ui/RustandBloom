//! What lies about in a scrap works and is nobody: an arm, a trunk rolled flat, a block of whatever there was.
//!
//! Each of them has one node for as long as it is in sight, whoever has it just now, a grip or a table or a belt ([`Moment::lies`](crate::works::Moment::lies)). So it goes from one to
//! the other as it is, and nothing is taken away and hung up again under one's eyes. Limbs are drawn by whoever draws limbs (`parts.rs`); blocks are packed here, on a thread of their own.

use crate::cast::meets_box;
use crate::parts::{self, Bit};
use bloom_core::droid::pressed::{self, How};
use bloom_core::droid::Lump;
use bloom_core::life::mill::look::{Piece, Seen};
use bloom_core::life::mill::victims::clip;
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

/// For so many pictures something stays where it was when nobody says where it is: the one who lets go and the one who takes hold do not always see it in the same one.
const MINDS: u32 = 30;
/// Of so many blocks it is remembered what they look like, seen or not; and for so many pictures at least.
const MOST: usize = 60;
const LONG: u32 = 900;

/// One of them.
struct Good {
    bit: Bit,
    beat: u32,
    /// where it was put last, as whoever put it there said it: a limb by its joint, a block by its middle
    at: Affine3A,
}
/// A block that is to be packed.
struct Job {
    key: u64,
    of: Arc<[Lump]>,
    how: How,
    seed: u32,
    lot: u32,
}
struct Packer {
    jobs: Sender<Job>,
    done: Receiver<(u64, parts::Cut)>,
    asked: FxHashSet<u64>,
}
impl Packer {
    fn new() -> Packer {
        let (jobs, rx) = unbounded::<Job>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("packer", move || {
            while let Ok(j) = rx.recv() {
                let b = pressed::of_parts(&j.of, j.how, 0.0, j.seed, (j.lot > 0).then_some(j.lot));
                if tx.send((j.key, parts::cut(b))).is_err() { return; }
            }
        });
        Packer { jobs, done, asked: FxHashSet::default() }
    }
}

/// What tells a block from every other, and whether it is a cube or as flat as a door: whatever has been through the rolls, and not into the cube after that.
pub(crate) fn block(key: u64, p: &Piece, of: &[Lump]) -> (u64, How) {
    let flat = [clip("mangle"), clip("cuber")].map(|c| c.is_some_and(|c| p.plate.clips >> c & 1 == 1)) == [true, false];
    (of.iter().fold(key ^ flat as u64, |k, l| k.rotate_left(7) ^ l.key()), if flat { How::Plate } else { How::Cube })
}

#[derive(Default)]
pub struct Goods {
    all: FxHashMap<u64, Good>,
    beat: u32,
    packer: Option<Packer>,
    forms: FxHashMap<u64, (parts::Look, u32)>,
}
impl Goods {
    /// From here on it is the next picture. Whatever nobody has spoken of for a while is not to be seen any more.
    pub fn turns(&mut self) {
        self.beat = self.beat.wrapping_add(1);
        let b = self.beat;
        self.all.retain(|_, g| b.wrapping_sub(g.beat) <= MINDS);
        // (one in a picture is hung up: whoever draws has to wait for that)
        if let Some((k, c)) = self.packer.as_mut().and_then(|p| { let q = p.done.try_recv().ok()?; p.asked.remove(&q.0); Some(q) }) { self.forms.insert(k, (parts::serve(c), b)); }
        if self.forms.len() > MOST { self.forms.retain(|_, f| b.wrapping_sub(f.1) < LONG); }
    }
    /// It is there in this picture, and seen: a limb where its joint is, whatever has been pressed where its middle is. Is it? (It takes a moment until one has been drawn.) `cell`: how light it
    /// is at a place, for whoever has to know.
    pub fn lies(&mut self, key: u64, p: &Piece, at: &Affine3A, on: &mut Gd<Node3D>, cell: &mut dyn FnMut() -> Vector4) -> bool {
        let b = self.beat;
        // (light is looked at now and then: nothing here goes that fast)
        let looks = b.wrapping_add(key as u32) % 6 == 0;
        let fresh = !self.all.contains_key(&key);
        let g = self.all.entry(key).or_insert_with(|| Good { bit: Bit::default(), beat: b, at: *at });
        (g.beat, g.at) = (b, *at);
        let was = g.bit.there();
        let there = match &p.is {
            Seen::Part(l) => g.bit.hang(on, l, at, 1),
            Seen::Block(of) => {
                let form = block(key, p, of).0;
                match self.forms.get_mut(&form) { Some(q) => { q.1 = b; g.bit.bear(on, form, &q.0, at, 1); true } None => false }
            }
            _ => { g.bit.clear(); false }
        };
        if !there {
            self.expects(key, p);
            return false;
        }
        if looks || fresh || !was { g.bit.cell(cell()); }
        true
    }
    /// It is going to lie about soon: have it ready by then. (Until it has come off somebody, or out of a press, it is somebody else's to draw.)
    pub fn expects(&mut self, key: u64, p: &Piece) {
        match &p.is {
            Seen::Part(l) => { parts::look(l); }
            Seen::Block(of) => {
                let (form, how) = block(key, p, of);
                if let Some(q) = self.forms.get_mut(&form) { q.1 = self.beat; return; }
                let w = self.packer.get_or_insert_with(Packer::new);
                if w.asked.insert(form) { let _ = w.jobs.send(Job { key: form, of: of.clone(), how, seed: p.tok, lot: p.plate.lot }); }
            }
            _ => {}
        }
    }
    /// Where it was drawn last, if it has a node.
    pub fn lay(&self, key: u64) -> Option<Affine3A> {
        self.all.get(&key).map(|g| g.at)
    }
    /// It is not there any more, from now on: it is on somebody, or gone.
    pub fn none(&mut self, key: u64) {
        self.all.remove(&key);
    }
    pub fn count(&self) -> usize {
        self.all.len()
    }
    /// Where it lies, if one sees it.
    pub fn at(&self, key: u64) -> Option<Vec3> {
        self.all.get(&key).filter(|g| g.bit.there()).map(|g| g.at.translation.into())
    }
    /// Does a line of sight meet it where it lies? How far off; and its corners, in the world.
    pub fn met(&self, key: u64, p: &Piece, eye: Vec3, dir: Vec3, reach: f32) -> Option<(f32, [Vec3; 8])> {
        let g = self.all.get(&key).filter(|g| g.bit.there() && (Vec3::from(g.at.translation) - eye).length() < reach + 1.6)?;
        let (lo, hi, root) = g.bit.fills()?;
        // (a limb hangs by its joint, and that is not where its own nought is)
        let at = if matches!(p.is, Seen::Part(_)) { g.at * root.inverse() } else { g.at };
        let t = meets_box(eye, dir, &at, lo - 0.03, hi + 0.03).filter(|t| *t < reach)?;
        Some((t, std::array::from_fn(|i| at.transform_point3(Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })))))
    }
}
