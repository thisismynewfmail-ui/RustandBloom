//! Many of a kind, drawn as one.
//!
//! A wall of a hundred and forty heads, two rings of them over the galleries, a room full of arms on pegs, a stack of blocks with somebody in each of them. Whoever is near is
//! somebody, with a doll and a face of their own. A dozen metres off one sees that it is a head, whose it is and which way it looks, and no more than that; and a hundred dolls are
//! some hundreds of things to draw. So from there on a dozen and a half of them are one model, put together on a thread out of what each of them looks like in the round
//! (`droid::form::loose`), one part to each, and drawn as the machines are (`mill.rs`): where each of them is, is a line on the sheet. Whoever comes nearer has a doll again in the
//! same picture, and in the same place.
//!
//! `works_ways.rs` says in every picture who is far off, and where ([`Many::far`]); as long as nothing has been put together for them they are drawn by themselves.

use crate::mill::{Cooked, Floor, Kind};
use bloom_core::body::mesh::Surf;
use bloom_core::droid::form;
use bloom_core::droid::Lump;
use bloom_core::world::parts;
use bloom_core::color::Canvas;
use bloom_mill::rig::{Rig, Vert};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Vec2, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// So many are one model. It is not worth it for fewer than that at a time; and for so many pictures one waits whether there are more.
const MOST: usize = 18;
const LEAST: usize = 5;
const WAITS: u32 = 45;
/// Whoever has not been far off for so many pictures has to be put together with others anew.
const FORGETS: u32 = 900;
const NAME: &str = "many";

struct Job { kind: Kind, v: Vec<Lump> }
struct Made { kind: Kind, cooked: Cooked, roots: Vec<Affine3A> }

/// Some of them, as one model.
struct Crowd {
    kind: Kind,
    key: u64,
    who: Vec<u64>,
    /// where the joint of each is that it is on by, in the space of its own corners
    roots: Vec<Affine3A>,
    up: bool,
    /// in which picture each was last said to be far off; and is it put away?
    seen: Vec<u32>,
    gone: Vec<bool>,
    lit: u32,
}
#[derive(Default)]
pub struct Many {
    shop: Option<(Sender<Job>, Receiver<Made>)>,
    all: Vec<Crowd>,
    at: FxHashMap<u64, (u64, usize)>,
    wait: FxHashMap<u64, (Lump, u32, u32)>,
    beat: u32,
    next: u32,
}

/// What one of them looks like: its corners, its two paintings, and where its joint is.
struct Seen { parts: [(Surf, Canvas); 2], root: Affine3A }
fn seen(l: &Lump) -> Seen {
    let mut q = form::loose(l);
    let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
    Seen { parts: [(q.body, sheet), (q.face, q.mien)], root: q.root }
}
/// One model of them all: one part to each, in the order they come, and all their paintings on one sheet.
fn together(v: &[Arc<Seen>]) -> Rig {
    let all: Vec<&(Surf, Canvas)> = v.iter().flat_map(|s| s.parts.iter()).collect();
    // ---- the paintings side by side, the highest first, on lines that are lines in the smaller copies as well
    let up = |n: i32| (n + 3) / 4 * 4;
    let mut order: Vec<usize> = (0..all.len()).filter(|i| !all[*i].0.idx.is_empty()).collect();
    order.sort_by_key(|i| -all[*i].1.h);
    let area: i32 = order.iter().map(|i| up(all[*i].1.w + 2) * up(all[*i].1.h + 2)).sum();
    let widest = order.iter().map(|i| up(all[*i].1.w + 2)).max().unwrap_or(4);
    let w = ((area as f32 * 1.12).sqrt().ceil() as i32).max(widest).next_multiple_of(64);
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut place = vec![(0, 0); all.len()];
    for i in &order {
        let (a, b) = (up(all[*i].1.w + 2), up(all[*i].1.h + 2));
        if x + a > w { (x, y, row) = (0, y + row, 0); }
        place[*i] = (x, y);
        (x, row) = (x + a, row.max(b));
    }
    let h = (y + row).max(4).next_multiple_of(64);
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
        // (whoever has been put together with some is soon wanted with others)
        let mut last: Vec<(u64, Arc<Seen>)> = vec![];
        while let Ok(j) = rx.recv() {
            let v: Vec<Arc<Seen>> = j.v.iter().map(|l| {
                let k = l.key();
                if let Some(i) = last.iter().position(|q| q.0 == k) { let q = last.remove(i); last.push(q.clone()); return q.1; }
                let q = Arc::new(seen(l));
                if last.len() > 48 { last.remove(0); }
                last.push((k, q.clone()));
                q
            }).collect();
            let r = together(&v);
            if tx.send(Made { kind: j.kind, roots: v.iter().map(|s| s.root.inverse()).collect(), cooked: Cooked::of(r, Vec3::ZERO, Vec3::ONE) }).is_err() { return; }
        }
    });
    (jobs, done)
}

