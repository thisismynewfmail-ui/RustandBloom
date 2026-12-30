//! Things that somebody has been made into, on the screen: in one's own hand and in other people's, on the ground, and in the squares of a bag.
//!
//! What one of them looks like follows from its page (`life::wrought`), by the same drawing that the works go by while it is made (`droid::wrought`). That is done on the thread that draws
//! pieces of people (`parts.rs`), and until it is there the plain shape that any such thing has is in its place: nobody waits for it.
//!
//! Whatever shows one has had it through `play::told` a moment before, and that writes down what it looks like ([`note`]): so a mesh or a picture is asked for by that number alone, as with
//! weapons and with limbs.

use crate::conv;
use crate::parts::{self, Bit};
use crate::world::BloomWorld;
use bloom_core::anim::{Animator, Stance};
use bloom_core::droid::{book, Class, Limb, Seat};
use bloom_core::droid::wrought::{in_fist, in_ones_own, laid_down, worn_at, Drawn};
use bloom_core::life::hands::Thing;
use bloom_core::life::item::{self, Stack};
use bloom_core::life::society::Society;
use bloom_core::life::wrought::{self, wares};
use bloom_core::world::lit::Lit;
use glam::{Affine3A, Quat, Vec3};
use bloom_core::life::live::React;
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::Stage;
use godot::classes::{light_3d, ImageTexture, OmniLight3D};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use std::collections::BTreeMap;
use std::sync::Arc;

struct Shown {
    new: BTreeMap<u64, Arc<Drawn>>,
    old: BTreeMap<u64, Arc<Drawn>>,
}
static SHOWN: Mutex<Shown> = Mutex::new(Shown { new: BTreeMap::new(), old: BTreeMap::new() });
const MOST_SHOWN: usize = 800;

/// Write one down before it is shown: the number is what the interface asks about it by.
pub fn note(d: &Drawn) -> i64 {
    let k = d.key() | 1;
    let mut s = SHOWN.lock();
    if !s.new.contains_key(&k) {
        if s.new.len() >= MOST_SHOWN {
            s.old = std::mem::take(&mut s.new);
        }
        s.new.insert(k, Arc::new(d.clone()));
    }
    k as i64
}
pub fn seen(look: i64) -> Option<Arc<Drawn>> {
    let (mut s, k) = (SHOWN.lock(), look as u64);
    if let Some(d) = s.new.get(&k) {
        return Some(d.clone());
    }
    let d = s.old.get(&k)?.clone();
    s.new.insert(k, d.clone());
    Some(d)
}
/// The picture of one for a slot, as soon as it has been drawn.
pub fn icon(look: i64, px: i32) -> Option<Gd<ImageTexture>> {
    let s = parts::shared(px);
    parts::good_picture(&*seen(look)?, s, s)
}

/// Is it one of them that has a shape of its own? (A weapon is drawn by whoever draws weapons, and what is worn is drawn on whoever wears it.)
pub fn is_one(id: u16) -> bool {
    wares::of_item(id).is_some_and(|w| matches!(w.goes, wares::Goes::Thing(_) | wares::Goes::Worn(_)))
}
/// What there is to be drawn of it.
pub fn drawn(soc: &Society, s: &Stack) -> Option<Drawn> {
    is_one(s.id).then(|| wrought::drawn(s, soc.page(s.no()))).flatten()
}
/// What a slot has to know of it, over and above what it has to know of a loaf of bread: `good`, what it is; `look`, what its picture is asked for by; `no`, its number; `plate`, what is on its plate; `does`, `card` and `info`, what there is to say of it; `use`, what one button does with it;
/// `grade`, 1 to 5; `awake`, whether anybody is in it, and `who`, if they can be spoken to.
pub fn tell(soc: &Society, s: &Stack, d: &mut VarDictionary) {
    let Some(w) = wares::of_item(s.id).or_else(|| soc.page(s.no()).map(|p| p.ware())) else { return };
    let page = soc.page(s.no());
    d.set("good", w.id);
    d.set("no", s.no() as i64);
    d.set("grade", 6 - s.q.clamp(1, 5) as i64);
    d.set("awake", page.is_some_and(|p| p.who != 0));
    d.set("card", w.card);
    d.set("use", wrought::uses::the_button(s.id));
    d.set("does", wrought::uses::as_good_as(w, 6 - s.q.clamp(1, 5)).as_str());
    if let Some(p) = page {
        // (whoever can be spoken to)
        d.set("who", if p.who != 0 && soc.p(p.who).wakeful() { p.who as i64 } else { 0 });
        d.set("plate", p.plate.as_str());
        d.set("info", soc.how_it_is(p.no, PLAYER).as_str());
    }
    if let Some(q) = drawn(soc, s) {
        d.set("look", note(&q));
    }
}

