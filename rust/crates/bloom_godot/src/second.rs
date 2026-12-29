//! Somebody who is being made a second time, as far as there is anything of them yet.
//!
//! The copyist puts them together out of pieces (`bloom_mill::station::copyist`). Where each of those is at a moment its score says (`Frame::things`), and how much of each coat of paint is on;
//! whose head that is going to be, and in what state, the simulation (`life::mill::look::TO_BE`). Here that head is taken apart (`droid::pieces`), on a thread of its own, and drawn in as many
//! places as there are pieces of it: an iron skull that comes up out of the pot, two eyes, the shell, plate by plate, the hair in bunches, and a face that is painted little by little.
//!
//! Where androids are made there is no such station: there somebody does it by hand, in the frames in which heads are woken, and it comes together in the next place to hers ([`Frames`]).
//!
//! When all of it is at home it is the head itself, to the last corner. So nobody sees the moment at which their own doll is there in its place, and that is the one at which they open their
//! eyes ([`Second::is_theirs`]). Until then what this one does with its eyes is what the other one does with hers.

use crate::conv;
use crate::rig::skins;
use crate::works::Moment;
use bloom_core::anim::expr::Signs;
use bloom_core::anim::mask::lay_over;
use bloom_core::body::face::FaceState;
use bloom_core::body::mesh::Surf;
use bloom_core::color::Canvas;
use bloom_core::droid::code::Cast as Boards;
use bloom_core::droid::pieces::{self, HeadKit, Strokes, CAP, CHEEKS, CROWN, EYES, FRAME, JAW, LOCKS, PIECES, PLATE};
use bloom_core::droid::Limb;
use bloom_core::life::double::Half;
use bloom_core::rng::splitmix;
use bloom_core::world::parts;
use bloom_mill::body::{Body, Held};
use bloom_mill::dice::Dice;
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::score::{Deed, Score, What};
use bloom_mill::station::copyist::{self, COATS};
use bloom_mill::station::copyist_score::Order;
use bloom_mill::station::Job;
use crossbeam_channel::{bounded, Receiver};
use glam::{Affine3A, Quat, Vec3};
use godot::classes::{ArrayMesh, ImageTexture, MeshInstance3D, Node3D, RenderingServer};
use godot::prelude::*;
use std::sync::Arc;

/// The options in which somebody is put together out of pieces, or in which some of those lie about.
const BUILDS: [&str; 7] = ["true", "gentle", "knows", "other", "voice", "part", "moved"];
/// So small is what is not there.
const NOT_THERE: f32 = 1e-4;

