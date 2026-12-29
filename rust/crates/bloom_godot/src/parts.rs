//! Pieces of somebody on the screen: lying about, hung on a rack, in a hand, and in the squares of a bag.
//!
//! What a part looks like follows from a handful of numbers (`droid::Limb`), by the same drawing that makes whole ones
//! (`droid::form::loose`). That takes some hundredths of a second, so it is done on a thread of its own, whichever was asked for
//! last before all others, and handed over a little at a time; until then there is nothing to be seen of it, or only the sign of
//! what sort of thing it is. How it lies, hangs and is held is said in `bloom_core::world::parts`.
//!
//! Whatever shows a part has had it through `stack_dict` a moment before, and that writes down which one it was ([`note`]): so a
//! mesh or a picture is asked for by that number alone, as with weapons (`cards.rs`).

use crate::conv;
use crate::play::stack_dict;
use crate::sim::Sim;
use crate::world::BloomWorld;
use bloom_core::anim::clip::Act;
use bloom_core::body::mesh::Surf;
use bloom_core::color::Canvas;
use bloom_core::droid::form::{self, Loose};
use bloom_core::droid::wrought::{self, Drawn, Hold};
use bloom_core::droid::{book, Berth, Class, Droid, Limb, Lump, Seat, Soil, GRADE_HUE};
use bloom_core::life::carry;
use bloom_core::life::hands::{Box_, Thing};
use bloom_core::life::item::Stack;
use bloom_core::life::made::Draft;
use bloom_core::life::person::{Id, Role, PLAYER};
use bloom_core::rng::Rng;
use bloom_core::world::berths;
use bloom_core::world::chunk::Store;
use bloom_core::world::lit::Lit;
use bloom_core::world::parts;
use bloom_core::world::props::{self, Prop};
use crossbeam_channel::{unbounded, Receiver, Sender, TryRecvError};
use glam::{Affine3A, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{ArrayMesh, Engine, ImageTexture, MeshInstance3D};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

// ------------------------------------------------------------------ which one was that?

struct Shown {
    new: BTreeMap<u64, Lump>,
    old: BTreeMap<u64, Lump>,
}
static SHOWN: Mutex<Shown> = Mutex::new(Shown { new: BTreeMap::new(), old: BTreeMap::new() });
const MOST_SHOWN: usize = 3000;

/// Write a part down before it is shown: the number is what the interface asks about it by. Two with the same number are the
/// same in every way. (Nobody may lock the stage while holding this.)
pub fn note(l: &Lump) -> i64 {
    let mut h = FxHasher::default();
    l.hash(&mut h);
    let k = h.finish() | 1;
    let mut s = SHOWN.lock();
    if !s.new.contains_key(&k) {
        if s.new.len() >= MOST_SHOWN {
            s.old = std::mem::take(&mut s.new);
        }
        s.new.insert(k, *l);
    }
    k as i64
}
pub fn seen(look: i64) -> Option<Lump> {
    let (mut s, k) = (SHOWN.lock(), look as u64);
    if let Some(l) = s.new.get(&k) {
        return Some(*l);
    }
    let l = *s.old.get(&k)?;
    s.new.insert(k, l);
    Some(l)
}

/// A place on a body as the scripts call it: `left_arm`.
pub fn seat_word(s: Seat) -> String {
    s.name().replace(' ', "_")
}
/// What a slot has to know of a piece of somebody, over and above what it has to know of a loaf of bread.
///
/// `seat` what it was made to be, and `goes` where it goes in; `class` and `model` as people say them; `grade` 5 .. 0 with `grade_name` and `hue`;
/// `wear` how far it is on the way to being worth one less, in hundredths; `first` whose it was when it was new, by number (`was`, their
/// name, where somebody knows it: `play::told`); `mass`; `coins` and `hours`, what a works asks for making it one grade better; `soul`,
/// of a head, who is in it; `on`, of a body, what is still fitted to it, each `seat model grade hue`.
pub fn tell(s: &Stack, d: &mut VarDictionary) {
    let Some(l) = s.lump.as_deref() else { return };
    let q = &l.limb;
    let hue = |g: u8| crate::cards::hue(GRADE_HUE[g.min(5) as usize]);
    let goes: PackedStringArray = Seat::ALL.into_iter().filter(|t| *t != Seat::Head && q.seat.goes(*t)).map(|t| GString::from(&seat_word(t))).collect();
    let on: VarArray = Seat::LIMBS.into_iter().zip(&l.on).filter_map(|(t, o)| { let o = o.as_ref()?; Some(vdict! { "seat" => seat_word(t).as_str(), "model" => o.model().name, "grade" => o.grade as i64, "hue" => hue(o.grade), "name" => o.label().as_str() }.to_variant()) }).collect();
    let (coins, hours) = q.mending((q.grade + 1).min(5));
    let mut info = format!("{}, {:.1} kg", if q.broken() { "broken: no socket will close on it".to_string() } else { q.model().maker.to_string() }, l.mass());
    if !on.is_empty() {
        info = format!("{info}, with what is fitted to it");
    }
    d.extend_dictionary(&vdict! {
        "part" => true, "look" => note(l), "seat" => seat_word(q.seat).as_str(), "goes" => &goes, "class" => q.class.name(), "model" => q.model().name, "maker" => q.model().maker,
        "grade" => q.grade as i64, "grade_name" => q.grade_name(), "hue" => hue(q.grade), "broken" => q.broken(), "wear" => q.wear as i64, "holes" => q.holes as i64, "off" => q.off as i64, "mended" => q.mended as i64,
        "first" => q.first as i64, "soul" => q.soul as i64, "mass" => l.mass(), "weight" => l.mass(), "coins" => coins, "hours" => hours, "on" => &on, "info" => info.as_str(),
        "coat" => (q.coat as usize).checked_sub(1).and_then(|i| book::SPRAYS.get(i)).map_or("", |c| c.0),
    }, true);
}

// ------------------------------------------------------------------ the fitter

/// One that has been drawn, and not hung in the world yet.
pub(crate) struct Cut {
    body: Surf,
    face: Surf,
    sheet: Canvas,
    mien: Canvas,
    lo: Vec3,
    hi: Vec3,
    root: Affine3A,
}
pub(crate) fn cut(mut q: Loose) -> Cut {
    let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
    Cut { body: q.body, face: q.face, sheet, mien: q.mien, lo: q.lo, hi: q.hi, root: q.root }
}

/// What it looks like, uploaded; the box it fills in its own space, metres; and where in that the joint is that it was on by (`form::Loose::root`).
#[derive(Clone)]
pub struct Look {
    pub mesh: Gd<ArrayMesh>,
    pub lo: Vec3,
    pub hi: Vec3,
    pub root: Affine3A,
}
pub(crate) fn serve(c: Cut) -> Look {
    let mut mesh = ArrayMesh::new_gd();
    let skins = crate::rig::skins();
    for (s, paint, skin) in [(&c.body, &c.sheet, &skins[0]), (&c.face, &c.mien, &skins[1])] {
        if s.idx.is_empty() {
            continue;
        }
        let n = conv::add_still(&mut mesh, s);
        let mut m = skin.duplicate_resource();
        m.set_shader_parameter("atlas", &conv::texture(paint, true).to_variant());
        mesh.surface_set_material(n, &m);
    }
    Look { mesh, lo: c.lo, hi: c.hi, root: c.root }
}

/// What is to be drawn: a piece of somebody, or a thing that has been made of pieces of somebody (`goods.rs`).
enum What {
    Part(Lump),
    Good(Box<Drawn>),
}
impl What {
    fn made(&self) -> (Loose, Hold) {
        match self {
            What::Part(l) => (form::loose(l), Hold::default()),
            What::Good(d) => { let q = wrought::shaped(d); (q.loose, q.hold) }
        }
    }
}

/// What is wanted of a part: its shape, or a picture of it so wide and so high.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Want {
    Form(u64),
    Picture(u64, i32, i32),
}
enum Made {
    Form(Box<Cut>, Hold),
    Picture(Canvas),
}
/// How many shapes are kept, how many bytes of pictures, and how much is hung up in one frame (a shape counts as three pictures).
const MOST: usize = 240;
const ROOM: usize = 20 << 20;
const A_FRAME: i32 = 4;