/// How one lies on the ground: from its own metres to the world's; and what its mesh is asked for by.
pub fn lying(soc: &Society, t: &Thing) -> Option<(Affine3A, i64)> {
    let d = drawn(soc, &t.stack)?;
    let (lo, hi) = match parts::good(&d) { Some((q, ..)) => (q.lo, q.hi), None => (Vec3::splat(-0.06), Vec3::splat(0.06)) };
    let turn = Quat::from_rotation_y(t.yaw);
    let (down, low) = laid_down(d.kind, lo, hi);
    Some((Affine3A::from_rotation_translation(turn * down, t.pos + Vec3::Y * (0.004 - low)), note(&d)))
}

/// Show it there, if it has been drawn. Until then nothing: is there anything?
pub fn hold(bit: &mut Bit, on: &mut Gd<Node3D>, d: Option<&Drawn>, grip: &Affine3A, light: &Lit, inset: Vector2, layer: u32) -> bool {
    let Some((d, (q, hold))) = d.and_then(|d| Some((d, parts::good(d)?))) else {
        bit.clear();
        return false;
    };
    // (before one's own eyes it is held up where one sees of whom it is)
    let at = if inset.y > 0.0 { in_ones_own(grip, &hold) } else { in_fist(grip, &hold) };
    bit.bear(on, d.key(), &q, &at, layer);
    bit.lens(inset);
    bit.lit(light);
    true
}
/// As it is in somebody's hand: a stick holds on, and so does a brolly; and a key that is before one of its doors opens, a step too early. Where another one of its lot is in the room a hand opens and a lamp goes up.
pub fn in_use(soc: &Society, d: Drawn, at: [f32; 3]) -> Drawn {
    let met = d.no != 0 && soc.page(d.no).is_some_and(|w| w.sees.is_some());
    let set = match d.kind {
        "stick" => 1,
        "brolly" if d.set != 2 => 1,
        "latchkey" => if met || d.no != 0 && soc.before_its_door(d.no, at) { 0 } else { 2 },
        "stitch" if met => 0,
        "lantern" if met && d.set == 1 => 2,
        _ => d.set,
    };
    Drawn { set, ..d }
}
/// What somebody has of them in their left hand and in their right.
pub type Pair = [Option<Arc<Drawn>>; 2];
/// In somebody's hand, or in their bag under that name: the first of its kind that they have.
pub fn in_hand_of(soc: &Society, who: Id, id: u16) -> Option<Arc<Drawn>> {
    if !is_one(id) {
        return None;
    }
    let p = soc.p(who);
    let s = p.hand.iter().chain(p.bag.iter()).find(|s| s.id == id)?;
    // (written down, so that the same one is not put together anew twenty times a second)
    let d = in_use(soc, drawn(soc, s)?, soc.whereabouts(who));
    seen(note(&d))
}
/// What somebody has on that was somebody: each piece of it by itself.
pub type Worn = Vec<Arc<Drawn>>;
/// All of it that somebody has on them, and not taken off for the bath.
pub fn worn_by(soc: &Society, who: Id) -> Worn {
    let w = &soc.p(who).wear;
    w.items.iter().filter(|g| g.wrought != 0 && !w.off.contains(&g.slot())).flat_map(|g| wrought::worn_pieces(g, soc.page(g.wrought))).filter_map(|d| seen(note(&d)))
        // (and what is their own, on somebody who goes about on another body: a back, two hands on two lids)
        .chain(soc.borne_by(who).iter().filter_map(|d| seen(note(d)))).collect()
}
/// What pointing would do just now, in words for the key; empty, if there is nobody by one who would know what is meant.
pub fn to_point(st: &Stage) -> String {
    st.could_point().map_or(String::new(), |(id, shown)| { let n = &st.soc.p(id).given; if shown { format!("hold it out to {n}") } else { format!("point, and {n} goes to look") } })
}
/// Hang it on them: every piece by the joint it goes with, as soon as it has been drawn. (Under it is only leather.)
pub fn wear(bits: &mut Vec<Bit>, on: &mut Gd<Node3D>, v: &[Arc<Drawn>], a: &Animator, light: &Lit, inset: Vector2, layer: u32) {
    bits.resize_with(v.len(), Bit::default);
    for (b, d) in bits.iter_mut().zip(v) {
        let there = parts::good(d).and_then(|(q, hold)| {
            let size = if hold.plate == Vec3::ZERO { q.hi - q.lo } else { hold.plate };
            let (bone, at) = worn_at(d, size, &a.shape, &a.rest)?;
            let at = Affine3A::from_scale(Vec3::splat(1.0 / 32.0)) * a.frames.0[bone.i()] * at * hold.grip.inverse();
            Some((q, at))
        });
        match there {
            Some((q, at)) => { b.bear(on, d.key(), &q, &at, layer); b.lens(inset); b.lit(light); }
            None => b.clear(),
        }
    }
}
/// Somebody who is two wheels: which vehicle, who is in it, and what there is to be drawn of it. (How much there is on the rack is told as `set`.)
pub fn on_wheels(soc: &Society, v: &bloom_core::life::drive::Vehicle) -> Option<(u32, Id, Arc<Drawn>)> {
    if !v.is_somebody() {
        return None;
    }
    let page = soc.page(v.wrought);
    let d = match page {
        Some(p) => p.drawn(bloom_core::droid::wrought::WHOLE),
        None => wrought::on_the_print("roadster", v.seed)?,
    };
    let d = Drawn { set: (v.dress().load * 4.0).round() as u8, shape: bloom_core::droid::wrought::roadster::FRAME, ..d };
    let who = page.map_or(0, |p| p.who);
    Some((v.id, if who != 0 && soc.p(who).alive() { who } else { 0 }, seen(note(&d))?))
}
/// How far it is from the hand that the light of a lamp comes from, metres, in the space of whoever has it.
pub fn shines(grip: &Affine3A, d: &Drawn) -> Option<Vec3> {
    let (_, hold) = parts::good(d)?;
    Some(in_fist(grip, &hold).transform_point3(hold.lamp?))
}