/// A head that has been taken apart: what takes long has been done.
struct Cut {
    kit: HeadKit,
    strokes: Strokes,
    sheet: Canvas,
}
impl Cut {
    fn of(head: &Limb, cast: Boards) -> Cut {
        let mut kit = pieces::kit_of(head, cast);
        // (each piece hangs on a bone of its own, and which one that is stands in the last number of its colour)
        for s in [&mut kit.body, &mut kit.face] {
            for i in 0..s.pos.len() {
                (s.bone[i], s.wgt[i]) = ([s.col[i][3], 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
                s.col[i][3] = 255;
            }
        }
        let sheet = parts::cropped(&kit.atlas, &mut kit.body).unwrap_or_else(|| kit.atlas.clone());
        kit.atlas = Canvas::new(1, 1);
        let strokes = Strokes::of(&kit.look);
        Cut { kit, strokes, sheet }
    }
}
/// Somebody does it, on a thread that is over when it is done: it takes a tenth of a second, and hardly ever is there more than one of them in sight.
fn has_it_cut(head: Limb, cast: Boards) -> Receiver<Cut> {
    let (tx, rx) = bounded(1);
    bloom_core::crew::run("copyist", move || {
        // (nobody waits for it any more: then it was for nothing)
        let _ = tx.send(Cut::of(&head, cast));
    });
    rx
}

/// It hangs in the world.
struct Up {
    node: Gd<MeshInstance3D>,
    skel: Rid,
    face: Option<Gd<ImageTexture>>,
    /// what has been painted on it last, and how long ago
    key: u64,
    age: f32,
}
impl Drop for Up {
    fn drop(&mut self) {
        let mut rs = RenderingServer::singleton();
        if self.node.is_instance_valid() {
            // (it lets go of its bones before there are none any more)
            rs.instance_attach_skeleton(self.node.get_instance(), Rid::Invalid);
            self.node.queue_free();
        }
        rs.free_rid(self.skel);
    }
}
impl Up {
    fn new(c: &Cut, on: &mut Gd<Node3D>) -> Up {
        let mut mesh = ArrayMesh::new_gd();
        let skins = skins();
        let mut face = None;
        let hang = |mesh: &mut Gd<ArrayMesh>, s: &Surf, skin: usize, t: &Gd<ImageTexture>| {
            let n = conv::add_skinned(mesh, s);
            let mut m = skins[skin].duplicate_resource();
            m.set_shader_parameter("atlas", &t.to_variant());
            mesh.surface_set_material(n, &m);
        };
        if !c.kit.body.idx.is_empty() { hang(&mut mesh, &c.kit.body, 0, &conv::texture(&c.sheet, true)); }
        if !c.kit.face.idx.is_empty() {
            let t = conv::texture(&c.strokes.paint_by(&c.kit.look, &FaceState::default(), [0.0; 5]), true);
            hang(&mut mesh, &c.kit.face, 1, &t);
            face = Some(t);
        }
        let mut rs = RenderingServer::singleton();
        let skel = rs.skeleton_create();
        rs.skeleton_allocate_data(skel, PIECES as i32);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        node.set_instance_shader_parameter("inset", &Vector2::new(1.0, 0.0).to_variant());
        on.add_child(&node);
        rs.instance_attach_skeleton(node.get_instance(), skel);
        // (from the pot to the drum behind it, and from the drum to the pot)
        node.set_custom_aabb(Aabb::new(Vector3::splat(-2.8), Vector3::splat(5.6)));
        Up { node, skel, face, key: 0, age: 9.0 }
    }
}

/// How a station stands at this moment that is making somebody.
pub struct Table<'a> {
    pub rig: &'a Rig,
    pub pose: &'a Pose,
    pub frame: &'a Frame,
    pub who: &'a [Body],
    pub score: &'a Score,
    pub job: &'a Job,
    /// `Choice::id`
    pub option: &'a str,
    pub t: f32,
    /// from its own room into the world
    pub room: &'a Affine3A,
    /// what the face across from it is doing just now
    pub hers: Option<FaceState>,
    /// how light it is there
    pub cell: Vector4,
}

/// The other one, at one station, in one job.
pub struct Second {
    /// which of the jobs of that station, and at which second of it they open their eyes
    turn: u64,
    opens: f32,
    /// what has been ordered last, and what has come of it
    asked: Option<(Limb, Receiver<Cut>)>,
    cut: Option<Arc<Cut>>,
    up: Option<Up>,
    /// how many pieces of it there are at all, how many of those are at home, and how much of the paint is on
    much: (usize, usize, f32),
}
impl Second {
    /// Whoever is being made in that job. None: nobody is, and nothing of anybody lies about.
    pub fn of(turn: u64, option: &str, score: &Score) -> Option<Second> {
        if !BUILDS.contains(&option) || score.things() < COATS + 5 { return None; }
        let opens = score.cues.iter().find(|c| c.what == What::Deed(Deed::Copy)).map_or(f32::MAX, |c| c.t);
        Some(Second { turn, opens, asked: None, cut: None, up: None, much: (0, 0, 0.0) })
    }
    /// How much of it there is to be seen just now, for whoever has to see to it that there is something.
    pub fn stands(&self) -> (usize, usize, f32) {
        self.much
    }
    pub fn turn(&self) -> u64 {
        self.turn
    }
    /// Is it their own doll that is there by now? (`there`: it has been made.)
    pub fn is_theirs(&self, t: f32, there: bool) -> bool {
        t >= self.opens && (there || t > self.opens + 6.0)
    }
    /// That is the head that it is going to be. (It may have a scar by now that it had not when it was begun.)
    pub fn is_to_be(&mut self, head: Limb, cast: Boards) {
        // (whose it is makes no difference to how it looks)
        let head = Limb { soul: 0, first: 0, ..head };
        if self.asked.as_ref().is_some_and(|a| a.0 == head) { return; }
        self.asked = Some((head, has_it_cut(head, cast)));
    }
    /// It is not to be seen any more.
    pub fn is_gone(&mut self) {
        (self.up, self.much) = (None, (0, 0, 0.0));
    }
    /// Every piece of it is where the station has it at this moment, and the face is as far as it is.
    pub fn shows(&mut self, s: &Table, dt: f32, on: &mut Gd<Node3D>) {
        let Some(c) = self.is_cut() else { return };
        if s.frame.things.len() < COATS + 5 { self.up = None; return; }
        // ---- where the end of its neck is, or will be
        let seat = s.rig.sockets.iter().find(|q| q.name == "neck.1").map_or(Affine3A::IDENTITY, |q| s.frame.bones[q.bone as usize] * Affine3A::from_translation(q.at));
        let held = s.score.held(s.rig, s.pose, s.frame, s.who, s.t).into_iter().nth(1).unwrap_or_default();
        let stop = if s.option == "part" { Order::read(s.job.much, &mut Dice::new(0)).stop } else { 4 };
        let coats = if stop < 4 { [1.0; 5] } else { std::array::from_fn(|i| s.pose.things.get(COATS + i).map_or(1.0, |r| r.grow.clamp(0.0, 1.0))) };
        let state = looks(&held, &seat, &c.kit, s.hers);
        let all = where_they_are(s, &seat, &c.kit, stop, &state);
        self.draws(&c, &(*s.room * seat), s.cell, &all, &state, coats, dt, on);
    }
    /// What has been ordered last, as soon as it is there.
    fn is_cut(&mut self) -> Option<Arc<Cut>> {
        if let Some(c) = self.asked.as_ref().and_then(|a| a.1.try_recv().ok()) { (self.cut, self.up) = (Some(Arc::new(c)), None); }
        self.cut.clone()
    }
    /// So it stands in the world: where the end of its neck is, where from there each piece is, and what there is on its face.
    #[allow(clippy::too_many_arguments)]
    fn draws(&mut self, c: &Arc<Cut>, node: &Affine3A, cell: Vector4, all: &[Affine3A; PIECES], state: &FaceState, coats: [f32; 5], dt: f32, on: &mut Gd<Node3D>) {
        let up = self.up.get_or_insert_with(|| Up::new(c, on));
        up.node.set_transform(conv::xf(node, 1.0));
        up.node.set_instance_shader_parameter("cell_light", &cell.to_variant());
        // ---- the pieces
        let mut rs = RenderingServer::singleton();
        for (i, at) in all.iter().enumerate() { rs.skeleton_bone_set_transform(up.skel, i as i32, conv::xf(at, 1.0)); }
        let there = |a: &&Affine3A| a.matrix3.x_axis.length() > 0.05;
        self.much = (all.iter().filter(there).count(), all.iter().filter(there).filter(|a| a.translation.length() < 0.012 && a.matrix3.x_axis.length() > 0.95).count(), coats.iter().sum());
        // ---- and the face
        up.age += dt;
        let key = coats.iter().fold(state.key(), |k, v| splitmix(k ^ (*v * 200.0) as u64));
        if key != up.key && up.age > 0.045 {
            (up.key, up.age) = (key, 0.0);
            if let Some(t) = &mut up.face { t.update(&conv::image(&c.strokes.paint_by(&c.kit.look, state, coats), true)); }
        }
    }
}

/// Those who are being put together where there is no station for it: in the frames of a house in which androids are made, piece by piece, by hand (`life::double::Half`).
#[derive(Default)]
pub struct Frames {
    all: Vec<(u32, Second)>,
}
impl Frames {
    /// Once a picture, before people are drawn. Until it opens its eyes the doll that is there already is not seen.
    pub fn show(&mut self, v: &[Half], m: &mut Moment) {
        self.all.retain(|a| v.iter().any(|h| h.no == a.0));
        for h in v {
            if h.id != 0 { m.cast.unseen.insert(h.id); }
            if !self.all.iter().any(|a| a.0 == h.no) { self.all.push((h.no, Second { turn: h.no as u64, opens: f32::MAX, asked: None, cut: None, up: None, much: (0, 0, 0.0) })); }
            let Some((_, q)) = self.all.iter_mut().find(|a| a.0 == h.no) else { continue };
            q.is_to_be(h.head, h.cast);
            let Some(c) = q.is_cut() else { continue };
            if h.at.distance(m.eye) > 26.0 { q.is_gone(); continue; }
            // (as soon as there is somebody the frame has them by the neck, and says where that is)
            let node = m.cast.set.get(&h.id).filter(|_| h.id != 0).map_or(Affine3A::from_rotation_translation(Quat::from_rotation_y(h.yaw), h.at), |s| s.0);
            let mut state = FaceState::default();
            if let Some(her) = m.cast.mien(h.of).filter(|_| h.like) { (state.gaze, state.lid, state.squint) = (her.gaze, her.lid, her.squint); }
            let all = out_of_a_hand(&c.kit, &h.pieces, &state);
            let cell = m.cell(node.transform_point3(Vec3::new(0.0, 0.25, -0.3)));
            q.draws(&c, &node, cell, &all, &state, h.paint, m.dt, m.on);
        }
    }
    /// The same as [`Second::stands`], of whichever is the first in sight.
    pub fn stands(&self) -> Option<(usize, usize, f32)> {
        self.all.first().map(|a| a.1.stands())
    }
}
/// Where each of its pieces is if somebody puts them on by hand: from a little way off, from the side on which it belongs, straight to where it stays.
fn out_of_a_hand(kit: &HeadKit, pieces: &[f32; PIECES - 1], face: &FaceState) -> [Affine3A; PIECES] {
    let none = Affine3A::from_scale(Vec3::splat(NOT_THERE));
    let mid = kit.mid[FRAME].unwrap_or(Vec3::Y * 0.25);
    let mut at = [none; PIECES];
    for (i, at) in at.iter_mut().enumerate().take(PIECES - 1).filter(|(i, _)| kit.has(*i) && pieces[*i] > 0.0) {
        let k = pieces[i].clamp(0.0, 1.0);
        let far = (1.0 - k * k * (3.0 - 2.0 * k)) * match i { FRAME => 0.30, 1 | 2 => 0.22, CAP.. => 0.10, _ => 0.24 };
        // (an eye goes in from in front, and everything else from where it looks to)
        let way = match i { FRAME => Vec3::Y, 1 | 2 => Vec3::NEG_Z, _ => (kit.mid[i].unwrap_or(mid) - mid).normalize_or(Vec3::Y) };
        *at = Affine3A::from_translation(way * far);
    }
    the_last_of_it(&mut at, kit, face, false);
    at
}

/// What its face is doing: what hers does, as long as it does that; and over it whatever is being done to it.
fn looks(held: &Held, seat: &Affine3A, kit: &HeadKit, hers: Option<FaceState>) -> FaceState {
    let mut f = FaceState::default();
    if let (Some(0), Some(h)) = (held.mask.like, hers) {
        (f.gaze, f.lid, f.squint) = (h.gaze, h.lid, h.squint);
    } else if let Some(at) = held.mask.gaze.or(held.sees) {
        let eyes = [0, 1].map(|i| kit.mid[EYES[i]].unwrap_or(Vec3::new(0.0, 0.25, -0.15)));
        // (theirs on the right is the first of the two in a face, and the second in a head)
        for i in 0..2 {
            let l = (seat.inverse().transform_point3(at) - eyes[1 - i]).normalize_or(Vec3::NEG_Z);
            f.gaze[i] = [(-l.x / 0.46).clamp(-1.0, 1.0), (l.y / 0.42).clamp(-1.0, 1.0)];
        }
    }
    lay_over(&mut f, &held.mask, Signs::default());
    f
}

/// Where a station takes hold of a piece, from the end of the neck. It goes by how large such a head is as a rule (`copyist_score`: `eye`, `grip`, `root`); the real one has that place somewhere near there.
fn by_the_book(j: &Job, piece: usize) -> Vec3 {
    let (size, kind) = (if j.mind.size.x > 0.05 { j.mind.size } else { Vec3::new(0.36, 0.38, 0.37) }, j.mind.class);
    let (mid, h) = (Vec3::Y * if kind == 4 { 0.50 } else { size.y * 0.5 + 0.05 }, size * 0.5);
    mid + match piece {
        1 => copyist::eye_seat(kind, size, -1.0),
        2 => copyist::eye_seat(kind, size, 1.0),
        3 => Vec3::new(0.0, 0.0, h.z),
        4 => Vec3::new(0.0, h.y, 0.0),
        5 => Vec3::new(-h.x, 0.0, 0.0),
        6 => Vec3::new(h.x, 0.0, 0.0),
        7 => Vec3::new(0.0, -h.y * 0.82, -h.z),
        8 => Vec3::new(0.0, 0.0, -h.z),
        _ => copyist::root(piece.saturating_sub(9), size),
    }
}
/// And where that is on this one.
fn on_this_one(k: &HeadKit, piece: usize) -> Option<Vec3> {
    let (mid, h) = (k.mid[piece]?, k.half[piece]);
    Some(match piece {
        3 => mid + Vec3::Z * h.z,
        4 => mid + Vec3::Y * h.y,
        5 => mid - Vec3::X * h.x,
        6 => mid + Vec3::X * h.x,
        7 | 8 => mid - Vec3::Z * h.z,
        9.. => k.root[piece],
        _ => mid,
    })
}

/// Every piece of it, seen from the end of its neck.
fn where_they_are(s: &Table, seat: &Affine3A, kit: &HeadKit, stop: u8, face: &FaceState) -> [Affine3A; PIECES] {
    let none = Affine3A::from_scale(Vec3::splat(NOT_THERE));
    let back = seat.inverse();
    let things = &s.frame.things;
    let whole = s.option == "other";
    let mut at = [none; PIECES];
    for (i, at) in at.iter_mut().enumerate().take(copyist::PIECES).filter(|(i, _)| kit.has(*i)) {
        // (one that is not to be finished gets what there is of it all at once: a skull with what is left of a shell on it, or a shell with what is left of its hair. And its face, for which nobody holds up a brush,
        // comes with the jaw)
        let goes_by = match (stop, i) { (1, 3..) => FRAME, (2, 9..) => CROWN, (2 | 3, PLATE) => JAW, _ => i };
        let m = back * things[goes_by];
        let size = m.matrix3.x_axis.length();
        if size < 0.02 { continue; }
        let book = by_the_book(s.job, goes_by);
        let own = on_this_one(kit, goes_by).unwrap_or(book);
        *at = if whole { m } else if goes_by >= CAP {
            // a bunch grows out of where it has its root, and that stays where it is
            Affine3A { translation: m.translation + glam::Vec3A::from((own - book) * (1.0 - size).max(0.0)), ..m }
        } else if goes_by > FRAME {
            // the hand has it by the place at which it has such a piece as a rule: and the nearer it comes to its own the more it is where it belongs
            let far = m.transform_point3(book).distance(book);
            let k = ((far - 0.012) / 0.12).clamp(0.0, 1.0);
            m * Affine3A::from_translation((book - own) * (k * k * (3.0 - 2.0 * k)))
        } else { m };
    }
    the_last_of_it(&mut at, kit, face, whole);
    at
}
/// What is the same however it is put together.
fn the_last_of_it(at: &mut [Affine3A; PIECES], kit: &HeadKit, face: &FaceState, whole: bool) {
    let none = Affine3A::from_scale(Vec3::splat(NOT_THERE));
    // ---- its eyes turn about their own middle, and go where it looks
    for (k, i) in EYES.into_iter().enumerate() {
        let Some(c) = kit.mid[i] else { continue };
        let g = face.gaze[1 - k];
        let q = Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::new(-g[0] * 0.46, g[1] * 0.42, -1.0).normalize());
        at[i] = at[i] * Affine3A::from_translation(c) * Affine3A::from_quat(q) * Affine3A::from_translation(-c);
    }
    // ---- of a head that is a cage or a glass one sees the inside when it is finished, and there is no iron skull in it then
    if kit.sees_through {
        let home = |i: usize| at[i].translation.length() < 0.012 && at[i].matrix3.x_axis.length() > 0.9;
        if whole || home(PLATE) { for i in [FRAME, EYES[0], EYES[1]] { at[i] = none; } }
    }
}

const _: () = assert!(copyist::PIECES == PIECES - 1 && *LOCKS.end() == copyist::PIECES - 1 && CHEEKS[0] == 5 && JAW == 7);