struct Bench {
    jobs: Sender<(Want, What)>,
    done: Receiver<(Want, Made)>,
    asked: FxHashSet<Want>,
    dry: Vec<(Want, Made)>,
    /// and the last frame in which anybody had any use for each
    forms: FxHashMap<u64, (Look, u64)>,
    /// how one takes hold of those among them that are things
    holds: FxHashMap<u64, Hold>,
    hung: FxHashMap<Want, (Gd<ImageTexture>, u64)>,
    bytes: usize,
    frame: u64,
    left: i32,
}
impl Bench {
    fn new() -> Bench {
        let (jobs, rx) = unbounded::<(Want, What)>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("fitter", move || {
            let mut pile: Vec<(Want, What)> = vec![];
            // (one is often wanted small and large and in the round, one after the other)
            let mut last: Vec<(u64, (Loose, Hold))> = vec![];
            loop {
                if pile.is_empty() {
                    match rx.recv() { Ok(j) => pile.push(j), Err(_) => return }
                }
                loop {
                    match rx.try_recv() { Ok(j) => pile.push(j), Err(TryRecvError::Empty) => break, Err(_) => return }
                }
                let Some((want, l)) = pile.pop() else { continue };
                let key = match want { Want::Form(k) | Want::Picture(k, ..) => k };
                let i = last.iter().position(|m| m.0 == key).unwrap_or_else(|| {
                    if last.len() > 4 {
                        last.remove(0);
                    }
                    last.push((key, l.made()));
                    last.len() - 1
                });
                let (q, hold) = &last[i].1;
                let made = match want { Want::Form(_) => Made::Form(Box::new(cut(q.clone())), *hold), Want::Picture(_, w, h) => Made::Picture(match &l { What::Part(_) => parts::drawn(q, w, h), What::Good(d) => parts::drawn(&wrought::for_a_picture(d.kind, q.clone()), w, h) }) };
                if tx.send((want, made)).is_err() {
                    return;
                }
            }
        });
        Bench { jobs, done, asked: Default::default(), dry: vec![], forms: Default::default(), holds: Default::default(), hung: Default::default(), bytes: 0, frame: 0, left: 0 }
    }
    /// Hang up what is finished, a little in every frame, and take down what nobody has looked at for longest.
    fn turn(&mut self) {
        let now = Engine::singleton().get_process_frames();
        if now != self.frame {
            (self.frame, self.left) = (now, A_FRAME);
        }
        while let Ok(c) = self.done.try_recv() {
            self.dry.push(c);
        }
        while self.left > 0 {
            let Some((want, made)) = self.dry.pop() else { break };
            self.asked.remove(&want);
            match made {
                Made::Form(c, hold) => {
                    self.left -= 3;
                    if let Want::Form(k) = want {
                        self.forms.insert(k, (serve(*c), now));
                        self.holds.insert(k, hold);
                    }
                }
                Made::Picture(c) => {
                    self.left -= 1;
                    self.bytes += c.px.len() * 4;
                    self.hung.insert(want, (conv::texture(&c, true), now));
                }
            }
        }
        if self.forms.len() > MOST {
            let mut v: Vec<(u64, u64)> = self.forms.iter().map(|(k, q)| (q.1, *k)).collect();
            v.sort_unstable();
            for (t, k) in v.into_iter().take(MOST / 4) {
                if t + 600 < now {
                    self.forms.remove(&k);
                    self.holds.remove(&k);
                }
            }
        }
        if self.bytes > ROOM {
            let mut v: Vec<(u64, Want)> = self.hung.iter().map(|(k, q)| (q.1, *k)).collect();
            v.sort_unstable_by_key(|q| q.0);
            for (t, k) in v {
                if self.bytes < ROOM * 3 / 4 || t + 90 > now {
                    break;
                }
                self.hung.remove(&k);
                if let Want::Picture(_, w, h) = k {
                    self.bytes -= (w * h * 4) as usize;
                }
            }
        }
    }
    fn ask(&mut self, w: Want, l: impl FnOnce() -> What) {
        if self.asked.insert(w) {
            let _ = self.jobs.send((w, l()));
        }
    }
    /// What it looks like in the round, if that is ready; and if it is not, it is wanted.
    fn form(&mut self, k: u64, l: impl FnOnce() -> What) -> Option<Look> {
        self.turn();
        if let Some(q) = self.forms.get_mut(&k) {
            q.1 = self.frame;
            return Some(q.0.clone());
        }
        self.ask(Want::Form(k), l);
        None
    }
    fn picture(&mut self, want: Want, l: impl FnOnce() -> What) -> Option<Gd<ImageTexture>> {
        self.turn();
        if let Some(q) = self.hung.get_mut(&want) {
            q.1 = self.frame;
            return Some(q.0.clone());
        }
        self.ask(want, l);
        None
    }
}
thread_local! {
    static BENCH: RefCell<Option<Bench>> = const { RefCell::new(None) };
}
fn bench<T>(f: impl FnOnce(&mut Bench) -> T) -> T {
    BENCH.with(|r| f(r.borrow_mut().get_or_insert_with(Bench::new)))
}
/// Before the engine goes, everything that is its goes back.
pub fn give_back() {
    drop(BENCH.with(|r| r.borrow_mut().take()));
}
/// One frame: whatever has been finished meanwhile is hung up, whether anybody is looking just now or not.
pub fn frame() {
    BENCH.with(|r| if let Some(b) = r.borrow_mut().as_mut() { b.turn() });
}

