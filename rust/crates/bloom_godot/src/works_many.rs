//! Many of a kind, drawn as one.
//!
//! A wall of eighty heads, two rings of them over the galleries, a room full of arms on pegs, a stack of blocks with somebody in each of them. Whoever is near is somebody, with a doll and
//! a face of their own that looks about. A dozen metres off one sees that it is a head, whose it is and which way it looks, and no more than that; and a hundred dolls are some hundreds
//! of things to draw. So from there on a dozen of them are one model, put together on a thread out of what each of them looked like when they were last seen by themselves, one part to
//! each, and drawn as the machines are (`mill.rs`): where each of them is, is a line on the sheet. Whoever comes nearer has a doll again in the same picture, and in the same place.
//!
//! `works_ways.rs` says in every picture who is far off, and where ([`Many::far`]); as long as nothing has been put together for them they are drawn by themselves.

use crate::cast::Cast;
use crate::mill::{Cooked, Floor, Kind};
use bloom_core::body::build::PersonMesh;
use bloom_core::body::face::{self, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::PX;
use bloom_core::body::skeleton::{Frames, NB};
use bloom_core::color::Canvas;
use bloom_core::droid::pressed::{self, How};
use bloom_core::droid::{form, Lump};
use bloom_core::life::person::Id;
use bloom_core::world::parts;
use bloom_mill::rig::{Rig, Vert};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Vec2, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// So many are one model. It is not worth it for fewer than that at a time; and for so many pictures one waits whether there are more.
const MOST: usize = 12;
const LEAST: usize = 4;
const WAITS: u32 = 45;
/// Whoever has not been far off for so many pictures has to be put together with others anew.
const FORGETS: u32 = 1200;
/// Whoever is farther than that is one of many, and whoever is nearer than this is somebody again, metres.
pub const FAR: f32 = 13.0;
pub const NEAR: f32 = 11.0;
const NAME: &str = "many";
/// How many models there have ever been.
static MADE: AtomicU32 = AtomicU32::new(1);

/// What one of them looks like, for whoever puts them together.
pub enum Look {
    /// an arm, a leg, whatever is nobody: as it hangs by its joint
    Part(Lump),
    /// a block of nobody in particular, by its middle: what is in it, how it has been pressed, out of which mould, and under which number
    Block(Arc<[Lump]>, How, u32, u32),
    /// somebody, as they are drawn at this moment by themselves: what they are made of, how they hold themselves, their face; and from the place by which something has them to
    /// their own space
    Soul(Box<(PersonMesh, Frames, FaceState, Affine3A)>),
}
/// Where in a house they are, who are put together: a number for that, and how far it goes, in the house's own room.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub no: u32, pub lo: Vec3, pub hi: Vec3 }

struct Job { kind: Kind, v: Vec<(u64, Look)> }
struct Made { kind: Kind, cooked: Cooked, roots: Vec<Affine3A> }

/// Some of them, as one model.
struct Crowd {
    kind: Kind,
    key: u64,
    of: Place,
    who: Vec<u64>,
    /// from the place by which something has them to the space of their own corners
    roots: Vec<Affine3A>,
    /// where each of them is, as it stands on the sheet
    at: Vec<Affine3A>,
    /// has it come from whoever puts them together? And does it stand?
    came: bool,
    up: bool,
    /// in which picture each was last said to be far off; and is it put away?
    said: Vec<u32>,
    gone: Vec<bool>,
    /// how many places round them have been asked how light it is there, and have all of them been, once?
    lit: usize,
    bright: bool,
    /// seconds since any of them was seen, and who is looked for next
    unseen: f32,
    next: usize,
}
struct Waits { look: Look, of: Place, since: u32, said: u32 }
#[derive(Default)]
pub struct Many {
    shop: Option<(Sender<Job>, Receiver<Made>)>,
    all: Vec<Crowd>,
    at: FxHashMap<u64, (u64, usize)>,
    wait: FxHashMap<u64, Waits>,
    beat: u32,
    asked: u32,
    turn: usize,
}

/// What one of them looks like in the round: its corners, its two paintings, and from where something has it to there.
struct Seen { parts: [(Surf, Canvas); 2], root: Affine3A }
fn seen(l: Look) -> Seen {
    match l {
        Look::Part(l) => {
            let mut q = form::loose(&l);
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: [(q.body, sheet), (q.face, q.mien)], root: q.root.inverse() }
        }
        Look::Block(v, how, seed, lot) => {
            let mut q = pressed::of_parts(&v, how, 0.0, seed, (lot > 0).then_some(lot));
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: [(q.body, sheet), (q.face, q.mien)], root: Affine3A::IDENTITY }
        }
        Look::Soul(q) => {
            let (p, fr, mien, root) = *q;
            let skin: Vec<Affine3A> = (0..NB).map(|i| { let m = fr.skin(&p.rest, i); Affine3A { translation: m.translation / PX, ..m } }).collect();
            let bakes = |mut s: Surf| {
                for i in 0..s.pos.len() {
                    let (at, n) = (Vec3::from(s.pos[i]), Vec3::from(s.nrm[i]));
                    let (mut a, mut b) = (Vec3::ZERO, Vec3::ZERO);
                    for k in (0..4).filter(|k| s.wgt[i][*k] > 0.0) {
                        let m = &skin[s.bone[i][k] as usize];
                        a += m.transform_point3(at) * s.wgt[i][k];
                        b += m.transform_vector3(n) * s.wgt[i][k];
                    }
                    (s.pos[i], s.nrm[i]) = (a.into(), b.normalize_or(Vec3::Y).into());
                }
                s
            };
            let face = if p.face.idx.is_empty() { Canvas::new(1, 1) } else { face::paint(&p.look, &mien) };
            Seen { parts: [(bakes(p.body), p.atlas), (bakes(p.face), face)], root }
        }
    }
}
/// One model of them all: one part to each, in the order they come, and all their paintings on one sheet.
fn together(v: &[Arc<Seen>]) -> Rig {
    let all: Vec<&(Surf, Canvas)> = v.iter().flat_map(|s| s.parts.iter()).collect();
    // ---- the paintings side by side, the highest first, on lines that are lines in the smaller copies as well
    let up = |n: i32| (n + 3) / 4 * 4;
    let whole = |n: i32| (n.max(1) + 63) / 64 * 64;
    let mut order: Vec<usize> = (0..all.len()).filter(|i| !all[*i].0.idx.is_empty()).collect();
    order.sort_by_key(|i| -all[*i].1.h);
    let area: i32 = order.iter().map(|i| up(all[*i].1.w + 2) * up(all[*i].1.h + 2)).sum();
    let widest = order.iter().map(|i| up(all[*i].1.w + 2)).max().unwrap_or(4);
    let w = whole(((area as f32 * 1.12).sqrt().ceil() as i32).max(widest));
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut place = vec![(0, 0); all.len()];
    for i in &order {
        let (a, b) = (up(all[*i].1.w + 2), up(all[*i].1.h + 2));
        if x + a > w { (x, y, row) = (0, y + row, 0); }
        place[*i] = (x, y);
        (x, row) = (x + a, row.max(b));
    }
    let h = whole(y + row);
    let mut px = vec![[0u8; 4]; (w * h) as usize];
    for i in &order {
        let (c, (x0, y0)) = (&all[*i].1, place[*i]);
        for v in 0..c.h { for u in 0..c.w {
            let [r, g, b, a] = c.px[(v * c.w + u) as usize];
            // (what shines by itself, or only a little from behind, is marked in another way there than here: `person.gdshaderinc`, `mill.gdshaderinc`)
            let a = match a { 0..=127 => 0, 229..=251 => 128, 204..=228 => 240, _ => 255 };
            px[((y0 + v) * w + x0 + u) as usize] = [r, g, b, a];
        } }
    }
    let mut out = Rig::bare(w, h).many(v.len());
    out.px = px;
    let size = Vec2::new(w as f32, h as f32);
    for (i, (s, c)) in all.iter().enumerate() {
        let v0 = out.verts.len() as u32;
        let (at, own) = (Vec2::new(place[i].0 as f32, place[i].1 as f32), Vec2::new(c.w as f32, c.h as f32));
        out.verts.extend((0..s.pos.len()).map(|k| Vert { p: s.pos[k].into(), n: s.nrm[k].into(), uv: (at + Vec2::from(s.uv[k]) * own) / size, bone: (i / 2) as u16, polish: 0.0, tint: [255; 3], mark: 0 }));
        // (they are wound the other way over there)
        out.open.extend(s.idx.chunks_exact(3).flat_map(|t| [t[0] + v0, t[2] + v0, t[1] + v0]));
    }
    out
}
fn shop() -> (Sender<Job>, Receiver<Made>) {
    let (jobs, rx) = unbounded::<Job>();
    let (tx, done) = unbounded();
    bloom_core::crew::run("gatherer", move || {
        while let Ok(j) = rx.recv() {
            let v: Vec<Arc<Seen>> = j.v.into_iter().map(|l| Arc::new(seen(l.1))).collect();
            let r = together(&v);
            if tx.send(Made { kind: j.kind, roots: v.iter().map(|s| s.root).collect(), cooked: Cooked::of(r, Vec3::ZERO, Vec3::ONE) }).is_err() { return; }
        }
    });
    (jobs, done)
}
fn nowhere() -> Affine3A {
    Affine3A::from_scale(Vec3::ZERO)
}