/// A lantern that is open, in somebody's hand: its number, whose hand that is, about where, how far it reaches, and the colour of the light.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub no: u32,
    pub by: Id,
    pub at: Vec3,
    pub far: f32,
    pub glow: u32,
}
/// All of them that are near.
pub fn lamps(st: &Stage) -> Vec<Lamp> {
    st.carried_lights.iter().map(|l| Lamp { no: l.no, by: l.by, at: l.at, far: l.far, glow: st.soc.page(l.no).map_or(0xFFD8A0, |p| p.iris) }).collect()
}
/// So many of them light up what is round them, those that are nearest; of the others one sees only that they are lit. And so many throw shadows.
const REAL: usize = 4;
const SHADOWS: usize = 2;

/// The lights that go with the lanterns.
#[derive(Default)]
pub struct Lanterns {
    now: Vec<Lamp>,
    up: FxHashMap<u32, (Gd<OmniLight3D>, f32)>,
    clock: f32,
}
impl Lanterns {
    /// The word from the simulation: which there are.
    pub fn hear(&mut self, v: Vec<Lamp>) {
        self.now = v;
    }
    /// One picture. `seen` is where some of them are to be seen by now, by their number: that is more exact than what the simulation knows. By day (`night` 0) nobody can tell whether they are lit.
    pub fn show(&mut self, dt: f32, cam: Vec3, night: f32, seen: &FxHashMap<u32, Vec3>, parent: &mut Gd<Node3D>) {
        if self.now.is_empty() && self.up.is_empty() {
            return;
        }
        self.clock += dt;
        let mut v: Vec<(f32, Lamp)> = self.now.iter().map(|l| { let at = seen.get(&l.no).copied().unwrap_or(l.at); ((at - cam).length(), Lamp { at, ..*l }) }).filter(|q| q.0 < 60.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(REAL);
        for (i, (_, l)) in v.iter().enumerate() {
            let q = self.up.entry(l.no).or_insert_with(|| {
                let mut n = OmniLight3D::new_alloc();
                n.set_param(light_3d::Param::ATTENUATION, 0.65);
                parent.add_child(&n);
                (n, 0.0)
            });
            // (it comes up as an eye opens)
            q.1 += (l.far - q.1) * (1.0 - (-dt * 9.0).exp());
            // half their own colour, and half that of any lamp; and it is never quite still
            let mix = |s: u32, w: f32| ((l.glow >> s & 255) as f32 / 255.0) * 0.45 + w * 0.55;
            let stir = 1.0 + 0.035 * (self.clock * 7.3 + l.no as f32).sin() + 0.02 * (self.clock * 17.0 + l.no as f32 * 2.0).sin();
            // (a hand's breadth outside of the glass, to the side from which one looks at it: from in there it would burn her own two hands white, and one would not see whose they are)
            let to = (cam - l.at).normalize_or(Vec3::Y);
            q.0.set_position(conv::v3(l.at + to * 0.20 + Vec3::Y * 0.08));
            q.0.set_color(Color::from_rgb(mix(16, 1.0), mix(8, 0.74), mix(0, 0.42)));
            q.0.set_param(light_3d::Param::RANGE, q.1.max(0.1) * 1.35);
            q.0.set_param(light_3d::Param::ENERGY, 1.6 * (0.10 + 0.90 * night) * stir * (q.1 / l.far.max(0.1)).min(1.0));
            q.0.set_shadow(i < SHADOWS);
        }
        self.up.retain(|no, q| {
            if v.iter().any(|l| l.1.no == *no) {
                return true;
            }
            // (and goes as one shuts)
            q.1 -= dt * 40.0;
            if q.1 > 0.0 {
                q.0.set_param(light_3d::Param::RANGE, q.1.max(0.1) * 1.35);
                return true;
            }
            q.0.queue_free();
            false
        });
    }
    /// How many there are, for whoever counts.
    pub fn count(&self) -> usize {
        self.up.len()
    }
}

fn word(o: &VarDictionary, k: &str) -> String {
    o.get(k).map(|v| v.to_string()).unwrap_or_default()
}
fn number(o: &VarDictionary, k: &str, or: i64) -> i64 {
    word(o, k).parse::<f32>().map_or(or, |v| v as i64)
}
/// Which row, out of which model, and how good, as somebody has asked for it: `kind class model grade seed`.
fn order(o: &VarDictionary) -> Option<(&'static wares::Ware, (Class, u8, u32), u8)> {
    let class = Class::by_name(&word(o, "class")).unwrap_or(Class::Basic);
    let model = number(o, "model", 0).clamp(0, book::models(class).len() as i64 - 1) as u8;
    Some((wares::ware(&word(o, "kind"))?, (class, model, number(o, "seed", 7) as u32), number(o, "grade", 4).clamp(1, 5) as u8))
}

#[godot_api(secondary)]
impl BloomWorld {
    /// One of them made up, for a picture: `kind class model grade seed shape set step`; the number its picture is asked for by, or 0.
    #[func]
    fn good_roll(o: VarDictionary) -> i64 {
        let Some((w, (class, model, seed), grade)) = order(&o) else { return 0 };
        let print = wrought::print_of(&Limb::new(class, model, Seat::ArmR, seed));
        let Some(d) = wrought::looks_like(w, print, grade, 0).and_then(|s| wrought::drawn(&s, None)) else { return 0 };
        note(&Drawn { shape: number(&o, "shape", d.shape as i64) as u8, set: number(&o, "set", d.set as i64) as u8, step: number(&o, "step", d.step as i64) as u8, no: number(&o, "no", 1000 + seed as i64) as u32, steel: number(&o, "steel", 0) > 0, ..d })
    }
    /// The player points, or holds out what is in their hand, to whoever goes about with them on another body. What there is to say to that.
    #[func]
    fn point_at(&self) -> GString {
        self.stage(|st| st.points()).flatten().unwrap_or_default().into()
    }
    /// The same at once and in the round, for the studio: `mesh`, `grip`, `lamp`, and the box it fills.
    #[func]
    fn good_model(look: i64) -> VarDictionary {
        let Some(d) = seen(look) else { return VarDictionary::new() };
        let (q, hold) = parts::good_now(&d);
        vdict! { "mesh" => &q.mesh, "grip" => conv::xf(&hold.grip, 1.0), "lamp" => conv::v3(hold.lamp.unwrap_or(Vec3::ZERO)), "lo" => conv::v3(q.lo), "hi" => conv::v3(q.hi) }
    }
    /// One of them painted, so large, for the card about it; nothing, as long as it is being drawn.
    #[func]
    fn good_picture(look: i64, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
        parts::good_picture(&*seen(look)?, w, h)
    }
    /// For pictures, and for trying things out: one of them as `good_roll` has it, and somebody has it from now on (1 is the player, who has it in the place that is chosen; anybody else in their right
    /// hand). Its number, or 0.
    #[func]
    fn show_good(&self, o: VarDictionary, to: i64) -> i64 {
        let Some((w, of, grade)) = order(&o) else { return 0 };
        self.stage(|st| {
            let to = to.max(1) as Id;
            let v = match st.soc.is_had_for_nothing(w.id, of, grade, number(&o, "shape", 0) as u8, to) {
                Ok(v) => v,
                Err(e) => { godot_print!("{e}"); return 0 }
            };
            let no = v.first().map_or(0, |s| s.no());
            if let Some(p) = st.soc.page_mut(no) { p.set = number(&o, "set", p.set as i64) as u8 }
            if let Some(who) = st.soc.soul_of(no) { st.soc.wake(who, to) }
            let slot = st.you.slot;
            for (i, s) in v.into_iter().enumerate() {
                let id = s.id;
                if let Some(g) = s.wear.clone() {
                    st.soc.p_mut(to).wear.put(g);
                } else if to == PLAYER && i == 0 {
                    let bag = &mut st.me().bag;
                    if bag.slots.len() <= slot { bag.slots.resize(slot + 1, None) }
                    bag.slots[slot] = Some(s);
                } else {
                    st.soc.p_mut(to).bag.slots.push(Some(s));
                    if let Some(a) = st.get_mut(to) { a.hold = [0, id] }
                }
            }
            st.refit(to);
            no as i64
        })
        .unwrap_or(0)
    }
    /// For pictures: of whoever is about and grown up, the nearest, or the second or third nearest, stands there now, turned that way, and listens. Their number, or 0.
    #[func]
    fn show_grown(&self, nth: i64, at: Vector3, yaw: f32) -> i64 {
        let here = self.play.pos;
        self.stage(|st| {
            let mut v: Vec<(f32, Id)> = st.live.iter().flatten().filter(|a| a.id > PLAYER && !st.soc.too_young(a.id) && st.soc.p(a.id).droid.is_none()).map(|a| ((a.pos - here).length(), a.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let Some(id) = v.get(nth.max(0) as usize).map(|x| x.1) else { return 0 };
            if let Some(a) = st.get_mut(id) {
                a.halt();
                a.plan.clear();
                (a.pos, a.yaw, a.vel) = (conv::g3(at), yaw, Vec3::ZERO);
                (a.stance, a.react) = (Stance::Stand, React::Held { by: PLAYER });
            }
            id as i64
        })
        .unwrap_or(0)
    }
    /// The same, put down there.
    #[func]
    fn show_good_at(&self, o: VarDictionary, at: Vector3) -> i64 {
        let Some((w, of, grade)) = order(&o) else { return 0 };
        self.stage(|st| {
            let Ok(v) = st.soc.is_had_for_nothing(w.id, of, grade, number(&o, "shape", 0) as u8, 0) else { return 0 };
            let no = v.first().map_or(0, |s| s.no());
            v.into_iter().for_each(|s| { st.drop_at(s, conv::g3(at) + Vec3::Y * 0.02, Vec3::ZERO); });
            no as i64
        })
        .unwrap_or(0)
    }
}

/// A plain one, for whoever only knows the sort.
pub fn plain(id: u16) -> Option<Drawn> {
    is_one(id).then(|| wrought::drawn(&Stack::new(id, 1), None)).flatten()
}
/// Is it worth asking at all? (Most of what goes through a hand is bread.)
pub fn maybe(id: u16) -> bool {
    id >= item::LATCHKEY && is_one(id)
}