/// What tells two of them apart that do not look the same. (Somebody who is in a head looks out of it.)
fn which(l: &Lump) -> u64 {
    l.key() ^ (l.limb.soul != 0) as u64
}
/// What a part looks like in the round, if that is ready. Asking for it is asking for it to be made.
pub fn look(l: &Lump) -> Option<Look> {
    bench(|b| b.form(which(l), || What::Part(*l)))
}
/// The same for a thing that has been made of somebody, and how one takes hold of it.
pub fn good(d: &Drawn) -> Option<(Look, Hold)> {
    let k = d.key();
    bench(|b| {
        let q = b.form(k, || What::Good(Box::new(d.clone())))?;
        Some((q, *b.holds.get(&k)?))
    })
}
/// And at once, for the studio.
pub fn good_now(d: &Drawn) -> (Look, Hold) {
    let q = wrought::shaped(d);
    (serve(cut(q.loose)), q.hold)
}
pub fn good_picture(d: &Drawn, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
    bench(|b| b.picture(Want::Picture(d.key(), w.clamp(16, 1024), h.clamp(16, 1024)), || What::Good(Box::new(d.clone()))))
}
/// The same for whoever cannot wait for it: the studio, which has only this one picture to take.
pub fn look_now(l: &Lump) -> Look {
    let k = which(l);
    bench(|b| {
        let now = b.frame;
        b.forms.entry(k).or_insert_with(|| (serve(cut(form::loose(l))), now)).0.clone()
    })
}
/// A picture of it, `w` by `h`. Nothing, for as long as it takes to draw: ask again.
pub fn picture(l: &Lump, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
    bench(|b| b.picture(Want::Picture(which(l), w.clamp(16, 1024), h.clamp(16, 1024)), || What::Part(*l)))
}
/// Slots come in a dozen sizes, and the one that is chosen swells: they share a few pictures.
pub fn icon(l: &Lump, px: i32) -> Option<Gd<ImageTexture>> {
    let s = shared(px);
    picture(l, s, s)
}
pub fn shared(px: i32) -> i32 {
    (px.clamp(16, 256) + 15) / 16 * 16
}

