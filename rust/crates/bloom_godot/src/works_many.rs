//! Many of a kind, drawn as one.
//!
//! A wall of eighty heads, two rings of them over the galleries, a room full of arms on pegs, a stack of blocks with somebody in each of them; and everybody who hangs in a frame on the
//! other side of the shaft, two floors up, three floors down. Whoever is near is somebody, with a doll and a face of their own that looks about. A dozen metres off one sees that it is a
//! head, whose it is and which way it looks, and no more than that; and a hundred dolls are some hundreds of things to draw. So from there on a dozen of them are one model, put together on a
//! thread out of what each of them looked like when they were last seen by themselves, one part to each, and drawn as the machines are (`mill.rs`): where each of them is, is a line on the
//! sheet. Whoever comes nearer has a doll again in the same picture, and in the same place.
//!
//! A head has a line of its own there: across a shaft one sees that they look about, each as long and as far as is their way (`anim::habit`), and that their eyes shut and open again.
//!
//! `works_ways.rs` says in every picture who is far off, and where ([`Many::far`]); as long as nothing has been put together for them they are drawn by themselves.

use crate::cast::Cast;
use crate::great;
use crate::great_far::{self, Due, Frame};
use crate::mill::{Cooked, Floor, Kind};
use bloom_core::anim::habit::{habit, Habit};
use bloom_core::body::build::{descends, PersonMesh};
use bloom_core::body::face::{self, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::PX;
use bloom_core::body::skeleton::{Frames, B, NB};
use bloom_core::color::Canvas;
use bloom_core::droid::pressed::{self, How};
use bloom_core::droid::{form, Class, Lump};
use bloom_core::rng::hash01;
use bloom_core::life::person::Id;
use bloom_core::world::parts;
use bloom_mill::rig::{Rig, Vert};
use crossbeam_channel::{unbounded, Receiver, Sender};
use glam::{Affine3A, Quat, Vec2, Vec3};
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
/// (For whoever hangs in a frame that is a matter of the house, `great::Sight::dolls`: one sees longer whether somebody pulls at a cuff.)
pub const NEAR: f32 = 11.0;
/// And of them nothing is drawn that is finer than that, metres.
const GRAIN: f32 = 0.025;
const NAME: &str = "many";
/// How many models there have ever been.
static MADE: AtomicU32 = AtomicU32::new(1);

/// What one of them looks like, for whoever puts them together.
pub enum Look {
    /// an arm, a leg, whatever is nobody: as it hangs by its joint
    Part(Lump),
    /// a block of nobody in particular, by its middle: what is in it, how it has been pressed, out of which mould, and under which number
    Block(Arc<[Lump]>, How, u32, u32),
    /// somebody, as they are drawn at this moment by themselves: what they are made of, how they hold themselves, their face; from the place by which something has them to
    /// their own space; and the class and the model of whoever is awake
    Soul(Box<Drawn>),
    /// the same with the frame they hang in, or that frame with nobody in it: how it is made, where its parts are, and from the place by which the rail has it to there
    Hung(Option<Box<Drawn>>, Arc<Rig>, Vec<Affine3A>, Affine3A),
    /// somebody who hangs in one and has never had a doll: how they hang there is worked out for this (`great_far.rs`)
    Due(Box<Due>),
}
pub type Drawn = (PersonMesh, Frames, FaceState, Affine3A, Option<(Class, u8)>);
/// A head that is not quite still, however far off it is: whose way of looking about it has (nobody's: it is off), and where the joint is that it turns on, as one hangs or stands there.
#[derive(Clone, Copy)]
struct Looks { row: &'static Habit, on: Vec3 }
/// Where in a house they are, who are put together: a number for that, and how far it goes, in the house's own room; and so far over the place by which something has them one looks for them.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub no: u32, pub lo: Vec3, pub hi: Vec3, pub mid: f32 }

/// The number of the place that a great hall is: whoever hangs in it, on whichever way.
pub const HALL: u32 = 2999;

struct Job { kind: Kind, v: Vec<(u64, Look)> }
struct Made { kind: Kind, cooked: Cooked, roots: Vec<Affine3A>, looks: Vec<Option<Looks>>, reach: f32 }

/// Some of them, as one model.
struct Crowd {
    kind: Kind,
    key: u64,
    of: Place,
    who: Vec<u64>,
    /// from the place by which something has them to the space of their own corners
    roots: Vec<Affine3A>,
    /// where each of them is, as it stands on the sheet; and whoever looks about
    at: Vec<Affine3A>,
    looks: Vec<Option<Looks>>,
    /// how each of those heads is turned just now, and how bright its lamps are
    heads: Vec<(Affine3A, f32)>,
    /// has it come from whoever puts them together? And does it stand?
    came: bool,
    up: bool,
    /// in which picture each was last said to be far off; and is it put away?
    said: Vec<u32>,
    gone: Vec<bool>,
    /// how many places round them have been asked how light it is there, and have all of them been, once?
    lit: usize,
    bright: bool,
    /// how brightly the lamps over their heads were last said to burn
    hooks: f32,
    /// seconds since any of them was seen, and who is looked for next
    unseen: f32,
    next: usize,
    /// so far each of them goes, from the place by which something has them
    reach: f32,
    clock: f32,
}
impl Crowd {
    /// One of them is there now: they, and their head with them.
    fn puts(&self, i: usize, at: &Affine3A, floor: &mut Floor) {
        floor.part(self.key, i * 2, at, 0.0, 1.0);
        floor.part(self.key, i * 2 + 1, &(*at * self.heads[i].0), 0.0, self.heads[i].1);
    }
}
struct Waits { look: Look, of: Place, at: Vec3, since: u32, said: u32 }
#[derive(Default)]
pub struct Many {
    shop: Option<(Sender<Job>, Receiver<Made>)>,
    all: Vec<Crowd>,
    at: FxHashMap<u64, (u64, usize)>,
    wait: FxHashMap<u64, Waits>,
    beat: u32,
    asked: u32,
    /// how many may be asked in one picture what they look like
    asks: u32,
    /// how brightly the lamps burn over the heads of whoever hangs in a great hall
    pub hooks: f32,
    turn: usize,
}

/// A piece of what there is to be seen of one of them: its corners, and what they are painted with. `own`: it is the millwright's, and marked and wound as his things are; `whole`: there are
/// no holes in it; `polish`: of each corner, or of none.
struct Skin { s: Surf, sheet: Arc<Canvas>, own: bool, whole: bool, polish: Vec<f32>, /** which of its corners go with a head */ head: Vec<bool> }
impl Skin {
    fn of(s: Surf, c: Canvas) -> Skin { Skin { s, sheet: Arc::new(c), own: false, whole: false, polish: vec![], head: vec![] } }
}
/// What one of them looks like in the round, and from where something has it to there.
struct Seen { parts: Vec<Skin>, root: Affine3A, looks: Option<Looks> }
/// `hooks`: whoever hangs there has a small lamp over their head.
fn seen(l: Look, frame: &mut Option<(Arc<Rig>, Arc<Canvas>)>, plain: &mut [Option<Frame>; 2], hooks: bool) -> Seen {
    match l {
        Look::Due(q) => {
            let f = plain[q.black as usize & 1].get_or_insert_with(|| Frame::of(q.black));
            let who = q.is.make.filter(|k| k.on).map(|k| (k.class, k.model));
            let Some((a, node)) = great_far::hangs(&q, f) else { return Seen { parts: vec![], root: Affine3A::IDENTITY, looks: None } };
            let (rig, bones) = (f.rig.clone(), f.bones.clone());
            seen(Look::Hung(Some(Box::new((q.mesh, a.frames.clone(), a.face, node, who))), rig, bones, Affine3A::IDENTITY), frame, plain, hooks)
        }
        Look::Part(l) => {
            let mut q = form::loose(&l);
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: vec![Skin::of(q.body, sheet), Skin::of(q.face, q.mien)], root: q.root.inverse(), looks: None }
        }
        Look::Block(v, how, seed, lot) => {
            let mut q = pressed::of_parts(&v, how, 0.0, seed, (lot > 0).then_some(lot));
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: vec![Skin::of(q.body, sheet), Skin::of(q.face, q.mien)], root: Affine3A::IDENTITY, looks: None }
        }
        Look::Soul(q) => { let (root, looks) = (q.3, looks(&q, &Affine3A::IDENTITY)); Seen { parts: baked(*q, &Affine3A::IDENTITY, false).into(), root, looks } }
        Look::Hung(who, rig, bones, root) => {
            if frame.as_ref().is_none_or(|f| !Arc::ptr_eq(&f.0, &rig)) { *frame = Some((rig.clone(), Arc::new(Canvas { w: rig.w, h: rig.h, px: rig.px.clone() }))); }
            let sheet = &frame.as_ref().expect("just now").1;
            let at: Vec<Affine3A> = bones.iter().map(|b| root * *b).collect();
            let mut parts = vec![iron(&rig, &rig.idx, &at, sheet, true), iron(&rig, &rig.open, &at, sheet, false)];
            let mut own_looks = None;
            let lamp = who.is_some() && hooks;
            if let Some(q) = who { let own = q.3; own_looks = looks(&q, &own); parts.extend(baked(*q, &own, true)); }
            for q in &mut parts { coarser(q, GRAIN); }
            if lamp { parts.push(bulb(root.transform_point3(HOOK))); }
            Seen { parts, root: Affine3A::IDENTITY, looks: own_looks }
        }
    }
}
/// In a great hall there is a small lamp at every hook, before and over the head of whoever hangs there: so far from the rail. (`mill.gdshaderinc` has the same.)
pub const HOOK: Vec3 = Vec3::new(0.0, -0.62, -0.38);
/// What one sees of it: something as large as a plum that burns.
fn bulb(at: Vec3) -> Skin {
    let mut s = Surf::default();
    for (n, u, v) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::NEG_X, Vec3::Z, Vec3::Y), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::NEG_Y, Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::NEG_Z, Vec3::Y, Vec3::X)] {
        let k = s.pos.len() as u32;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            s.pos.push((at + (n + u * a + v * b) * 0.028).into());
            s.nrm.push(n.into());
            s.uv.push([0.5, 0.5]);
        }
        s.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    let mut c = Canvas::new(1, 1);
    c.put(0, 0, [255, 226, 176, 128]);
    Skin { own: true, whole: true, polish: vec![0.0; 24], ..Skin::of(s, c) }
}
/// Whether whoever that is looks about. (Not somebody who is off; and nobody who was born hangs here.) `to`: from their own space to that of the model.
fn looks((_, fr, _, _, who): &Drawn, to: &Affine3A) -> Option<Looks> {
    who.map(|(class, model)| Looks { row: habit(class, model), on: to.transform_point3(fr.pos(B::Neck) / PX) })
}
/// How a head is turned that is so far off that one sees no more of it than that, and how bright what is lit on it is: a while this way, a while that way, and never still for as long as the next one is. By
/// the dice of whoever it is and the time.
fn turned(l: &Looks, who: u64, t: f32) -> (Affine3A, f32) {
    let h = l.row;
    let (lo, hi) = (h.eyes.secs[0], h.eyes.secs[1]);
    let long = (0.45 * lo + 0.55 * hi) * h.pace[1].clamp(0.5, 2.5);
    let u = t / long + hash01(who, &[1]) * 40.0;
    let n = u.floor() as i64;
    // (what they look at: more of what they have eyes for)
    let to = |n: i64| {
        let r = |k: i64| hash01(who, &[n, k]);
        let far = (1.0 - 0.7 * h.still) * h.size[0].clamp(0.7, 1.2);
        let down = h.eyes.down / (h.eyes.down + h.eyes.up + 1.5);
        Vec3::new(if r(3) < down { -20.0 } else if r(3) > 1.0 - 0.7 * h.eyes.up / (h.eyes.up + 2.0) { 18.0 } else { 9.0 * (r(4) - 0.5) }, 64.0 * (r(5) - 0.5), 11.0 * (r(6) - 0.5)) * far
    };
    // (and it takes them half a second or so to get there, a heavy one longer)
    let e = { let k = ((u - n as f32) * long / (0.55 * h.pace[0].clamp(0.6, 1.8))).min(1.0); k * k * (3.0 - 2.0 * k) };
    let a = to(n - 1).lerp(to(n), e) * std::f32::consts::PI / 180.0;
    let q = Quat::from_rotation_y(-a.y) * Quat::from_rotation_x(a.x) * Quat::from_rotation_z(-a.z);
    // ---- and they blink
    let every = 4.2 * h.blink[0].clamp(0.3, 6.0);
    let b = (t + hash01(who, &[2]) * 60.0) / every;
    let at = (b.fract() - 0.8 * hash01(who, &[b.floor() as i64, 7])) * every;
    let shut = (0.0..0.17).contains(&at);
    (Affine3A::from_translation(l.on) * Affine3A::from_quat(q) * Affine3A::from_translation(-l.on), if shut { 0.12 } else { 1.0 })
}
/// Somebody as they hold themselves just now, once and for all. `half`: painted half as finely, for whoever is larger than a head and farther off.
fn baked((p, fr, mien, ..): Drawn, to: &Affine3A, half: bool) -> [Skin; 2] {
    let skin: Vec<Affine3A> = (0..NB).map(|i| { let m = fr.skin(&p.rest, i); *to * Affine3A { translation: m.translation / PX, ..m } }).collect();
    let goes: Vec<bool> = (0..NB).map(|i| descends(B::from_index(i), B::Neck)).collect();
    let bakes = |mut s: Surf| {
        let head: Vec<bool> = (0..s.pos.len()).map(|i| (0..4).filter(|k| goes[s.bone[i][*k] as usize]).map(|k| s.wgt[i][k]).sum::<f32>() > 0.5).collect();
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
        (s, head)
    };
    let face = if p.face.idx.is_empty() { Canvas::new(1, 1) } else { face::paint(&p.look, &mien) };
    let ((body, a), (mien, b)) = (bakes(p.body), bakes(p.face));
    [Skin { head: a, ..Skin::of(body, if half { halved(&p.atlas) } else { p.atlas }) }, Skin { head: b, ..Skin::of(mien, face) }]
}
/// The same picture on a quarter of the paper. What was a hole in most of it is one.
fn halved(c: &Canvas) -> Canvas {
    let mut out = Canvas::new((c.w + 1) / 2, (c.h + 1) / 2);
    for y in 0..out.h { for x in 0..out.w {
        let (mut sum, mut n, mut mark) = ([0u32; 3], 0u32, 0u8);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let q = c.get(x * 2 + dx, y * 2 + dy);
            if q[3] >= 128 { (0..3).for_each(|k| sum[k] += q[k] as u32); n += 1; mark = q[3]; }
        }
        if n > 1 { out.put(x, y, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, mark]); }
    } }
    out
}
/// What is finer than that is left out: nobody sees it from the other side of a shaft, and it is half of all there is. (Corners that lie in one place lie in one place still.)
fn coarser(q: &mut Skin, grain: f32) {
    let at: Vec<Vec3> = q.s.pos.iter().map(|p| (Vec3::from(*p) / grain).round() * grain).collect();
    let mut had = vec![u32::MAX; at.len()];
    let (mut s, mut polish, mut head) = (Surf::default(), vec![], vec![]);
    for t in q.s.idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| at[t[i] as usize]);
        if (b - a).cross(c - a).length() < grain * grain * 0.5 { continue; }
        for i in t.iter().map(|i| *i as usize) {
            if had[i] == u32::MAX {
                had[i] = s.pos.len() as u32;
                s.pos.push(at[i].into());
                s.nrm.push(q.s.nrm[i]);
                s.uv.push(q.s.uv[i]);
                polish.extend(q.polish.get(i).copied());
                head.extend(q.head.get(i).copied());
            }
            s.idx.push(had[i]);
        }
    }
    (q.s, q.polish, q.head) = (s, polish, head);
}
/// Some of the sides of something that the millwright has made, with its parts where they are; and only the corners that these have.
fn iron(rig: &Rig, idx: &[u32], at: &[Affine3A], sheet: &Arc<Canvas>, whole: bool) -> Skin {
    let mut had: FxHashMap<u32, u32> = FxHashMap::default();
    let (mut s, mut polish) = (Surf::default(), vec![]);
    for i in idx {
        let k = *had.entry(*i).or_insert_with(|| {
            let v = &rig.verts[*i as usize];
            let m = at.get(v.bone as usize).copied().unwrap_or(Affine3A::IDENTITY);
            s.pos.push(m.transform_point3(v.p).into());
            s.nrm.push(m.transform_vector3(v.n).normalize_or(Vec3::Y).into());
            s.uv.push(v.uv.into());
            polish.push(v.polish);
            s.pos.len() as u32 - 1
        });
        s.idx.push(k);
    }
    Skin { s, sheet: sheet.clone(), own: true, whole, polish, head: vec![] }
}
/// One model of them all: two parts to each, in the order they come, themselves and their head; and all their paintings on one sheet, each of them once.
fn together(v: &[Seen]) -> Rig {
    let all: Vec<(usize, &Skin)> = v.iter().enumerate().flat_map(|(i, s)| s.parts.iter().filter(|q| !q.s.idx.is_empty()).map(move |q| (i, q))).collect();
    let mut sheets: Vec<(&Arc<Canvas>, bool)> = vec![];
    let of: Vec<usize> = all.iter().map(|(_, q)| sheets.iter().position(|s| Arc::ptr_eq(s.0, &q.sheet)).unwrap_or_else(|| { sheets.push((&q.sheet, q.own)); sheets.len() - 1 })).collect();
    // ---- the paintings side by side, the highest first, on lines that are lines in the smaller copies as well
    let up = |n: i32| (n + 3) / 4 * 4;
    let whole = |n: i32| (n.max(1) + 63) / 64 * 64;
    let mut order: Vec<usize> = (0..sheets.len()).collect();
    order.sort_by_key(|i| -sheets[*i].0.h);
    let area: i32 = sheets.iter().map(|c| up(c.0.w + 2) * up(c.0.h + 2)).sum();
    let widest = sheets.iter().map(|c| up(c.0.w + 2)).max().unwrap_or(4);
    let w = whole(((area as f32 * 1.12).sqrt().ceil() as i32).max(widest));
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut place = vec![(0, 0); sheets.len()];
    for i in &order {
        let (a, b) = (up(sheets[*i].0.w + 2), up(sheets[*i].0.h + 2));
        if x + a > w { (x, y, row) = (0, y + row, 0); }
        place[*i] = (x, y);
        (x, row) = (x + a, row.max(b));
    }
    let h = whole(y + row);
    let mut px = vec![[0u8; 4]; (w * h) as usize];
    for ((c, own), (x0, y0)) in sheets.iter().zip(&place) {
        for v in 0..c.h { for u in 0..c.w {
            let [r, g, b, a] = c.px[(v * c.w + u) as usize];
            // (what shines by itself, or only a little from behind, is marked in another way there than here: `person.gdshaderinc`, `mill.gdshaderinc`)
            let a = match a { _ if *own => a, 0..=127 => 0, 229..=251 => 128, 204..=228 => 240, _ => 255 };
            px[((y0 + v) * w + x0 + u) as usize] = [r, g, b, a];
        } }
    }
    let mut out = Rig::bare(w, h).many(v.len() * 2);
    out.px = px;
    let size = Vec2::new(w as f32, h as f32);
    for ((i, q), c) in all.iter().zip(of) {
        let v0 = out.verts.len() as u32;
        let (at, own, s) = (Vec2::new(place[c].0 as f32, place[c].1 as f32), Vec2::new(q.sheet.w as f32, q.sheet.h as f32), &q.s);
        out.verts.extend((0..s.pos.len()).map(|k| Vert { p: s.pos[k].into(), n: s.nrm[k].into(), uv: (at + Vec2::from(s.uv[k]) * own) / size, bone: (*i * 2 + q.head.get(k).copied().unwrap_or(false) as usize) as u16, polish: q.polish.get(k).copied().unwrap_or(0.0), tint: [255; 3], mark: 0 }));
        // (people are wound the other way over there)
        let t = s.idx.chunks_exact(3).flat_map(|t| if q.own { [t[0] + v0, t[1] + v0, t[2] + v0] } else { [t[0] + v0, t[2] + v0, t[1] + v0] });
        if q.whole { out.idx.extend(t) } else { out.open.extend(t) }
    }
    out
}
fn shop() -> (Sender<Job>, Receiver<Made>) {
    let (jobs, rx) = unbounded::<Job>();
    let (tx, done) = unbounded();
    bloom_core::crew::run("gatherer", move || {
        // (one frame is made as the next: it is painted once)
        let (mut frame, mut plain) = (None, [None, None]);
        while let Ok(j) = rx.recv() {
            let v: Vec<Seen> = j.v.into_iter().map(|l| seen(l.1, &mut frame, &mut plain, great::is(j.kind.house))).collect();
            let reach = v.iter().flat_map(|s| s.parts.iter().flat_map(|q| q.s.pos.iter()).map(|p| s.root.transform_point3(Vec3::from(*p)).length_squared())).fold(0.04, f32::max).sqrt();
            let r = together(&v);
            if tx.send(Made { kind: j.kind, roots: v.iter().map(|s| s.root).collect(), looks: v.iter().map(|s| s.looks).collect(), reach, cooked: Cooked::of(r, Vec3::ZERO, Vec3::ONE) }).is_err() { return; }
        }
    });
    (jobs, done)
}
fn nowhere() -> Affine3A {
    Affine3A::from_scale(Vec3::ZERO)
}