impl Many {
    /// From here on it is the next picture.
    pub fn begins(&mut self) {
        self.beat = self.beat.wrapping_add(1);
        self.asked = 0;
    }
    /// One is far off, and looks like that (`look`: asked once): whatever has it has it there, in the room that all of this stands in. Is it drawn here by now? Until then it has to be
    /// drawn by itself. `who`: a number that is another when it looks different.
    pub fn far(&mut self, who: u64, of: Place, look: impl FnOnce() -> Option<Look>, at: &Affine3A, floor: &mut Floor) -> bool {
        let beat = self.beat;
        if let Some((c, i)) = self.at.get(&who).copied() {
            let Some(q) = self.all.iter_mut().find(|q| q.key == c) else { self.at.remove(&who); return false };
            q.said[i] = beat;
            if !q.up || !q.bright { return false; }
            // (whoever is on a shelf is where they were)
            if q.gone[i] || q.at[i] != *at {
                (q.gone[i], q.at[i]) = (false, *at);
                floor.part(q.key, i, &(*at * q.roots[i]), 0.0, 1.0);
            }
            return true;
        }
        match self.wait.get_mut(&who) {
            Some(w) => w.said = beat,
            // (two in a picture are asked: whoever has a face has to be copied)
            None if self.asked < 2 => if let Some(look) = look() { self.asked += 1; self.wait.insert(who, Waits { look, of, since: beat, said: beat }); },
            None => {}
        }
        false
    }
    /// Has it been drawn here in the last picture? (Whoever is on the line between near and far stays where they are.)
    pub fn has(&self, who: u64) -> bool {
        self.at.get(&who).is_some_and(|(c, i)| self.all.iter().any(|q| q.key == *c && q.up && q.bright && !q.gone[*i]))
    }
    /// All have been said that are far off. `no`: the number that all keys of this house's own begin with; `room`: where it stands; `eye`: from where one looks, in the world; `shows`: can
    /// that place be seen from there; `light`: how light it is somewhere.
    #[allow(clippy::too_many_arguments)]
    pub fn ends(&mut self, no: u64, house: u8, room: &Affine3A, eye: Vec3, dt: f32, shows: &dyn Fn(Vec3) -> bool, light: &mut dyn FnMut(Vec3) -> [f32; 4], floor: &mut Floor, on: &mut Gd<Node3D>) {
        let beat = self.beat;
        // ---- one that has been put together is hung up
        let (jobs, done) = self.shop.get_or_insert_with(shop);
        if let Ok(q) = done.try_recv() {
            if let Some(c) = self.all.iter_mut().find(|c| c.kind == q.kind) {
                floor.brings(q.kind, q.cooked);
                (c.roots, c.came) = (q.roots, true);
            }
        }
        for c in self.all.iter_mut().filter(|c| c.came && !c.up) {
            if !floor.has(c.kind) { continue; }
            c.up = floor.put_in(c.key, c.kind, *room, Some((c.of.lo, c.of.hi)), on, false);
            for i in 0..c.who.len() { floor.part(c.key, i, &nowhere(), 0.0, 1.0); }
        }
        // ---- how light it is round one of them after another
        let up = self.all.iter().filter(|c| c.up).count();
        self.turn = if up > 0 { (self.turn + 1) % up } else { 0 };
        let dim = self.all.iter().position(|c| c.up && !c.bright).or_else(|| self.all.iter().enumerate().filter(|c| c.1.up).map(|c| c.0).nth(self.turn));
        if let Some(c) = dim.map(|i| &mut self.all[i]) {
            let n = floor.light_some(c.key, c.lit, 60, light);
            c.lit += 60;
            if c.lit >= n { (c.lit, c.bright) = (0, true); }
        }
        // ---- whoever is near again, or is not there, is put away
        for c in self.all.iter_mut().filter(|c| c.up) {
            for i in 0..c.who.len() {
                if c.said[i] != beat && !c.gone[i] { c.gone[i] = true; floor.part(c.key, i, &nowhere(), 0.0, 1.0); }
            }
            // (one of them after another is looked for, and whoever has seen one sees them all)
            c.unseen += dt;
            let n = c.who.len();
            if let Some(i) = (1..=n).map(|k| (c.next + k) % n).find(|i| !c.gone[*i]) {
                c.next = i;
                let at = room.transform_point3(c.at[i].translation.into());
                if at.distance(eye) < 16.0 || shows(at + Vec3::Y * 0.12) { c.unseen = 0.0; }
            }
            let any = c.unseen < 1.5 && c.gone.iter().any(|g| !*g);
            if let Some(n) = floor.node(c.key) { if n.is_visible() != any { n.set_visible(any); } }
        }
        // ---- and those of whom hardly anybody is left are taken apart
        let at = &mut self.at;
        self.all.retain(|c| {
            let left = c.said.iter().filter(|s| beat.wrapping_sub(**s) < FORGETS).count();
            if left * 3 > c.who.len() || !c.up { return true; }
            for w in &c.who { at.remove(w); }
            let key = c.key;
            floor.keep(|k| k != key);
            floor.forgets(c.kind);
            false
        });
        // ---- whoever waits is put together with the others who do, and are in the same place
        self.wait.retain(|_, w| beat.wrapping_sub(w.said) < 3);
        let mut rooms: Vec<(u32, usize, u32)> = vec![];
        for w in self.wait.values() {
            let old = beat.wrapping_sub(w.since);
            match rooms.iter_mut().find(|r| r.0 == w.of.no) { Some(r) => (r.1, r.2) = (r.1 + 1, r.2.max(old)), None => rooms.push((w.of.no, 1, old)) }
        }
        let Some((of, ..)) = rooms.into_iter().find(|r| r.1 >= MOST || r.1 >= LEAST && r.2 > WAITS) else { return };
        let mut who: Vec<u64> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| *w.0).collect();
        who.sort_unstable();
        who.truncate(MOST);
        let nth = MADE.fetch_add(1, Ordering::Relaxed);
        let kind = Kind { make: NAME, variant: 0, house, long: nth };
        let key = no | 0x6000_0000 | nth as u64 & 0xFF_FFFF;
        let v: Vec<(u64, Waits)> = who.iter().filter_map(|k| Some((*k, self.wait.remove(k)?))).collect();
        for (i, (k, _)) in v.iter().enumerate() { self.at.insert(*k, (key, i)); }
        let (n, of) = (v.len(), v[0].1.of);
        self.all.push(Crowd { kind, key, of, who, roots: vec![Affine3A::IDENTITY; n], at: vec![nowhere(); n], came: false, up: false, said: vec![beat; n], gone: vec![true; n], lit: 0, bright: false, unseen: 0.0, next: 0 });
        let _ = jobs.send(Job { kind, v: v.into_iter().map(|q| (q.0, q.1.look)).collect() });
    }
    /// How many models, and how many are drawn in them just now.
    pub fn count(&self) -> (usize, usize) {
        (self.all.len(), self.all.iter().map(|c| c.gone.iter().filter(|g| !**g).count()).sum())
    }
}
/// How somebody looks just now who is drawn by themselves, and has been for long enough to look like themselves; `at`: where whatever has them has them, in the world.
pub fn as_drawn(cast: &Cast, id: Id, at: &Affine3A) -> Option<Look> {
    let (mesh, frames, face, node) = cast.as_seen(id)?;
    Some(Look::Soul(Box::new((mesh, frames, face, at.inverse() * node))))
}