// ------------------------------------------------------------------ in the world

/// A piece of somebody hanging on something: on whoever carries it, or on a rack.
#[derive(Default)]
pub struct Bit {
    key: u64,
    node: Option<Gd<MeshInstance3D>>,
    lo: Vec3,
    hi: Vec3,
    root: Affine3A,
}
impl Drop for Bit {
    fn drop(&mut self) {
        self.clear();
    }
}
impl Bit {
    pub fn clear(&mut self) {
        if let Some(mut n) = self.node.take().filter(|n| n.is_instance_valid()) {
            n.queue_free();
        }
        self.key = 0;
    }
    /// `at` says where it goes, from its own space to that of `on`, once one knows how large it is: metres. Until it has been drawn
    /// there is nothing there; is there?
    pub fn show(&mut self, on: &mut Gd<Node3D>, l: Option<&Lump>, at: &dyn Fn(Vec3, Vec3) -> Affine3A, inset: Vector2, layer: u32) -> bool {
        let Some(l) = l else {
            self.clear();
            return false;
        };
        let key = which(l);
        if self.key != key || self.node.is_none() {
            let Some(q) = look(l) else {
                if self.key != key {
                    self.clear();
                }
                return false;
            };
            self.clear();
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&q.mesh);
            n.set_instance_shader_parameter("inset", &inset.to_variant());
            if inset.y > 0.0 {
                n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            }
            on.add_child(&n);
            (self.key, self.node, self.lo, self.hi, self.root) = (key, Some(n), q.lo, q.hi, q.root);
        }
        if let Some(n) = &mut self.node {
            n.set_transform(conv::xf(&at(self.lo, self.hi), 1.0));
            conv::layers(n, layer);
        }
        true
    }
    /// The same for a part that something has by the joint it was on by: where that joint is, and how it is turned (x to their right, y up along the part, z behind it), in the
    /// space of `on`, metres. So machines have them (`bloom_mill::rig::Frame::things`).
    pub fn hang(&mut self, on: &mut Gd<Node3D>, l: &Lump, joint: &Affine3A, layer: u32) -> bool {
        if !self.show(on, Some(l), &|_, _| *joint, Vector2::new(1.0, 0.0), layer) {
            return false;
        }
        if let Some(n) = &mut self.node {
            n.set_transform(conv::xf(&(*joint * self.root.inverse()), 1.0));
        }
        true
    }
    /// Something that is more than one part and has been drawn by somebody else (`works_goods.rs`): its middle goes there. `key` tells it from whatever else has hung here.
    pub fn bear(&mut self, on: &mut Gd<Node3D>, key: u64, q: &Look, at: &Affine3A, layer: u32) {
        if self.key != key || self.node.is_none() {
            self.clear();
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&q.mesh);
            n.set_instance_shader_parameter("inset", &Vector2::new(1.0, 0.0).to_variant());
            on.add_child(&n);
            (self.key, self.node, self.lo, self.hi, self.root) = (key, Some(n), q.lo, q.hi, q.root);
        }
        if let Some(n) = &mut self.node {
            n.set_transform(conv::xf(at, 1.0));
            conv::layers(n, layer);
        }
    }
    /// Seen through that (`Held::show`): what is held right before the eye is drawn a little nearer than it is, and throws no shadow.
    pub fn lens(&mut self, inset: Vector2) {
        if let Some(n) = &mut self.node {
            n.set_instance_shader_parameter("inset", &inset.to_variant());
            if inset.y > 0.0 {
                n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            }
        }
    }
    /// The box it fills in its own space, metres, and where in that the joint is that it was on by: as soon as there is anything to be seen of it.
    pub fn fills(&self) -> Option<(Vec3, Vec3, Affine3A)> {
        self.node.as_ref().map(|_| (self.lo, self.hi, self.root))
    }
    /// Is there anything to be seen of it?
    pub fn there(&self) -> bool {
        self.node.is_some()
    }
    pub fn lit(&mut self, l: &Lit) {
        if let Some(n) = &mut self.node {
            conv::lit(n, l);
        }
    }
    pub fn cell(&mut self, v: Vector4) {
        if let Some(n) = &mut self.node {
            n.set_instance_shader_parameter("cell_light", &v.to_variant());
            // (is the sun on it? Under a roof nothing of its own shadow is let off)
            n.set_instance_shader_parameter("lamp_from", &Vector4::new(0.0, 0.0, 0.0, if v.w > 0.96 { 1.0 } else { 0.0 }).to_variant());
        }
    }
}