impl Many {
    /// From here on it is the next picture. `asks`: so many of them may be asked in it what they look like. (Whoever has a face has to be copied.)
    pub fn begins(&mut self, asks: u32) {
        self.beat = self.beat.wrapping_add(1);
        (self.asked, self.asks) = (0, asks);
    }
    /// One is far off, and looks like that (`look`: asked once): whatever has it has it there, in the room that all of this stands in. Is it drawn here by now? Until then it has to be
    /// drawn by itself. `who`: a number that is another when it looks different.
    pub fn far(&mut self, who: u64, of: Place, look: impl FnOnce() -> Option<Look>, at: &Affine3A, floor: &mut Floor) -> bool {
        let beat = self.beat;
        if let Some((c, i)) = self.at.get(&who).copied() {
            let Some(q) = self.all.iter_mut().find(|q| q.key == c) else { self.at.remove(&who); return false };
            if q.of.no != of.no {
                // (they are somewhere else by now, and one of others: whoever stood in the ring hangs on the wall)
                if q.up { q.gone[i] = true; q.puts(i, &nowhere(), floor); }
                q.who[i] = 0;
                self.at.remove(&who);
                return false;
            }
            q.said[i] = beat;
            if !q.up || !q.bright { return false; }
            // (whoever is on a shelf is where they were)
            if q.gone[i] || q.at[i] != *at {
                (q.gone[i], q.at[i]) = (false, *at);
                q.puts(i, &(*at * q.roots[i]), floor);
            }
            return true;
        }
        match self.wait.get_mut(&who) {
            Some(w) => w.said = beat,
            None if self.asked < self.asks => if let Some(look) = look() { self.asked += 1; self.wait.insert(who, Waits { look, of, at: at.translation.into(), since: beat, said: beat }); },
            None => {}
        }
        false
    }
    /// It is where it was in the last picture, and as far off: nobody has asked anew. Is it still drawn here?
    pub fn stays(&mut self, who: u64) -> bool {
        let Some((c, i)) = self.at.get(&who).copied() else { return false };
        let Some(q) = self.all.iter_mut().find(|q| q.key == c).filter(|q| q.up && q.bright && !q.gone[i]) else { return false };
        q.said[i] = self.beat;
        true
    }
    /// Has it been drawn here in the last picture? (Whoever is on the line between near and far stays where they are.)
    pub fn has(&self, who: u64) -> bool {
        self.at.get(&who).is_some_and(|(c, i)| self.all.iter().any(|q| q.key == *c && q.up && q.bright && !q.gone[*i]))
    }
    /// All have been said that are far off. `no`: the number that all keys of this house's own begin with; `room`: where it stands; `eye`: from where one looks, in the world; `shows`: can
    /// that place be seen from there; `light`: how light it is somewhere; `hall`: or there is one light for all of it ([`Floor::hall`]).
    #[allow(clippy::too_many_arguments)]
    pub fn ends(&mut self, no: u64, house: u8, room: &Affine3A, eye: Vec3, dt: f32, shows: &dyn Fn(Vec3) -> bool, light: &mut dyn FnMut(Vec3) -> [f32; 4], hall: Option<u64>, floor: &mut Floor, on: &mut Gd<Node3D>) {
        let beat = self.beat;
        // ---- one that has been put together is hung up
        let (jobs, done) = self.shop.get_or_insert_with(shop);
        if let Ok(q) = done.try_recv() {
            if let Some(c) = self.all.iter_mut().find(|c| c.kind == q.kind) {
                floor.brings(q.kind, q.cooked);
                (c.roots, c.looks, c.reach, c.came) = (q.roots, q.looks, q.reach, true);
            }
        }
        for c in self.all.iter_mut().filter(|c| c.came && !c.up) {
            if !floor.has(c.kind) { continue; }
            c.up = floor.put_under(c.key, c.kind, *room, Some((c.of.lo, c.of.hi)), hall, on, false);
            for i in 0..c.who.len() { c.puts(i, &nowhere(), floor); }
        }
        // ---- how light it is round one of them after another
        let up = self.all.iter().filter(|c| c.up).count();
        self.turn = if up > 0 { (self.turn + 1) % up } else { 0 };
        let dim = self.all.iter().position(|c| c.up && !c.bright).or_else(|| self.all.iter().enumerate().filter(|c| c.1.up).map(|c| c.0).nth(self.turn));
        if let Some(k) = hall {
            let bright = floor.hall_bright(k);
            for c in self.all.iter_mut().filter(|c| c.up) { c.bright |= bright; }
        } else if let Some(c) = dim.map(|i| &mut self.all[i]) {
            let n = floor.light_some(c.key, c.lit, 60, light);
            c.lit += 60;
            if c.lit >= n { (c.lit, c.bright) = (0, true); }
        }
        for c in self.all.iter_mut().filter(|c| c.up && c.of.no == HALL && c.hooks != self.hooks) {
            c.hooks = self.hooks;
            floor.hooked(c.key, 0, c.who.len() * 2, c.hooks);
        }
        // ---- whoever is near again, or is not there, is put away
        for c in self.all.iter_mut().filter(|c| c.up) {
            for i in 0..c.who.len() {
                if c.said[i] != beat && !c.gone[i] { c.gone[i] = true; c.puts(i, &nowhere(), floor); }
            }
            // (one of them after another is looked for, and whoever has seen one sees them all)
            c.unseen += dt;
            let n = c.who.len();
            if let Some(i) = (1..=n).map(|k| (c.next + k) % n).find(|i| !c.gone[*i]) {
                c.next = i;
                let at = room.transform_point3(c.at[i].translation.into());
                if at.distance(eye) < 12.0 || shows(at + Vec3::Y * c.of.mid) { c.unseen = 0.0; }
            }
            let any = c.unseen < 1.5 && c.gone.iter().any(|g| !*g);
            // ---- (whoever is there looks about, one in three of them in a picture)
            if any {
                c.clock += dt;
                for i in 0..n {
                    if (beat as usize + i) % 3 != 0 || c.gone[i] { continue; }
                    if let Some(l) = &c.looks[i] {
                        c.heads[i] = turned(l, c.who[i], c.clock);
                        floor.part(c.key, i * 2 + 1, &(c.at[i] * c.roots[i] * c.heads[i].0), 0.0, c.heads[i].1);
                    }
                }
            }
            let Some(node) = floor.node(c.key) else { continue };
            if node.is_visible() != any { node.set_visible(any); }
            // (and what does not lie in the picture is not drawn: whoever draws has to know where they have got to)
            if any && (beat.wrapping_add(c.key as u32)) % 6 == 0 {
                let (lo, hi) = c.at.iter().zip(&c.gone).filter(|q| !*q.1).map(|q| Vec3::from(q.0.translation)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
                node.set_custom_aabb(Aabb::new(crate::conv::v3(lo - c.reach), crate::conv::v3(hi - lo + 2.0 * c.reach)));
            }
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
        // (those who are near one another: they will be seen together, and not be seen together. In a town that is a floor; in a great hall whoever has waited longest is put together with those who hang nearest to them,
        // for neighbours on a rail stay neighbours, and a dozen from all over the hall would always be in the picture)
        let first = self.wait.iter().filter(|w| w.1.of.no == of).min_by_key(|w| (std::cmp::Reverse(beat.wrapping_sub(w.1.since)), *w.0)).map_or(Vec3::ZERO, |w| w.1.at);
        let mut who: Vec<(i32, u64)> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| (if hall.is_some() { (w.1.at.distance(first) * 100.0) as i32 } else { (w.1.at.y * 2.0) as i32 }, *w.0)).collect();
        who.sort_unstable();
        who.truncate(MOST);
        let who: Vec<u64> = who.into_iter().map(|w| w.1).collect();
        let nth = MADE.fetch_add(1, Ordering::Relaxed);
        let kind = Kind { make: NAME, variant: 0, house, long: nth };
        let key = no | 0x6000_0000 | nth as u64 & 0xFF_FFFF;
        let v: Vec<(u64, Waits)> = who.iter().filter_map(|k| Some((*k, self.wait.remove(k)?))).collect();
        for (i, (k, _)) in v.iter().enumerate() { self.at.insert(*k, (key, i)); }
        let (n, of) = (v.len(), v[0].1.of);
        self.all.push(Crowd { kind, key, of, who, roots: vec![Affine3A::IDENTITY; n], at: vec![nowhere(); n], looks: vec![None; n], heads: vec![(Affine3A::IDENTITY, 1.0); n], clock: 0.0, came: false, up: false, said: vec![beat; n], gone: vec![true; n], lit: 0, bright: false, hooks: 0.0, unseen: 0.0, next: 0, reach: 1.0 });
        let _ = jobs.send(Job { kind, v: v.into_iter().map(|q| (q.0, q.1.look)).collect() });
    }
    /// How many models, and how many are drawn in them just now.
    pub fn count(&self) -> (usize, usize) {
        (self.all.len(), self.all.iter().map(|c| c.gone.iter().filter(|g| !**g).count()).sum())
    }
}
/// How somebody looks just now who is drawn by themselves, and has been for long enough to look like themselves; `at`: where whatever has them has them, in the world.
pub fn as_drawn(cast: &Cast, id: Id, at: &Affine3A) -> Option<Look> {
    Some(Look::Soul(Box::new(drawn(cast, id, at)?)))
}
fn drawn(cast: &Cast, id: Id, at: &Affine3A) -> Option<Drawn> {
    let (mesh, frames, face, node) = cast.as_seen(id)?;
    Some((mesh, frames, face, at.inverse() * node, cast.told(id).and_then(|q| q.make).filter(|k| k.on).map(|k| (k.class, k.model))))
}
/// Somebody who hangs in a frame and has no doll: what there is of them already. `black`: the look of the house.
pub fn as_due(cast: &Cast, id: Id, black: u8) -> Option<Look> {
    let (look, mesh, is) = cast.made(id)?;
    Some(Look::Due(Box::new(Due { mesh: mesh.clone(), look: look.clone(), is: is.clone(), black })))
}
/// The same for whoever hangs in a frame, and for the frame (`rig`, with its parts at `bones`, in the space that `room` takes into the world); `at`: as the rail has it, leaning as it leans just now.
pub fn as_hung(cast: &Cast, who: Option<Id>, at: &Affine3A, rig: Arc<Rig>, bones: &[Affine3A], room: &Affine3A) -> Option<Look> {
    let q = match who { Some(id) => Some(Box::new(drawn(cast, id, at)?)), None => None };
    Some(Look::Hung(q, rig, bones.to_vec(), at.inverse() * *room))
}