impl Many {
    /// From here on it is the next picture.
    pub fn begins(&mut self) {
        self.beat = self.beat.wrapping_add(1);
    }
    /// One is far off, and looks like that (`look`: asked once): its joint is there, in the room that all of this stands in. Is it drawn here by now? Until then it has to be drawn by itself.
    /// `who`: a number that is another when it looks different.
    pub fn far(&mut self, who: u64, look: impl FnOnce() -> Option<Lump>, at: &Affine3A, floor: &mut Floor) -> bool {
        let beat = self.beat;
        if let Some((c, i)) = self.at.get(&who).copied() {
            let Some(q) = self.all.iter_mut().find(|q| q.key == c) else { self.at.remove(&who); return false };
            q.seen[i] = beat;
            if !q.up { return false; }
            q.gone[i] = false;
            floor.part(q.key, i, &(*at * q.roots[i]), 0.0, 1.0);
            return true;
        }
        match self.wait.get_mut(&who) {
            Some(w) => w.2 = beat,
            None => if let Some(l) = look() { self.wait.insert(who, (l, beat, beat)); },
        }
        false
    }
    /// Has it been drawn here in the last picture? (Whoever is on the line between near and far stays where they are.)
    pub fn has(&self, who: u64) -> bool {
        self.at.get(&who).is_some_and(|(c, i)| self.all.iter().any(|q| q.key == *c && q.up && !q.gone[*i]))
    }
    /// All have been said that are far off. `no`: a number of this house's own that keys begin with; `room`: where it stands, and how large it is; `like`: something that stands in the same
    /// room, and knows what light there is in it.
    #[allow(clippy::too_many_arguments)]
    pub fn ends(&mut self, no: u64, room: &Affine3A, lo: Vec3, hi: Vec3, like: Option<u64>, floor: &mut Floor, on: &mut Gd<Node3D>) {
        let beat = self.beat;
        // ---- one that has been put together is hung up
        let (jobs, done) = self.shop.get_or_insert_with(shop);
        if let Ok(q) = done.try_recv() {
            if let Some(c) = self.all.iter_mut().find(|c| c.kind == q.kind) {
                floor.brings(q.kind, q.cooked);
                c.roots = q.roots;
                c.up = floor.put_in(c.key, c.kind, *room, Some((lo, hi)), on, false);
                for i in 0..c.who.len() { floor.part(c.key, i, &Affine3A::from_scale(Vec3::ZERO), 0.0, 1.0); }
                c.lit = 0;
            }
        }
        // ---- whoever is near again, or is not there, is put away
        for c in self.all.iter_mut().filter(|c| c.up) {
            for i in 0..c.who.len() {
                if c.seen[i] != beat && !c.gone[i] { c.gone[i] = true; floor.part(c.key, i, &Affine3A::from_scale(Vec3::ZERO), 0.0, 1.0); }
            }
            if c.lit % 40 == 0 { if let Some(k) = like { floor.lit_like(c.key, k); } }
            c.lit = c.lit.wrapping_add(1);
            let any = c.gone.iter().any(|g| !*g);
            if let Some(n) = floor.node(c.key) { if n.is_visible() != any { n.set_visible(any); } }
        }
        // ---- and those of whom hardly anybody is left are taken apart
        let at = &mut self.at;
        self.all.retain(|c| {
            let left = c.seen.iter().filter(|s| beat.wrapping_sub(**s) < FORGETS).count();
            if left * 3 > c.who.len() || !c.up { return true; }
            for w in &c.who { at.remove(w); }
            let key = c.key;
            floor.keep(|k| k != key);
            floor.forgets(c.kind);
            false
        });
        // ---- whoever waits is put together with the others who do
        self.wait.retain(|_, w| beat.wrapping_sub(w.2) < 3);
        let since = self.wait.values().map(|w| beat.wrapping_sub(w.1)).max().unwrap_or(0);
        if self.wait.len() >= MOST || self.wait.len() >= LEAST && since > WAITS {
            let v: Vec<(u64, Lump)> = self.wait.iter().take(MOST).map(|(k, w)| (*k, w.0)).collect();
            self.next += 1;
            let kind = Kind { make: NAME, variant: (no & 7) as u8, house: 0, long: self.next };
            let key = no | self.next as u64 & 0xFFFF;
            for (i, (k, _)) in v.iter().enumerate() { self.wait.remove(k); self.at.insert(*k, (key, i)); }
            let n = v.len();
            self.all.push(Crowd { kind, key, who: v.iter().map(|q| q.0).collect(), roots: vec![Affine3A::IDENTITY; n], up: false, seen: vec![beat; n], gone: vec![true; n], lit: 0 });
            let _ = jobs.send(Job { kind, v: v.into_iter().map(|q| q.1).collect() });
        }
    }
    /// How many models, and how many are drawn in them just now.
    pub fn count(&self) -> (usize, usize) {
        (self.all.len(), self.all.iter().map(|c| c.gone.iter().filter(|g| !**g).count()).sum())
    }
}