/// How far off they are still worth hanging up, metres.
const FAR: f32 = 26.0;

struct Holder {
    root: Gd<Node3D>,
    bits: Vec<Bit>,
    list: Vec<(u8, Lump)>,
    q: Prop,
    light: Vector4,
    hung: bool,
    wanted: bool,
}
/// Loose parts on the racks of whoever makes, mends and unmakes androids.
#[derive(Default)]
pub struct Pegs {
    up: FxHashMap<u32, Holder>,
    look: f32,
}
impl Pegs {
    pub fn show(&mut self, dt: f32, cam: Vec3, parent: &mut Gd<Node3D>, store: &Store, sim: &Sim) {
        self.look -= dt;
        if self.look <= 0.0 {
            if let Some(st) = sim.stage.try_lock() {
                let near = st.about(cam, FAR, 12.0, |q| berths::hangs(q.kind).is_some());
                let all = if near.is_empty() { vec![] } else { st.racked() };
                let v = near.into_iter().map(|q| { let list = parts::on_pegs(q.kind, q.id, all.iter().copied()); (q, list) }).collect();
                drop(all);
                drop(st);
                self.look = 0.45;
                self.survey(v, parent, store);
            }
        }
        // one piece of furniture a frame, when the last of what hangs on it has been drawn
        let Some(h) = self.up.values_mut().filter(|h| !h.hung).find(|h| h.list.iter().filter(|p| look(&p.1).is_none()).count() == 0) else { return };
        h.hung = true;
        h.bits.clear();
        for (peg, l) in &h.list {
            let mut b = Bit::default();
            b.show(&mut h.root, Some(l), &|_, hi| parts::hung(h.q.kind, *peg, hi), Vector2::new(1.0, 0.0), 1);
            b.cell(h.light);
            h.bits.push(b);
        }
    }
    fn survey(&mut self, v: Vec<(Prop, Vec<(u8, Lump)>)>, parent: &mut Gd<Node3D>, store: &Store) {
        self.up.values_mut().for_each(|h| h.wanted = false);
        for (q, list) in v {
            let pos: Vec3 = q.pos.into();
            let c = (pos + Vec3::Y * 0.6).floor().as_ivec3();
            let l = store.light(c.x, c.y, c.z);
            // (the plain levels, as for whatever lies about and for weapons on a rack: what the eye makes of them the shader knows)
            let level = |s: u32| (l >> s & 15) as f32 / 15.0;
            let light = Vector4::new(level(8), level(4), level(0), level(12));
            match self.up.get_mut(&q.id).filter(|h| h.q.kind == q.kind && h.q.pos == q.pos) {
                Some(h) => {
                    h.wanted = true;
                    if h.list != list || h.light != light {
                        (h.list, h.light, h.hung) = (list, light, false);
                    }
                }
                None if list.is_empty() => {}
                None => {
                    let mut root = Node3D::new_alloc();
                    root.set_position(conv::v3(pos));
                    root.set_rotation(Vector3::new(0.0, q.yaw, 0.0));
                    parent.add_child(&root);
                    if let Some(h) = self.up.insert(q.id, Holder { root, bits: vec![], list, q, light, hung: false, wanted: true }) {
                        h.root.free();
                    }
                }
            }
        }
        self.up.retain(|_, h| {
            if !h.wanted {
                h.bits.clear();
                h.root.queue_free();
            }
            h.wanted
        });
    }
    /// Which of the pieces that hang on a piece of furniture one is looking at: its peg, and what it is. One points at what one sees: whatever
    /// has not been drawn yet is not there to be pointed at.
    pub fn looked_at(&self, q: &Prop, eye: Vec3, dir: Vec3) -> Option<(u8, Lump)> {
        let h = self.up.get(&q.id).filter(|h| h.hung && h.q.kind == q.kind)?;
        carry::looked_at(q, &h.list, eye, dir).filter(|x| x.1 < carry::REACH).map(|x| h.list[x.0])
    }
    /// All of it, and where the middle of each is.
    pub fn all(&self) -> impl Iterator<Item = (Vec3, &Lump)> + '_ {
        self.up.values().filter(|h| h.hung).flat_map(|h| h.list.iter().map(move |(i, l)| (carry::round_it(&h.q, *i, l).iter().sum::<Vec3>() / 8.0, l)))
    }
    /// How many there are, for whoever counts.
    pub fn count(&self) -> usize {
        self.up.values().map(|h| h.bits.len()).sum()
    }
}

/// How something lies that is a piece of somebody, as nearly as one knows by now: from its own metres to the world's.
pub fn lying(t: &Thing) -> Option<(Affine3A, i64)> {
    let l = t.stack.lump.as_deref()?;
    let (at, ..) = t.lies()?;
    let at = match look(l) {
        // (what is still falling is not on the ground yet)
        Some(q) if t.rest => parts::settled(&at, q.lo, q.hi, t.pos.y),
        _ => at,
    };
    Some((at, note(l)))
}

// ------------------------------------------------------------------ made to order

fn word(d: &VarDictionary, k: &str) -> String {
    d.get(k).map(|v| v.to_string()).unwrap_or_default()
}
fn number(d: &VarDictionary, k: &str, or: f32) -> f32 {
    word(d, k).parse::<f32>().unwrap_or(or)
}
/// Which model somebody means: by its place in the book of its class, by the name on its box, or the first of the class.
fn model_of(o: &VarDictionary) -> Option<(Class, u8)> {
    let (c, m) = (Class::by_name(&word(o, "class")), word(o, "model").to_lowercase().replace('_', " "));
    let named = |c: Class| book::models(c).iter().position(|x| x.id == m || x.name.to_lowercase() == m).map(|i| (c, i as u8));
    if let Ok(i) = m.parse::<u8>() {
        return Some((c.unwrap_or(Class::Basic), i));
    }
    match c { Some(c) => Some(named(c).unwrap_or((c, 0))), None if m.is_empty() => Some((Class::Basic, 0)), None => Class::ALL.into_iter().find_map(named) }
}
/// Whatever has been asked for of how a part has fared: `grade`, `rust dirt soot oil` 0..1, `holes`, `coat`.
pub fn fared(l: &mut Limb, o: &VarDictionary) {
    l.grade = number(o, "grade", l.grade as f32).clamp(0.0, 5.0) as u8;
    for (k, s) in [("dirt", Soil::Dirt), ("rust", Soil::Rust), ("soot", Soil::Soot), ("oil", Soil::Oil)] {
        l.get_on(s, number(o, k, 0.0));
    }
    (l.holes, l.coat) = (number(o, "holes", l.holes as f32) as u8, number(o, "coat", l.coat as f32) as u8);
}
/// One part to order: `class model seat grade seed`, and how it has fared (`fared`). A `torso` comes with everything on it unless it is `bare`.
pub fn rolled(o: &VarDictionary) -> Option<Lump> {
    let (class, model) = model_of(o)?;
    let mut r = Rng::new(number(o, "seed", 1.0) as u64);
    let mut d = Droid::new(class, model, &mut r);
    for s in Seat::ALL {
        if let Some(l) = d.limb_mut(s) {
            fared(l, o);
        }
    }
    let seat = Seat::by_name(&word(o, "seat")).unwrap_or(Seat::ArmL);
    let l = *d.limb(seat)?;
    // (`pressed=cube`, `plate`, `strips`)
    let l = if seat == Seat::Torso && word(o, "bare").is_empty() { Lump { limb: l, on: d.limbs, pressed: None } } else { Lump::from(l) };
    Some(Lump { pressed: bloom_core::droid::pressed::How::by_name(&word(o, "pressed")), ..l })
}
/// The same for the whole of somebody: what is not there (`lose=left_arm,right_leg`; `torso` leaves only the head), and what is there
/// instead (`mix=right_arm:labor:0`).
pub fn altered(d: &mut Droid, o: &VarDictionary, r: &mut Rng) {
    for s in word(o, "lose").split(',').filter_map(Seat::by_name) {
        d.take(s);
    }
    for w in word(o, "mix").split(',') {
        let q: Vec<&str> = w.split(':').collect();
        let (Some(s), Some(c)) = (Seat::by_name(q[0]), q.get(1).and_then(|c| Class::by_name(c))) else { continue };
        let m = q.get(2).and_then(|m| m.parse().ok()).unwrap_or(0);
        let l = if s == Seat::Torso { Droid::new(c, m, r).take(s) } else { Some(Lump::from(Limb::new(c, m, s, r.next_u64() as u32))) };
        d.take(s);
        if let Some(Err(e)) = l.map(|l| d.fit(l, s)) {
            godot_print!("{w}: {}", e.text());
        }
    }
    for s in Seat::ALL {
        if let Some(l) = d.limb_mut(s) {
            fared(l, o);
        }
    }
    // (and what has been done to all of it at once)
    crate::pressed::undergone(d, o);
}

#[godot_api(secondary)]
impl BloomWorld {
    /// The picture of a part for a slot, by the number it is known by (`look`), so many points across. Nothing, for as long as it takes
    /// to draw.
    #[func]
    fn part_icon(look: i64, px: i64) -> Option<Gd<ImageTexture>> {
        match seen(look) { Some(l) => icon(&l, px as i32), None => crate::goods::icon(look, px as i32) }
    }
    /// The part itself, its middle at nought, hanging as it does on a body. Nothing, until it has been drawn.
    #[func]
    fn part_mesh(look: i64) -> Option<Gd<ArrayMesh>> {
        match seen(look) { Some(l) => self::look(&l).map(|q| q.mesh), None => good(&*crate::goods::seen(look)?).map(|q| q.0.mesh) }
    }
    /// The box it fills, metres.
    #[func]
    fn part_box(look: i64) -> Aabb {
        let thing = || crate::goods::seen(look).and_then(|d| good(&d)).map_or((Vec3::ZERO, Vec3::ZERO), |q| (q.0.lo, q.0.hi));
        let (lo, hi) = seen(look).map_or_else(thing, |l| self::look(&l).map_or_else(|| l.bulk(), |q| (q.lo, q.hi)));
        Aabb::new(conv::v3(lo), conv::v3(hi - lo))
    }
    /// One part to order, as a slot would show it: `class model seat grade seed coat holes dirt rust soot oil`, `bare` for a body with nothing on
    /// it. Nothing, if nobody makes that.
    #[func]
    fn part_roll(o: VarDictionary) -> VarDictionary {
        rolled(&o).map_or_else(VarDictionary::new, |l| stack_dict(&Stack::part(l)))
    }
    /// Does it take both hands?
    #[func]
    fn part_both(o: VarDictionary) -> bool {
        rolled(&o).is_some_and(|l| parts::both_hands(&l))
    }
    /// The same at once and in the round, for the studio; and as a picture.
    #[func]
    fn part_model(o: VarDictionary) -> Option<Gd<ArrayMesh>> {
        Some(serve(cut(form::loose(&rolled(&o)?))).mesh)
    }
    #[func]
    fn part_drawn(o: VarDictionary, w: i64, h: i64) -> Option<Gd<ImageTexture>> {
        Some(conv::texture(&parts::drawn(&form::loose(&rolled(&o)?), w as i32, h as i32), true))
    }
    /// Where heads go in a piece of furniture, each from the end of the neck; and where a part that is `high` above its own middle hangs on it.
    #[func]
    fn head_places(kind: GString) -> Array<Transform3D> {
        props::kind(&kind.to_string()).map_or_else(Array::new, |k| (0..berths::sockets(k) as u8).map(|i| conv::xf(&berths::seat_at(k, i), 1.0)).collect())
    }
    #[func]
    fn peg_places(kind: GString, high: f32) -> Array<Transform3D> {
        props::kind(&kind.to_string()).map_or_else(Array::new, |k| (0..berths::pegs(k) as u8).map(|i| conv::xf(&parts::hung(k, i, Vec3::Y * high), 1.0)).collect())
    }
    /// What hangs on it, if anything does: an arm, a leg or a body, as `part_roll` calls them.
    #[func]
    fn peg_seat(kind: GString) -> GString {
        props::kind(&kind.to_string()).and_then(berths::hangs).map_or(GString::new(), |s| GString::from(&seat_word(s)))
    }
    /// Lay a part down there, or put it into the bag: for pictures and for trying things out.
    #[func]
    fn show_part(&self, look: i64, at: Vector3) -> bool {
        let Some(l) = seen(look) else { return false };
        self.stage(|st| st.drop_at(Stack::part(l), conv::g3(at) + Vec3::Y * 0.02, Vec3::ZERO)).is_some()
    }
    #[func]
    fn show_gain(&self, look: i64) -> bool {
        let Some(l) = seen(look) else { return false };
        self.stage(|st| st.me().bag.add(Stack::part(l)).is_none()).unwrap_or(false)
    }
    /// An android made to order and put down there: `class model grade seed lose mix off means years`, and how it has fared. Its number.
    #[func]
    fn show_droid(&self, o: VarDictionary, at: Vector3) -> i64 {
        let Some((class, model)) = model_of(&o) else { return 0 };
        let (town, culture) = self.land.as_ref().and_then(|l| l.town_at(at.x as i32, at.z as i32).map(|t| (t.place, t.culture))).unwrap_or((0, 2));
        let p = conv::g3(at);
        self.stage(|st| {
            let q = Draft { model: Some(model), years: number(&o, "years", 0.0), ..Draft::new(class, Role::None, town, culture) };
            let q = if word(&o, "means").is_empty() { q } else { Draft { means: number(&o, "means", 2.0), ..q } };
            let id = st.soc.make_android(&q, p.into());
            let mut r = Rng::new(number(&o, "seed", id as f32) as u64);
            if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() {
                altered(d, &o, &mut r);
                if !word(&o, "off").is_empty() {
                    d.on = false;
                }
            }
            st.soc.p_mut(id).yaw = number(&o, "yaw", 0.0).to_radians();
            st.refit(id);
            st.soc.p_mut(id).at = p.into();
            if st.soc.p(id).put() { st.embody(id) } else { st.put_here(id, p) }
            id as i64
        })
        .unwrap_or(0)
    }
    /// Somebody who is only a head is taken in both hands by `by` (1 is the player); or thrown by them, so fast. For pictures.
    #[func]
    fn show_lift(&self, by: i64, id: i64) -> bool {
        self.stage(|st| st.lift(by as Id, id as Id)).is_some_and(|r| r.map_err(|e| godot_print!("{e}")).is_ok())
    }
    #[func]
    fn show_hurl(&self, by: i64, id: i64, vel: Vector3) -> bool {
        self.stage(|st| st.lift(by as Id, id as Id).and_then(|()| st.hurl(by as Id, id as Id, conv::g3(vel)))).is_some_and(|r| r.map_err(|e| godot_print!("{e}")).is_ok())
    }
    /// The picture has been taken: whoever was set down for it is a long way off, and no piece of anybody lies about or is in the bag.
    #[func]
    fn show_over(&mut self, ids: PackedInt64Array) {
        self.stage(|st| {
            for id in ids.as_slice().iter().map(|i| *i as Id).filter(|i| *i > PLAYER) {
                st.soc.p_mut(PLAYER).bag.slots.iter_mut().filter(|s| s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|l| l.limb.soul == id)).for_each(|s| *s = None);
                let at = st.soc.whereabouts(id);
                st.put_android(id, Berth::Free, at.into());
                st.dismiss(id);
                st.soc.p_mut(id).at = [at[0] + 6000.0, at[1], at[2]];
            }
            st.things.retain(|t| t.stack.lump.is_none());
            st.me().bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.lump.is_some())).for_each(|s| *s = None);
        });
        (self.play.palms.id, self.play.palms.part) = (None, None);
    }
    /// Put somebody who is only a head into the nearest thing that has a place for one: for pictures. False, if there is none.
    #[func]
    fn show_in(&self, id: i64, far: f32) -> bool {
        let at = self.play.pos;
        self.stage(|st| {
            let id = id as Id;
            let mut v = st.about(at, far, 8.0, |q| berths::sockets(q.kind) > 0);
            v.sort_by(|a, b| (Vec3::from(a.pos) - at).length().total_cmp(&(Vec3::from(b.pos) - at).length()));
            let Some(q) = v.into_iter().find(|q| st.whoever_is_in(q.id).len() < berths::sockets(q.kind)) else { return false };
            st.lift(PLAYER, id).and_then(|()| st.put_in(PLAYER, id, q.id, None)).is_ok()
        })
        .unwrap_or(false)
    }
    /// Pieces of somebody that hang on racks and can be seen: how many.
    #[func]
    fn parts_hung(&self) -> i64 {
        self.pegs.count() as i64
    }
    /// And each of them, for whoever wants to walk up to one: `at`, the middle of it; `look`, which one it is; `name`.
    #[func]
    fn parts_up(&self) -> VarArray {
        self.pegs.all().map(|(at, l)| vdict! { "at" => conv::v3(at), "look" => note(l), "name" => l.label().as_str() }.to_variant()).collect()
    }

    /// Put a boot to whatever lies there with nobody's legs under it: a head, or a piece of somebody. `say` why not; `done`, if it went.
    #[func]
    fn kick(&mut self) -> VarDictionary {
        let (Some(a), look) = (self.play.last_pointed(), self.play.look) else { return VarDictionary::new() };
        let r = self.stage(|st| st.boot(&a, look)).flatten();
        match r {
            None => VarDictionary::new(),
            Some(Err(e)) => vdict! { "say" => e.as_str() },
            Some(Ok(())) => {
                self.play.gesture(Act::Punt, 1.0);
                vdict! { "done" => true }
            }
        }
    }
    /// What lies in the boxes of a house that is a piece of somebody, slot by slot: for whoever counts them.
    #[func]
    fn parts_in(&self, town: i64, lot: i64) -> i64 {
        self.stage(|st| st.in_box(Box_::Lot(town as u16, lot as u16)).iter().filter(|s| s.lump.is_some()).count() as i64).unwrap_or(0)
    }
}
