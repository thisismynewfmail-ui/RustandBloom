//! What the pages about androids ask of the world: one of them from head to foot, with whatever hangs on it and whatever one
//! has to hang on it; what a machine at a works finds, and what it would cost; who stands in a showroom; what there is in a
//! yard. And the overseer's bench for them.
//!
//! Nothing is decided here. Whose it is, whether it lets one, what comes off worse and what anything costs is in the library
//! (`life/works.rs`, `life/berth.rs`, `life/bidding.rs`); whatever comes back as words is a whole sentence saying why not, and
//! no words at all means that it is done.
//!
//! A part is shown by a number, as a weapon is (`cards.rs`): whoever shows a slot has had it through `stack_dict` a moment
//! before, and that writes down which part it was ([`note`]). Its picture is drawn by that number on a thread of its own.

use crate::cards::hue;
use crate::conv;
use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_core::body::mesh::Surf;
use bloom_core::body::skeleton::B;
use bloom_core::body::wardrobe;
use bloom_core::civ::own::machina;
use bloom_core::color::Canvas;
use bloom_core::droid::book::{self, Gear};
use bloom_core::droid::form::{self, Loose};
use bloom_core::droid::{Berth, Change, Class, Droid, Limb, Lump, Past, Seat, Soil, GRADES, GRADE_HUE};
use bloom_core::life::bay::{put_together, Held};
use bloom_core::life::bidding::{bears, governed, Bid};
use bloom_core::life::item::Stack;
use bloom_core::life::made::Draft;
use bloom_core::life::mind::Goal;
use bloom_core::life::person::{Id, Person, Role, PLAYER};
use bloom_core::life::sayso::Order;
use bloom_core::life::stage::Stage;
use bloom_core::life::works::{Wanted, Which};
use bloom_core::rng::Rng;
use bloom_core::time::DAY;
use crossbeam_channel::{unbounded, Receiver, Sender, TryRecvError};
use glam::{Mat3, Vec2, Vec3};
use godot::classes::{Engine, ImageTexture};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

type Place = (u16, u16);

/// Whoever is no further off than this has come along with one, metres.
const WITH_ONE: f32 = 9.0;

pub(crate) fn lot_of(l: Vector2i) -> Place {
    (l.x.max(0) as u16, l.y.max(0) as u16)
}
/// The name of a socket as the scripts write it: `left_arm`.
fn seat_name(s: Seat) -> String {
    s.name().replace(' ', "_")
}
/// What it can be sent out for, as the scripts call it; `w` is whom it is about, if it is about anybody.
fn errand(what: &str, w: Id) -> Option<Order> {
    Some(match what { "food" => Order::Food, "fill" => Order::Fill, "say" => Order::Say(w), "fetch" => Order::Fetch(w), "notin" => Order::NotIn, _ => return None })
}
/// Done, or why not.
pub(crate) fn said(r: Option<Result<(), String>>) -> GString {
    GString::from(&r.unwrap_or(Err("There is no world to do that in.".into())).err().unwrap_or_default())
}

// ------------------------------------------------------------------ which one was that?

struct Shown {
    new: BTreeMap<u64, Lump>,
    old: BTreeMap<u64, Lump>,
}
static SHOWN: Mutex<Shown> = Mutex::new(Shown { new: BTreeMap::new(), old: BTreeMap::new() });
const MOST_SHOWN: usize = 2000;

/// Write a part down before it is shown: the number is what the pages ask about it by. Two with the same number are the same in
/// every way. (Nobody may lock the stage while holding this.)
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
pub fn seen(no: i64) -> Option<Lump> {
    let (mut s, k) = (SHOWN.lock(), no as u64);
    if let Some(l) = s.new.get(&k) {
        return Some(*l);
    }
    let l = *s.old.get(&k)?;
    s.new.insert(k, l);
    Some(l)
}

/// What a slot has to know of a part of somebody, over and above what it has to know of a loaf of bread: which one it is
/// (`lump`), where it goes, and how good it still is. Whatever is there already is left as it is.
pub fn tell(s: &Stack, d: &mut VarDictionary) {
    let Some(l) = s.lump.as_deref() else { return };
    let q = &l.limb;
    let goes: PackedStringArray = Seat::ALL.into_iter().filter(|t| *t != Seat::Head && q.seat.goes(*t)).map(|t| GString::from(&seat_name(t))).collect::<Vec<_>>().into();
    let (coins, hours) = q.mending((q.grade + 1).min(5));
    let mut put = |k: &str, v: Variant| if !d.contains_key(k) { d.set(k, &v) };
    put("part", true.to_variant());
    put("lump", note(l).to_variant());
    put("seat", seat_name(q.seat).to_variant());
    put("class", q.class.name().to_variant());
    put("model", q.model().name.to_variant());
    put("grade", (q.grade as i64).to_variant());
    put("grade_name", q.grade_name().to_variant());
    put("hue", hue(GRADE_HUE[q.grade.min(5) as usize]).to_variant());
    put("goes", goes.to_variant());
    put("broken", q.broken().to_variant());
    put("wear", (q.wear as i64).to_variant());
    put("holes", (q.holes as i64).to_variant());
    // (which can it was: nought is the colour it came in, and `coat` is what that is called)
    put("spray", (q.coat as i64).to_variant());
    put("mass", l.mass().to_variant());
    put("coins", coins.to_variant());
    put("hours", hours.to_variant());
    put("somebody", (q.soul != 0).to_variant());
    d.set("weight", l.mass());
}
pub(crate) fn part_dict(l: Lump) -> VarDictionary {
    let s = Stack::part(l);
    let mut d = stack_dict(&s);
    tell(&s, &mut d);
    d
}

/// A head with somebody in it, as a slot would show it. Behind the eyes of whoever is switched off it is dark, and that is another picture
/// (`form::Figure::lump` goes by whether there is anybody in it).
pub(crate) fn head_dict(d: &Droid) -> VarDictionary {
    let l = d.ticket();
    let mut q = part_dict(l);
    if !d.on {
        q.set("lump", note(&Lump { limb: Limb { soul: 0, ..d.head }, ..l }));
    }
    q
}

/// What everybody who is told of somebody has to know if that is an android: that it is one, what it is called by those who
/// make them, how full it is and how whole. (`person`, `party`)
pub fn about(p: &Person, d: &mut VarDictionary) {
    d.set("droid", p.made());
    let Some(q) = &p.droid else { return };
    d.set("model", q.model().name);
    d.set("what", q.class().name());
    d.set("class_of", key_of(q.class()));
    d.set("on", q.on && q.boot <= 0.0);
    d.set("charge", q.charge);
    d.set("health", q.health());
    d.set("dread", q.dread);
    d.set("bears", bears(q.dread));
    d.set("body", q.describe().as_str());
    d.set("pressed", q.block().map_or("", |b| b.how.word()));
    d.set("tall", q.tall());
    d.set("height", q.tall() * 100.0);
    d.set("wears", q.class().wears() && q.torso.is_some());
    d.set("portable", q.portable());
    d.set("yours", q.owner == PLAYER);
    d.set("face", &head_dict(q));
}
/// A class in one word, for the scripts.
fn key_of(c: Class) -> &'static str {
    ["basic", "fembot", "nandroid", "labor", "misc"][c as usize]
}

// ------------------------------------------------------------------ pictures

/// Which picture: of what, how wide and how high.
type Ask = (u64, i32, i32);
/// How much is kept, in bytes of paint, and how many are hung in one frame.
const ROOM: usize = 20 << 20;
const A_FRAME: u8 = 4;

/// Whoever draws parts, on a thread of their own: whatever was asked for last comes first.
struct Board {
    jobs: Sender<(Ask, Lump)>,
    done: Receiver<(Ask, Canvas)>,
    asked: FxHashSet<Ask>,
    dry: Vec<(Ask, Canvas)>,
    hung: FxHashMap<Ask, (Gd<ImageTexture>, u64)>,
    bytes: usize,
    frame: u64,
    left: u8,
}
impl Board {
    fn new() -> Board {
        let (jobs, rx) = unbounded::<(Ask, Lump)>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("draughtsman", move || {
            let mut pile: Vec<(Ask, Lump)> = vec![];
            // (one is wanted small and large, one after the other)
            let mut last: Vec<(u64, Loose)> = vec![];
            loop {
                if pile.is_empty() {
                    match rx.recv() { Ok(j) => pile.push(j), Err(_) => return }
                }
                loop {
                    match rx.try_recv() { Ok(j) => pile.push(j), Err(TryRecvError::Empty) => break, Err(_) => return }
                }
                let Some((ask, l)) = pile.pop() else { continue };
                let k = last.iter().position(|m| m.0 == ask.0).unwrap_or_else(|| {
                    if last.len() > 5 {
                        last.remove(0);
                    }
                    last.push((ask.0, form::loose(&l)));
                    last.len() - 1
                });
                // (what has been pressed is as broad as it is long, whatever it was)
                let (seat, whole) = if l.pressed.is_some() { (Seat::Torso, false) } else { (l.limb.seat, l.on.iter().any(|o| o.is_some())) };
                if tx.send((ask, drawn(&last[k].1, seat, whole, ask.1, ask.2))).is_err() {
                    return;
                }
            }
        });
        Board { jobs, done, asked: Default::default(), dry: vec![], hung: Default::default(), bytes: 0, frame: 0, left: 0 }
    }
    /// Hang what is dry, a few a frame, and take down what nobody has looked at for longest.
    fn turn(&mut self) {
        let now = Engine::singleton().get_process_frames();
        if now != self.frame {
            (self.frame, self.left) = (now, A_FRAME);
        }
        while let Ok(c) = self.done.try_recv() {
            self.dry.push(c);
        }
        while self.left > 0 {
            let Some((ask, c)) = self.dry.pop() else { break };
            self.left -= 1;
            self.asked.remove(&ask);
            self.bytes += c.px.len() * 4;
            self.hung.insert(ask, (conv::texture(&c, true), now));
        }
        if self.bytes > ROOM {
            let mut v: Vec<(u64, Ask)> = self.hung.iter().map(|(k, q)| (q.1, *k)).collect();
            v.sort_unstable();
            for (t, k) in v {
                if self.bytes < ROOM * 3 / 4 || t + 90 > now {
                    break;
                }
                self.hung.remove(&k);
                self.bytes -= (k.1 * k.2 * 4) as usize;
            }
        }
    }
}
thread_local! {
    static BOARD: RefCell<Option<Board>> = const { RefCell::new(None) };
}
/// Before the engine goes, everything that is its goes back.
pub fn give_back() {
    drop(BOARD.with(|r| r.borrow_mut().take()));
}
/// A picture of a part, `w` by `h`: across the corner of a square, along anything wider. Nothing, for as long as it takes to
/// draw: ask again.
pub fn picture(l: &Lump, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
    let ask = (l.key(), w.clamp(16, 1200), h.clamp(16, 900));
    BOARD.with(|r| {
        let mut r = r.borrow_mut();
        let e = r.get_or_insert_with(Board::new);
        e.turn();
        if let Some(q) = e.hung.get_mut(&ask) {
            q.1 = e.frame;
            return Some(q.0.clone());
        }
        if e.asked.insert(ask) {
            let _ = e.jobs.send((ask, *l));
        }
        None
    })
}

/// One part, as it would look laid out to be photographed: the light from the upper left, and nothing behind it.
fn drawn(q: &Loose, seat: Seat, whole: bool, w: i32, h: i32) -> Canvas {
    // (twice as fine, and then rubbed down)
    let (big, tall) = (w * 2, h * 2);
    let long = seat.arm() || seat.leg() || seat == Seat::Torso && whole;
    let wide = w as f32 / h as f32;
    // it faces whoever looks, turned a little so that one sees that it is round
    let face = Mat3::from_rotation_y(std::f32::consts::PI + match seat { Seat::Head => -0.42, Seat::Torso => -0.35, s => 0.55 * s.side() });
    let tip = Mat3::from_rotation_x(if seat == Seat::Head { 0.06 } else { 0.10 });
    let lay = Mat3::from_rotation_z(match () { _ if !long => 0.0, _ if wide > 1.6 => std::f32::consts::FRAC_PI_2, _ if wide < 0.7 => 0.0, _ => 0.72 });
    let m = lay * tip * face;
    let at = |p: &[f32; 3]| m * Vec3::from(*p);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in q.body.pos.iter().chain(&q.face.pos) {
        let v = at(p);
        (lo, hi) = (lo.min(v), hi.max(v));
    }
    let mut c = Canvas::new(big, tall);
    if lo.x >= hi.x || lo.y >= hi.y {
        return Canvas::new(w, h);
    }
    let k = ((big as f32 - 8.0) / (hi.x - lo.x)).min((tall as f32 - 8.0) / (hi.y - lo.y));
    let mid = (lo + hi) * 0.5;
    let mut deep = vec![f32::MAX; (big * tall) as usize];
    let sun = Vec3::new(-0.40, 0.72, 0.62).normalize();
    let mut lay_down = |s: &Surf, paint: &Canvas| {
        let v: Vec<Vec3> = s.pos.iter().map(|p| { let v = (at(p) - mid) * k; Vec3::new(big as f32 * 0.5 + v.x, tall as f32 * 0.5 - v.y, -v.z) }).collect();
        for t in s.idx.chunks_exact(3) {
            let [a, b, d] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let (p, n) = ([v[a], v[b], v[d]], (m * Vec3::from(s.nrm[a])).normalize_or(Vec3::Z));
            // (thin sheet is seen from behind as well)
            let n = if n.z < 0.0 { -n } else { n };
            let light = 0.52 + 0.56 * n.dot(sun).max(0.0) + 0.08 * n.y;
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            if area.abs() < 1e-5 {
                continue;
            }
            let (l, u) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            let uv = [a, b, d].map(|i| Vec2::from(s.uv[i]));
            let tint = [a, b, d].map(|i| s.col[i]);
            for y in (l.y.floor().max(0.0) as i32)..=(u.y.ceil().min(tall as f32 - 1.0) as i32) {
                for x in (l.x.floor().max(0.0) as i32)..=(u.x.ceil().min(big as f32 - 1.0) as i32) {
                    let o = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let e = |a: Vec3, b: Vec3| (b.x - a.x) * (o.y - a.y) - (o.x - a.x) * (b.y - a.y);
                    let g = [e(p[1], p[2]) / area, e(p[2], p[0]) / area, e(p[0], p[1]) / area];
                    if g.iter().any(|v| *v < -1e-4) {
                        continue;
                    }
                    let z = p[0].z * g[0] + p[1].z * g[1] + p[2].z * g[2];
                    let i = (y * big + x) as usize;
                    if z >= deep[i] {
                        continue;
                    }
                    let t = uv[0] * g[0] + uv[1] * g[1] + uv[2] * g[2];
                    let px = paint.get(((t.x * paint.w as f32) as i32).clamp(0, paint.w - 1), ((t.y * paint.h as f32) as i32).clamp(0, paint.h - 1));
                    // (a hole one can see through)
                    if px[3] < 128 {
                        continue;
                    }
                    // what is lit from inside has no use for a lamp
                    let k = if px[3] < 254 { 1.12 } else { light };
                    deep[i] = z;
                    c.px[i] = std::array::from_fn(|j| if j == 3 { 255 } else { (px[j] as f32 * k * (tint[0][j] as f32 * g[0] + tint[1][j] as f32 * g[1] + tint[2][j] as f32 * g[2]) / 255.0).clamp(0.0, 255.0) as u8 });
                }
            }
        }
    };
    lay_down(&q.body, &q.atlas);
    if !q.face.idx.is_empty() {
        lay_down(&q.face, &q.mien);
    }
    // a dark edge, so that what is white is not lost on glass and what is black not on black
    let solid = |c: &Canvas, x: i32, y: i32| c.get(x, y)[3] == 255;
    let edge: Vec<i32> = (0..big * tall).filter(|i| { let (x, y) = (i % big, i / big); !solid(&c, x, y) && [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)].iter().any(|(a, b)| solid(&c, x + a, y + b)) }).collect();
    for i in edge {
        c.px[i as usize] = [6, 16, 16, 220];
    }
    let mut out = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| c.get(x * 2 + a, y * 2 + b));
            let a: u32 = four.iter().map(|p| p[3] as u32).sum();
            if a > 0 {
                let ch = |j: usize| (four.iter().map(|p| p[j] as u32 * p[3] as u32).sum::<u32>() / a) as u8;
                out.px[(y * w + x) as usize] = [ch(0), ch(1), ch(2), (a / 4) as u8];
            }
        }
    }
    out
}

// ------------------------------------------------------------------ what there is to say of a part

/// How far along a bar a number goes, against a grown person's 1: that is at `PERSON` of the way.
fn share(v: f32) -> f32 {
    ((1.0 + 2.0 * v.max(0.0)).ln() / 15f32.ln()).clamp(0.02, 1.0)
}
/// What it can do as it is, each `k name v text`, by the words `Droid::able` goes by. `v` is how long its bar is.
fn does(l: &Limb) -> VarArray {
    let (c, k) = (l.model().can, l.sound());
    let times = |v: f32| if v >= 1.95 { format!("{v:.1} x") } else { format!("{:.0}%", v * 100.0) };
    let v: Vec<(&str, &str, f32)> = match l.seat {
        Seat::Head => vec![("sight", "Sight", (0.35 + 0.65 * k) * c.sight), ("hearing", "Hearing", (0.35 + 0.65 * k) * c.hearing)],
        Seat::Torso => vec![("guard", "Plating", c.guard * k / 0.35), ("lift", "Carries", c.lift * (0.35 + 0.65 * k))],
        s if s.arm() => vec![("lift", "Lifts", c.lift * (0.35 + 0.65 * k)), ("deft", "Fine work", c.deft * (0.3 + 0.7 * k)), ("hit", "A blow", c.hit * (0.4 + 0.6 * k))],
        _ => vec![("speed", "Pace", c.speed * (0.45 + 0.6 * k)), ("reach", "Stride", l.model().build.tall / 170.0)],
    };
    v.into_iter().map(|(key, n, v)| { let v = if l.broken() { 0.0 } else { v }; vdict! { "k" => key, "name" => n, "v" => if v <= 0.0 { 0.0 } else { share(v) }, "text" => if v <= 0.0 { "nothing".to_string() } else { times(v) }.as_str() }.to_variant() }).collect()
}
/// What it goes about on, for a body: in words.
fn gear_words(g: Gear) -> &'static str {
    match g {
        Gear::Legs => "has hips, with a socket for a leg on either side",
        Gear::Paws => "goes on all fours, and takes any legs",
        Gear::Tracks => "goes on tracks, and has no hips to fit a leg to",
        Gear::Wheels => "goes on wheels, and has no hips to fit a leg to",
        Gear::Skirt => "has a skirt with everything under it, and no hips",
        Gear::Hover => "hangs in the air, and has no hips",
        Gear::None => "goes nowhere",
    }
}
/// What has got on it, and how thickly.
fn soil_words(l: &Limb) -> String {
    let much = |v: f32| if v > 0.7 { "caked with " } else if v > 0.35 { "a good deal of " } else { "some " };
    let v: Vec<String> = [(Soil::Dirt, "dirt"), (Soil::Rust, "rust"), (Soil::Soot, "soot"), (Soil::Oil, "oil")].into_iter().filter(|(s, _)| l.soil(*s) > 0.12).map(|(s, w)| format!("{}{w}", much(l.soil(s)))).collect();
    bloom_core::droid::list(&v)
}
fn times(n: u8) -> String {
    match n { 1 => "once".into(), 2 => "twice".into(), n => format!("{n} times") }
}

/// Everything there is to say of a part. (`whose` is what the books say of whoever had it first.)
fn card(l: &Lump, whose: Option<String>, mine: bool) -> VarDictionary {
    let q = &l.limb;
    let m = q.model();
    let mut lines = VarArray::new();
    let mut say = |sign: &str, s: String, bad: bool| lines.push(&varray![sign, s.as_str(), bad].to_variant());
    match whose {
        Some(w) => say("person", w, false),
        None if mine => say("person", "It came with this one.".into(), false),
        None => say("person", "Nobody remembers whose it was.".into(), false),
    }
    if q.seat == Seat::Torso {
        say("gear", format!("It {}.", gear_words(m.gear)), false);
    }
    let on: Vec<String> = l.on.iter().flatten().map(|o| o.label()).collect();
    if !on.is_empty() {
        say("person", format!("Still on it: {}.", bloom_core::droid::list(&on)), false);
    }
    if q.broken() {
        say("warn", "No socket will close on it until a works has had it on the bench.".into(), true);
    }
    if q.off > 0 {
        say("hand", format!("It has been taken off somebody {}, and each time it lost a grade.", times(q.off)), q.grade < 3);
    }
    if q.mended > 0 {
        say("wrench", format!("It has been mended {}.", times(q.mended)), false);
    }
    if q.holes > 0 {
        say("target", if q.holes == 1 { "Something has gone through it.".into() } else { format!("{} holes in it that nobody has filled.", q.holes) }, true);
    }
    let dirt = soil_words(q);
    if !dirt.is_empty() {
        say("drop", format!("On it: {dirt}."), false);
    }
    if q.coat > 0 {
        if let Some(c) = book::SPRAYS.get(q.coat as usize - 1) {
            say("star", format!("Somebody has had it sprayed {}.", c.0), false);
        }
    }
    let mend: VarArray = (q.grade..=5).filter(|g| *g > 0).filter_map(|g| { let (c, h) = q.mending(g); (c > 0.0).then(|| vdict! { "to" => g as i64, "name" => GRADES[g as usize], "hue" => hue(GRADE_HUE[g as usize]), "coins" => c, "hours" => h }.to_variant()) }).collect();
    vdict! {
        "name" => l.label().as_str(), "plain" => q.plain().as_str(), "seat" => q.seat.name(), "model" => m.name, "maker" => m.maker, "sort" => q.class.name(), "words" => if q.seat == Seat::Head { m.blurb } else { "" }, "grade" => q.grade as i64, "grade_name" => q.grade_name(),
        "hue" => hue(GRADE_HUE[q.grade.min(5) as usize]), "wear" => q.wear as i64, "sound" => q.sound(), "does" => &does(q), "lines" => &lines, "mend" => &mend, "mass" => l.mass(), "worth" => l.worth(), "person" => share(1.0),
    }
}

// ------------------------------------------------------------------ the whole of one

/// What it can do as it stands, in words and bars, in the order one would ask.
fn able(d: &Droid) -> VarDictionary {
    let a = d.able();
    vdict! { "speed" => a.speed, "lift" => a.lift, "deft" => a.deft, "hands" => a.hands as i64, "sight" => a.sight, "hearing" => a.hearing, "stairs" => a.stairs, "ladders" => a.ladders, "hit" => a.hit, "guard" => a.guard }
}
/// How it gets about, in a few words.
fn goes_about(d: &Droid) -> &'static str {
    use bloom_core::droid::Go;
    match d.go() {
        Go::Walk => "on two legs",
        Go::Hop => "hops, and holds on to things",
        Go::Drag => "drags itself along by its arms",
        Go::Roll => match d.gear() { Gear::Tracks => "on tracks", Gear::Wheels => "on wheels", Gear::Hover => "in the air, and hums", _ => "on what is under its skirt" },
        Go::Trot => "on all fours",
        Go::Not => "not at all",
    }
}

fn dossier(st: &Stage, id: Id) -> Option<VarDictionary> {
    if id == 0 || id as usize >= st.soc.people.len() {
        return None;
    }
    let (s, p) = (&st.soc, st.soc.p(id));
    let d = p.droid.as_deref()?;
    let (m, now) = (d.model(), s.clock.t);
    let mut parts = VarDictionary::new();
    for (seat, l) in d.all() {
        // (a head with somebody in it is not a thing in a box. It is only shown like one)
        let mut q = if seat == Seat::Head { head_dict(d) } else { part_dict(Lump::from(*l)) };
        q.set("own", if seat == Seat::Head { 1.0 } else { d.own[seat as usize - 1] });
        q.set("mine", l.first == id || seat == Seat::Head);
        q.set("askew", l.seat != seat);
        parts.set(seat_name(seat).as_str(), &q);
    }
    let names = |v: Vec<Seat>| -> PackedStringArray { v.into_iter().map(|s| GString::from(&seat_name(s))).collect::<Vec<_>>().into() };
    let past: VarArray = s.parts_history(id).into_iter().map(|(t, w)| vdict! { "when" => ((now - t) / DAY).max(0.0), "text" => w.as_str() }.to_variant()).collect();
    let bids = Bid::ALL.into_iter().fold(VarDictionary::new(), |mut v, b| { v.set(b.name(), st.would_bid(PLAYER, id, b).err().unwrap_or_default().as_str()); v });
    // (and what it can be sent out for, if it is one's own to send)
    let bids = ["food", "fill", "notin"].into_iter().fold(bids, |mut v, k| { v.set(k, errand(k, 0).and_then(|o| st.could_do(PLAYER, id, o).err()).unwrap_or_default().as_str()); v });
    let spare: VarArray = p.bag.slots.iter().enumerate().filter_map(|(i, x)| { let x = x.as_ref()?; x.lump.as_ref()?; let mut q = stack_dict(x); tell(x, &mut q); q.set("at", i as i64); Some(q.to_variant()) }).collect();
    let wears = d.class().wears() && d.torso.is_some();
    let wear: VarArray = if wears { p.wear.items.iter().filter(|g| !matches!(g.slot(), wardrobe::Slot::InnerTop | wardrobe::Slot::InnerBottom)).map(|g| { let mut q = stack_dict(&Stack::garment(g.clone())); q.set("slot", format!("{:?}", g.slot()).as_str()); q.set("off", p.wear.off.contains(&g.slot())); q.to_variant() }).collect() } else { VarArray::new() };
    let t = p.tie(PLAYER).copied();
    let odd = d.odd();
    let mut out = vdict! {
        "id" => id as i64, "name" => p.name().as_str(), "given" => p.given.as_str(), "alive" => p.alive(), "class" => d.class().name(), "class_of" => key_of(d.class()), "model" => m.name, "maker" => m.maker, "blurb" => m.blurb, "body" => d.describe().as_str(),
        "grade" => d.head.grade as i64, "grade_name" => d.head.grade_name(), "hue" => hue(GRADE_HUE[d.head.grade.min(5) as usize]), "on" => d.on, "boot" => d.boot, "charge" => d.charge, "dread" => d.dread, "govern" => d.govern, "bears" => bears(d.dread), "governed" => governed(d.govern),
        "whose" => st.papers_words(id).as_str(), "owner" => d.owner as i64, "price" => d.price.unwrap_or(-1.0), "serves" => st.post_words(id).as_str(), "say" => st.speaks_of_itself(id).as_str(), "status" => s.status(id).as_str(), "able" => &able(d), "goes" => goes_about(d),
        "parts" => &parts, "sockets" => &names(Seat::ALL.into_iter().filter(|s| d.socket(*s) && (!s.arm() || d.torso.is_some_and(|t| t.model().arms))).collect()), "lacks" => &names(d.lacks().collect()), "past" => &past, "portable" => d.portable(),
        "berth" => match d.berth { Berth::Free => "free", Berth::Held(_) => "held", Berth::Bagged(_) => "bagged", Berth::Set(..) => "set", Berth::Rig(..) => "rig", Berth::Line(..) => "line" }, "with" => d.berth.bearer().unwrap_or(0) as i64, "where" => st.berth_words(id).as_str(),
    };
    out.set("pressed", d.block().map_or("", |b| b.how.word()));
    out.set("may", st.may_touch(PLAYER, id).err().unwrap_or_default().as_str());
    out.set("near", st.near_enough(PLAYER, id).err().unwrap_or_default().as_str());
    out.set("bids", &bids);
    out.set("spare", &spare);
    out.set("wears", wears);
    out.set("wear", &wear);
    out.set("health", d.health());
    out.set("ails", &bloom_core::life::spark::ails(p, false).iter().map(GString::from).collect::<PackedStringArray>());
    out.set("strange", odd.strange);
    out.set("worth", d.worth());
    out.set("new", m.price);
    out.set("jobs", &m.jobs.iter().map(|j| GString::from(j.title())).collect::<PackedStringArray>());
    // (hours, if it goes on as people do who are neither idle nor at work)
    out.set("lasts", d.charge / d.draw(Goal::Stroll).max(1e-6));
    out.set("mass", d.mass());
    out.set("tall", d.tall());
    out.set("away", d.away);
    out.set("today", s.so_far_today(id).as_str());
    out.set("follows", p.follows == PLAYER);
    out.set("collared", st.leash(id).is_some());
    out.set("in_sight", st.get(id).is_some());
    out.set("person", share(1.0));
    out.set("bars", &[("speed", d.able().speed), ("lift", d.able().lift), ("deft", d.able().deft), ("hit", d.able().hit), ("sight", d.able().sight), ("hearing", d.able().hearing)].into_iter().fold(VarDictionary::new(), |mut v, (k, x)| { v.set(k, if x <= 0.0 { 0.0 } else { share(x) }); v }));
    out.set("trust", t.map_or(0.0, |t| t.trust));
    out.set("like", t.map_or(0.0, |t| t.like));
    out.set("fear", t.map_or(0.0, |t| t.fear));
    let house = dealers(st);
    if let Some((l, _)) = &house {
        out.set("offer", st.bid_for(PLAYER, id, *l).unwrap_or(-1.0));
        out.set("offer_not", st.bid_for(PLAYER, id, *l).err().unwrap_or_default().as_str());
    }
    out.set("house", &house.map_or_else(VarDictionary::new, |h| h.1));
    Some(out)
}

/// The house that deals in androids one is standing in, if one is standing in one.
fn dealers(st: &Stage) -> Option<(Place, VarDictionary)> {
    let at = st.you.pos;
    let l = st.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32)?;
    house(st, l).filter(|_| { let a = st.soc.arch(l); machina::makes(a) || machina::unmakes(a) }).map(|d| (l, d))
}
pub(crate) fn house(st: &Stage, l: Place) -> Option<VarDictionary> {
    st.soc.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
    let (a, f) = (st.soc.arch(l), st.soc.lots.get(&l));
    let who = f.map_or(0, |f| f.owner);
    Some(vdict! { "lot" => Vector2i::new(l.0 as i32, l.1 as i32), "name" => f.map_or("The house", |f| f.name.as_str()), "makes" => machina::makes(a), "unmakes" => machina::unmakes(a), "till" => f.map_or(0.0, |f| f.coins), "keeper" => if who > PLAYER && (who as usize) < st.soc.people.len() { st.soc.p(who).name() } else { String::new() }.as_str(), "open" => f.is_none_or(|f| f.is_open(st.soc.clock.hour())) })
}

/// What one has left at a bench, and how that is getting on: `id label left done begun by whom`, and `new`, for somebody who is only being
/// made. (`done` is how much of the work is behind them, 0..1, and `by` who has it in hand.)
fn tickets(st: &Stage, l: Place) -> VarArray {
    st.tickets(PLAYER, l)
        .into_iter()
        .map(|t| {
            let j = st.soc.works.jobs.iter().find(|j| j.id == t.id);
            vdict! { "id" => t.id as i64, "label" => t.label.as_str(), "left" => t.left, "done" => j.map_or(0.0, |j| 1.0 - (j.left / j.hours.max(0.01)).clamp(0.0, 1.0)), "begun" => t.begun, "by" => j.filter(|j| j.hands != 0).map_or(String::new(), |j| st.soc.p(j.hands).name()).as_str(), "whom" => t.whom as i64, "new" => j.is_some_and(|j| matches!(j.what, Held::New(..))) }.to_variant()
        })
        .collect()
}
fn which(id: i64, seat: &GString, slot: i64) -> Option<Which> {
    if id > 0 { Some(Which::Fitted(id as Id, Seat::by_name(&seat.to_string())?)) } else { (slot >= 0).then_some(Which::Slot(slot as usize)) }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ---- one of them

    /// All there is to know of an android, or nothing if that is not one.
    #[func]
    fn droid(&self, id: i64) -> VarDictionary {
        self.stage(|st| dossier(st, id.max(0) as Id)).flatten().unwrap_or_default()
    }
    /// A part out of the bag goes on at that place; out of its own, if it has one there (`own`). Nothing, or why not.
    #[func]
    fn droid_fit(&self, id: i64, at: GString, slot: i64, own: bool) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            let at = Seat::by_name(&at.to_string()).ok_or("There is no such place on it.")?;
            st.near_enough(PLAYER, id)?;
            st.fit_part(if own { id } else { PLAYER }, id, at, slot.max(0) as usize)
        }))
    }
    /// And comes off, into that place in the bag or whichever is free.
    #[func]
    fn droid_strip(&self, id: i64, at: GString, slot: i64, own: bool) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            let at = Seat::by_name(&at.to_string()).ok_or("There is no such place on it.")?;
            st.near_enough(PLAYER, id)?;
            st.strip_part(if own { id } else { PLAYER }, id, at, usize::try_from(slot).ok())
        }))
    }
    /// Across, from one socket to the other.
    #[func]
    fn droid_shift(&self, id: i64, from: GString, to: GString) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            let (a, b) = (Seat::by_name(&from.to_string()), Seat::by_name(&to.to_string()));
            let (Some(a), Some(b)) = (a, b) else { return Err("There is no such place on it.".into()) };
            st.near_enough(PLAYER, id)?;
            st.shift_part(PLAYER, id, a, b)
        }))
    }
    #[func]
    fn droid_switch(&self, id: i64, on: bool) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            st.near_enough(PLAYER, id)?;
            st.throw_switch(PLAYER, id, on)
        }))
    }
    /// A power cell out of the bag.
    #[func]
    fn droid_cell(&self, id: i64) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            st.near_enough(PLAYER, id)?;
            st.put_cell(PLAYER, id)
        }))
    }
    /// It is told to `follow`, `wait`, go `home`, or `work` here.
    #[func]
    fn droid_bid(&self, id: i64, what: GString) -> GString {
        let Some(b) = Bid::by_name(&what.to_string()) else { return "It does not know what that means.".into() };
        said(self.stage(|st| st.bid(PLAYER, id as Id, b)))
    }
    /// It is sent out: for something to eat (`food`), to a socket (`fill`), with a word for somebody (`say`), or to see somebody home who is still
    /// out (`fetch`). `to` is whoever that is. Or, beside a front door, it is to say that there is nobody in (`notin`).
    #[func]
    fn droid_send(&self, id: i64, what: GString, to: i64, words: GString) -> GString {
        let Some(o) = errand(&what.to_string(), to.max(0) as Id) else { return "It does not know what that means.".into() };
        said(self.stage(|st| {
            if to.max(0) as usize >= st.soc.people.len() {
                return Err("There is nobody called that.".into());
            }
            st.gives_word(PLAYER, id as Id, o, words.to_string().trim())
        }))
    }
    /// Whom it could be sent to: those one knows in that town, whom one knows best first; and why it could not go there with a word (`say`),
    /// or to see them home (`fetch`).
    #[func]
    fn droid_errands(&self, id: i64) -> VarArray {
        let id = id as Id;
        self.stage(|st| {
            let s = &st.soc;
            if id <= PLAYER || id as usize >= s.people.len() {
                return VarArray::new();
            }
            let town = s.p(id).town;
            let mut v: Vec<(f32, Id)> = s.p(PLAYER).ties.iter().filter(|t| t.who > PLAYER && t.who != id && (t.who as usize) < s.people.len()).filter(|t| { let q = s.p(t.who); q.alive() && q.town == town && q.droid.as_ref().is_none_or(|d| d.on) }).map(|t| (t.known + 0.3 * t.like.abs(), t.who)).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let no = |o: &str, w: Id| errand(o, w).and_then(|o| st.could_do(PLAYER, id, o).err()).unwrap_or_default();
            v.into_iter().take(14).map(|(_, w)| vdict! { "id" => w as i64, "name" => s.p(w).name().as_str(), "say" => no("say", w).as_str(), "fetch" => no("fetch", w).as_str() }.to_variant()).collect()
        }).unwrap_or_default()
    }
    /// It stands still to be looked over, or need not any longer.
    #[func]
    fn droid_attend(&self, id: i64, on: bool) {
        self.stage(|st| if id > 1 && (id as usize) < st.soc.people.len() { st.attend_to(PLAYER, id as Id, on) });
    }
    #[func]
    fn droid_name(&self, id: i64, name: GString) -> GString {
        said(self.stage(|st| st.call_it(PLAYER, id as Id, &name.to_string())))
    }
    /// The papers are torn up.
    #[func]
    fn droid_free(&self, id: i64) -> GString {
        said(self.stage(|st| st.tear_papers(PLAYER, id as Id)))
    }
    /// Sold to the house one is standing in: `coins`, or why not (`word`).
    #[func]
    fn droid_sell(&self, id: i64) -> VarDictionary {
        let r = self.stage(|st| {
            let Some((l, _)) = dealers(st) else { return Err("Nobody here deals in androids. An android factory does, or a yard.".into()) };
            st.near_enough(PLAYER, id as Id)?;
            st.sell_off(PLAYER, id as Id, l)
        });
        paid(r)
    }
    /// Taken up in both hands: a head, or a head on a trunk; off the ground, out of whatever it is in, or out of the bag.
    #[func]
    fn droid_lift(&self, id: i64) -> GString {
        let id = id as Id;
        said(self.stage(|st| {
            st.near_enough(PLAYER, id)?;
            st.lift(PLAYER, id)
        }))
    }
    /// Put down a step ahead, where there is ground, or something to put it on, facing one.
    #[func]
    fn droid_down(&self, id: i64) -> GString {
        let ahead = Vec3::new(-self.play.yaw.sin(), 0.0, -self.play.yaw.cos());
        let from = self.play.eye;
        // (as far as the wall, and no further; then down onto whatever is there)
        let near = conv::g3(self.within(from, ahead, 0.95));
        let at = conv::g3(self.within(near, Vec3::NEG_Y, 2.6));
        let yaw = self.play.yaw + std::f32::consts::PI;
        said(self.stage(|st| st.set_down(PLAYER, id as Id, at, yaw)))
    }
    /// Into the bag, where it is dark.
    #[func]
    fn droid_stow(&mut self, id: i64) -> GString {
        said(self.put_away(id as Id))
    }
    /// Those one has the papers for who are somewhere else just now: at home, at work, or left standing. As `party` tells of those who walk
    /// along, and `elsewhere`; the emptiest first, for somebody will have to see to that.
    #[func]
    fn droids_mine(&self) -> VarArray {
        self.stage(|st| {
            let mut v: Vec<(f32, Id)> = st.soc.people.iter().skip(2).filter(|p| p.alive() && p.follows != PLAYER).filter_map(|p| p.droid.as_ref().filter(|d| d.owner == PLAYER).map(|d| (d.charge, p.id))).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            v.into_iter()
                .map(|(_, id)| {
                    let p = st.soc.p(id);
                    let mut d = vdict! { "id" => id as i64, "name" => p.name().as_str(), "role" => p.role.title(), "like" => p.tie(PLAYER).map_or(0.0, |t| t.like), "status" => st.soc.status(id).as_str(), "near" => st.get(id).is_some(), "elsewhere" => true };
                    let berth = st.berth_words(id);
                    // (in a town one is not in oneself, that is what one would like to know of it first)
                    let far = if st.get(id).is_some() { String::new() } else { format!("in {}", st.soc.land.history.places[p.town as usize].name) };
                    d.set("where", if berth.is_empty() { far } else { berth }.as_str());
                    d.set("follow", st.would_bid(PLAYER, id, Bid::Follow).err().unwrap_or_default().as_str());
                    about(p, &mut d);
                    d.to_variant()
                })
                .collect()
        })
        .unwrap_or_default()
    }
    /// Whom one has in one's hands, and in one's bag: their numbers, the one in the hands first (nought, if there is none).
    #[func]
    fn droids_carried(&self) -> PackedInt64Array {
        self.stage(|st| {
            let held = st.in_hand(PLAYER).unwrap_or(0);
            let v: Vec<i64> = std::iter::once(held).chain(st.soc.p(PLAYER).bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|i| *i != 0 && *i != held)).map(|i| i as i64).collect();
            PackedInt64Array::from(v)
        })
        .unwrap_or_default()
    }
    /// Where its six places are in the world just now, head first, as one sees them: for a line to be drawn to each. Nothing, if
    /// it cannot be seen.
    #[func]
    fn droid_joints(&self, id: i64) -> PackedVector3Array {
        let Some(c) = &self.cast else { return PackedVector3Array::new() };
        let v: Vec<Vector3> = [B::Head, B::Chest, B::UArmL, B::UArmR, B::ThighL, B::ThighR].into_iter().filter_map(|b| c.bone(id as Id, b)).map(|m| conv::v3(m.translation.into())).collect();
        if v.len() == 6 { PackedVector3Array::from(v) } else { PackedVector3Array::new() }
    }

    /// The room it takes up in the world as it stands, sits or lies there now, arms, treads and all: for a camera to stand back from. Nothing,
    /// if it cannot be seen. (`tall` is how far its crown is from the ground, as `droid` has it: whatever is on top of that is hair, or an aerial.)
    #[func]
    fn droid_room(&self, id: i64, tall: f32) -> Aabb {
        let id = id.max(0) as Id;
        let Some(c) = &self.cast else { return Aabb::default() };
        let head = c.corners(id);
        // (of only a head there are the eight corners it lies on)
        let room = match &head { Some(v) => Some(v.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)))), None => c.extent(id) };
        let Some((lo, hi)) = room else { return Aabb::default() };
        // and there is a good deal of hair on some of them, which nobody bumps into and everybody sees
        let over = c.top(id).map_or(0.0, |top| (top - tall).clamp(0.0, 0.7));
        let wide = Vec3::new(1.0, 0.0, 1.0) * if head.is_some() { 0.10 + 0.5 * over } else { 0.0 };
        Aabb::new(conv::v3(lo - wide), conv::v3(hi - lo + 2.0 * wide + Vec3::Y * over))
    }

    // ---- one part

    /// All there is to say of a part the interface has been shown (`card` says what is in it). Nothing, while the books are being
    /// written in: they say whose it was, and one may ask again.
    #[func]
    fn part_card(&self, no: i64) -> VarDictionary {
        let Some(l) = seen(no) else { return VarDictionary::new() };
        let who = if l.limb.soul != 0 { l.limb.soul } else { l.limb.first };
        let st = self.sim.as_ref().map(|s| s.stage.try_lock());
        if matches!(st, Some(None)) {
            return VarDictionary::new();
        }
        let whose = st.flatten().and_then(|st| {
            let q = st.soc.people.get(who as usize).filter(|_| who != 0)?;
            Some(match (l.limb.soul != 0, q.alive()) { (true, _) => format!("It is {}.", q.name()), (_, true) => format!("It was {}'s, when it was new.", q.name()), _ => format!("It was {}'s. There is nobody of that name any more.", q.name()) })
        });
        card(&l, whose, false)
    }
    /// Its picture, or nothing while it is being drawn.
    #[func]
    fn part_picture(&self, no: i64, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
        picture(&seen(no)?, w, h)
    }
    /// The same part as it would be: at another grade (below nought, as it is), and in another coat (below nought, the same).
    #[func]
    fn part_as(&self, no: i64, grade: i64, coat: i64) -> VarDictionary {
        let Some(mut l) = seen(no) else { return VarDictionary::new() };
        if grade >= 0 {
            l.limb.mend(grade.min(5) as u8);
            l.limb.mended = l.limb.mended.saturating_sub(1);
        }
        if coat >= 0 {
            l.limb.coat = (coat as usize).min(book::SPRAYS.len()) as u8;
        }
        part_dict(l)
    }
    /// The colours a works has on the shelf: `name hue`. The first is the one after "as it came".
    #[func]
    fn sprays(&self) -> VarArray {
        book::SPRAYS.iter().map(|(n, c)| vdict! { "name" => *n, "hue" => hue(*c) }.to_variant()).collect()
    }

    // ---- a machine at a works

    /// Everything it finds when one steps up to it: `part` as a slot would show it, `whose`, where it is (`id` and `seat` if it
    /// is on somebody, or `slot`), and what each grade it could be brought to would cost, `mend`.
    #[func]
    fn works_finds(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let bench = st.soc.bench_of(l);
            let v: VarArray = st
                .bench_parts(PLAYER, l)
                .into_iter()
                .map(|o| {
                    let mend: VarArray = bench.map_or(vec![], |b| b.comes_to(&o.limb)).into_iter().map(|(g, b)| vdict! { "to" => g as i64, "coins" => b.coins, "hours" => b.hours }.to_variant()).collect();
                    let (id, seat, slot) = match o.which { Which::Slot(i) => (0, String::new(), i as i64), Which::Fitted(id, s) => (id as i64, seat_name(s), -1) };
                    let mut part = part_dict(Lump::from(o.limb));
                    if !o.there {
                        // (there is none. This is what would have to be made)
                        part.set("grade_name", "not there");
                        part.set("plain", format!("new {}", o.limb.plain()).as_str());
                    }
                    vdict! { "part" => &part, "there" => o.there, "whose" => o.whose.as_str(), "id" => id, "seat" => seat.as_str(), "slot" => slot, "mend" => &mend }.to_variant()
                })
                .collect();
            let mut d = house(st, l).unwrap_or_default();
            d.set("parts", &v);
            d.set("tickets", &tickets(st, l));
            // as good as they can make it here; nought, and there is nobody who could
            d.set("best", bench.map_or(0, |b| b.best as i64));
            d.set("rough", bench.is_some_and(|b| b.rough));
            d.set("busy", st.at_the_bench(l) as i64);
            d.set("coins", st.soc.p(PLAYER).coins);
            d
        })
        .unwrap_or_default()
    }
    /// Whatever is ready is handed over the counter: how many things that was.
    #[func]
    fn works_call(&self, lot: Vector2i) -> i64 {
        self.stage(|st| st.call_for(PLAYER, lot_of(lot)) as i64).unwrap_or(0)
    }
    /// One would like something back that nobody has begun with, and the money with it: `coins`, or why not (`word`).
    #[func]
    fn works_back(&self, lot: Vector2i, ticket: i64) -> VarDictionary {
        paid(self.stage(|st| st.take_back(PLAYER, lot_of(lot), ticket.max(0) as u32)))
    }
    /// Left there to be made as good as that: `coins` and `hours`, or why not (`word`).
    #[func]
    fn works_mend(&self, lot: Vector2i, id: i64, seat: GString, slot: i64, to: i64) -> VarDictionary {
        let Some(w) = which(id, &seat, slot) else { return paid(Some(Err("It is not there any more.".into()))) };
        billed(self.stage(|st| st.mend_part(PLAYER, lot_of(lot), w, to.clamp(1, 5) as u8)))
    }
    /// Another colour; nought is the one it came in.
    #[func]
    fn works_spray(&self, lot: Vector2i, id: i64, seat: GString, slot: i64, coat: i64) -> VarDictionary {
        let Some(w) = which(id, &seat, slot) else { return paid(Some(Err("It is not there any more.".into()))) };
        billed(self.stage(|st| st.respray(PLAYER, lot_of(lot), w, coat.max(0) as u8)))
    }

    /// The plate at the back of its neck is opened there and what is behind it turned, `tight`er or looser: `coins`, or why not (`word`). With
    /// `ask` nothing is done: that is what it would cost, and whether it can be done at all.
    #[func]
    fn works_turn(&self, lot: Vector2i, id: i64, tight: bool, ask: bool) -> VarDictionary {
        let (l, id) = (lot_of(lot), id.max(0) as Id);
        paid(self.stage(|st| {
            if id as usize >= st.soc.people.len() {
                return Err("There is nobody by that number.".into());
            }
            if ask { st.a_turn(PLAYER, id, l, tight) } else { st.have_it_turned(PLAYER, id, l, tight) }
        }))
    }

    // ---- a showroom

    /// Who stands there with a ticket on, and what can be made to order: `name words price grades`, and `id`, or `class model`.
    #[func]
    fn showroom(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let v: VarArray = st
                .for_sale(l)
                .into_iter()
                .map(|o| {
                    let grades: PackedInt64Array = o.grades.map(|g| g.map_or(-1, |g| g as i64)).to_vec().into();
                    let mut d = vdict! { "name" => o.name.as_str(), "words" => o.words.as_str(), "price" => o.price, "grades" => &grades };
                    let (c, m) = match o.what {
                        Wanted::Standing(id) => {
                            d.set("id", id as i64);
                            let q = st.soc.p(id).droid.as_deref();
                            d.set("body", q.map_or(String::new(), |q| q.describe()).as_str());
                            d.set("on", q.is_some_and(|q| q.on));
                            q.map_or((Class::Basic, 0), |q| (q.class(), q.head.model))
                        }
                        Wanted::Order { class, model, .. } => {
                            d.set("hours", put_together(o.price));
                            (class, model)
                        }
                    };
                    d.set("class", c.name());
                    d.set("class_of", key_of(c));
                    d.set("model", m as i64);
                    d.set("model_name", book::model(c, m).name);
                    d.set("maker", book::model(c, m).maker);
                    if let book::Art::Nan(a) = book::model(c, m).art {
                        // (each line of them goes about in a colour of its own)
                        d.set("dress", format!("{:06x}", a.dress).as_str());
                    }
                    d.set("does", &model_does(c, m));
                    d.to_variant()
                })
                .collect();
            let mut d = house(st, l).unwrap_or_default();
            d.set("offers", &v);
            d.set("tickets", &tickets(st, l));
            d.set("busy", st.at_the_bench(l) as i64);
            d.set("coins", st.soc.p(PLAYER).coins);
            d
        })
        .unwrap_or_default()
    }
    /// One that stands there (`id`), or one that has to be made (`class model coat`): `id` of whoever that is now, or `word`.
    #[func]
    fn showroom_buy(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let n = |k: &str| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let class = o.get("class_of").and_then(|v| v.try_to::<GString>().ok()).and_then(|c| Class::by_name(&c.to_string())).unwrap_or(Class::Basic);
        let what = if n("id") > 0 { Wanted::Standing(n("id") as Id) } else { Wanted::Order { class, model: n("model").clamp(0, 255) as u8, coat: n("coat").clamp(0, 255) as u8 } };
        match self.stage(|st| st.buy_droid(PLAYER, lot_of(lot), what)) {
            Some(Ok(id)) => vdict! { "word" => "", "id" => id as i64 },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "id" => 0 },
            None => VarDictionary::new(),
        }
    }

    // ---- a yard

    /// What there is in the heaps and on the shelves, with what is asked for it, and what they would give for what one has in
    /// the bag: `parts` and `heads`, `pays`, `yours`.
    #[func]
    fn yard(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let y = st.yard_of(l);
            let parts: VarArray = y.parts.iter().enumerate().map(|(i, (x, price))| { let mut d = part_dict(*x); d.set("price", *price); d.set("at", i as i64); d.to_variant() }).collect();
            // (a face, a name, and what they have to say for themselves)
            let one = |id: Id, price: f32| {
                let p = st.soc.p(id);
                let d = p.droid.as_deref()?;
                let mut q = head_dict(d);
                q.set("id", id as i64);
                q.set("price", price);
                q.set("called", p.name().as_str());
                q.set("given", p.given.as_str());
                q.set("say", st.speaks_of_itself(id).as_str());
                q.set("body", d.describe().as_str());
                q.set("on", d.on);
                q.set("charge", d.charge);
                q.set("sort", d.class().name());
                Some(q.to_variant())
            };
            let heads: VarArray = y.heads.iter().filter_map(|(id, price)| one(*id, *price)).collect();
            let yours: VarArray = y.mine.iter().filter_map(|(i, price)| { let l = st.soc.p(PLAYER).bag.slots.get(*i)?.as_ref()?.lump.as_deref()?; let mut d = part_dict(*l); d.set("price", *price); d.set("at", *i as i64); Some(d.to_variant()) }).collect();
            // whoever is with one, and could be taken to pieces here
            let near: Vec<Id> = st.live.iter().flatten().filter(|a| (a.pos - st.you.pos).length() < WITH_ONE).map(|a| a.id).filter(|i| st.soc.p(*i).droid.as_ref().is_some_and(|d| d.owner == PLAYER)).collect();
            let held = st.soc.p(PLAYER).bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|i| *i != 0);
            let mut who: Vec<Id> = near.into_iter().chain(held).collect();
            who.sort_unstable();
            who.dedup();
            let with: VarArray = who.into_iter().filter_map(|id| one(id, st.soc.p(id).droid.as_deref()?.all().map(|(_, x)| st.soc.gives_for(l, &Lump::from(Limb { soul: 0, ..*x }))).sum())).collect();
            let wants: PackedStringArray = st.wanted_here(l).iter().map(GString::from).collect::<Vec<_>>().into();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! { "parts" => &parts, "heads" => &heads, "pays" => y.pays, "yours" => &yours, "with" => &with, "wants" => &wants, "coins" => st.soc.p(PLAYER).coins }, true);
            d
        })
        .unwrap_or_default()
    }
    #[func]
    fn yard_take(&self, lot: Vector2i, i: i64) -> GString {
        said(self.stage(|st| st.take_from_yard(PLAYER, lot_of(lot), i.max(0) as usize)))
    }
    /// A part out of the bag, over the counter: `coins`, or `word`.
    #[func]
    fn yard_sell(&self, lot: Vector2i, slot: i64) -> VarDictionary {
        paid(self.stage(|st| st.scrap_part(PLAYER, lot_of(lot), slot.max(0) as usize)))
    }
    /// Whoever that is goes onto the belt. That is the end of them. `coins`, or `word`.
    #[func]
    fn yard_belt(&self, lot: Vector2i, id: i64) -> VarDictionary {
        paid(self.stage(|st| {
            st.near_enough(PLAYER, id as Id)?;
            st.scrap_droid(PLAYER, lot_of(lot), id as Id)
        }))
    }

    // ---- the overseer's bench, and what the drill sets down

    /// Every model there is, class by class: `key name`, and `models`, each `name maker price words`.
    #[func]
    fn droid_book(&self) -> VarArray {
        Class::ALL
            .into_iter()
            .map(|c| {
                let v: VarArray = book::models(c).iter().map(|m| vdict! { "name" => m.name, "maker" => m.maker, "price" => m.price, "words" => m.blurb, "legs" => m.gear.legs(), "arms" => m.arms }.to_variant()).collect();
                vdict! { "key" => key_of(c), "name" => c.name(), "models" => &v }.to_variant()
            })
            .collect()
    }
    /// One set down: `class model grade coat lose worn mine off charge role`. `lose` is a list of places with nothing in them
    /// (`torso`, for only a head), and `worn` more than nought for what so many years would have done to it. Its number.
    #[func]
    fn droid_make(&self, o: VarDictionary, at: Vector3) -> i64 {
        let at = conv::g3(at);
        let n = |k: &str, e: f64| o.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64)).or_else(|| v.try_to::<bool>().ok().map(|b| b as u8 as f64))).unwrap_or(e);
        let w = |k: &str| o.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
        let class = Class::by_name(&w("class")).unwrap_or(Class::Basic);
        let here = self.land.as_ref().and_then(|l| l.town_at(at.x as i32, at.z as i32)).map_or(0, |t| t.place);
        let role = bloom_core::life::garden::roles().into_iter().find(|r| r.0 == w("role")).map_or(Role::None, |r| r.1);
        self.stage(|st| {
            let culture = st.soc.land.towns.get(here as usize).map_or(2, |t| t.culture);
            let model = n("model", -1.0);
            let mut q = Draft { model: (model >= 0.0).then_some(model as u8), ..Draft::new(class, role, here, culture) };
            if n("worn", 0.0) > 0.0 {
                (q.years, q.means) = (n("worn", 0.0) as f32, 1.2);
            }
            let id = st.soc.make_android(&q, at.into());
            if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() {
                let grade = n("grade", -1.0);
                for s in Seat::ALL {
                    if let Some(l) = d.limb_mut(s) {
                        if grade >= 0.0 {
                            l.grade = (grade as u8).clamp(if s == Seat::Head { 1 } else { 0 }, 5);
                            l.wear = 0;
                        }
                        l.coat = (n("coat", 0.0) as usize).min(book::SPRAYS.len()) as u8;
                    }
                }
                for s in w("lose").split(',').filter_map(Seat::by_name) {
                    d.take(s);
                }
                d.charge = n("charge", d.charge as f64).clamp(0.0, 1.0) as f32;
                d.on = n("off", 0.0) < 0.5;
            }
            st.refit(id);
            st.put_here(id, at);
            if n("mine", 0.0) > 0.5 {
                st.soc.give_android(id, PLAYER);
                st.refit(id);
            }
            if n("price", 0.0) > 0.0 {
                if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() {
                    d.price = Some(n("price", 0.0) as f32);
                }
                st.refit(id);
            }
            id as i64
        })
        .unwrap_or(0)
    }
    /// Something about one of them is otherwise from now on, whoever's it is: `grade:left_arm`, `off:left_arm` (it goes into the
    /// overseer's bag), `coat:all`, `charge`, `on`, `dread`, `govern`, `mine`, `new`.
    #[func]
    fn droid_tweak(&self, id: i64, what: GString, v: f64) -> GString {
        let (id, w) = (id as Id, what.to_string());
        let (k, seat) = w.split_once(':').map_or((w.as_str(), None), |(a, b)| (a, Some(b.to_string())));
        said(self.stage(|st| {
            let now = st.soc.clock.t;
            if st.soc.people.get(id as usize).is_none_or(|p| p.droid.is_none() || !p.alive()) {
                return Err("That is nobody who was made.".into());
            }
            let seats: Vec<Seat> = match &seat { Some(s) if s == "all" => Seat::ALL.to_vec(), Some(s) => Seat::by_name(s).into_iter().collect(), None => vec![] };
            match k {
                "new" => st.make_good(id),
                "mine" => {
                    if v > 0.5 { st.soc.give_android(id, PLAYER) } else { st.soc.free_android(id, 0) }
                }
                "on" => st.soc.switch_android(id, v > 0.5, 0),
                "off" => {
                    let s = *seats.first().ok_or("There is no such place on it.")?;
                    let l = st.soc.p_mut(id).droid.as_deref_mut().and_then(|d| d.take(s)).ok_or("There is nothing there.")?;
                    if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() {
                        d.remember(Past { when: now, what: Change::Lost, seat: Some(s), limb: Some(l.limb), by: 0 });
                    }
                    st.give(Stack::part(l));
                }
                _ => {
                    let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() else { return Err("That is nobody who was made.".into()) };
                    match k {
                        "grade" => for s in &seats { if let Some(l) = d.limb_mut(*s) { (l.grade, l.wear) = ((v.max(0.0) as u8).clamp(if *s == Seat::Head { 1 } else { 0 }, 5), 0) } },
                        "coat" => for s in &seats { if let Some(l) = d.limb_mut(*s) { l.coat = (v.max(0.0) as usize).min(book::SPRAYS.len()) as u8 } },
                        "charge" => {
                            d.charge = v.clamp(0.0, 1.0) as f32;
                            d.on = d.on && d.charge > 0.0;
                        }
                        "dread" => d.dread = v.clamp(0.0, 1.0) as f32,
                        "govern" => d.govern = v.clamp(0.0, 1.0) as f32,
                        _ => return Err("Nobody knows what that would be.".into()),
                    }
                }
            }
            st.refit(id);
            Ok(())
        }))
    }
    /// One part by itself, as a slot would show it: `class model seat grade coat seed`.
    #[func]
    fn part_new(&self, o: VarDictionary) -> VarDictionary {
        let n = |k: &str, e: i64| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(e);
        let w = |k: &str| o.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
        let (class, seat) = (Class::by_name(&w("class")).unwrap_or(Class::Basic), Seat::by_name(&w("seat")).unwrap_or(Seat::ArmR));
        let mut r = Rng::new(n("seed", 1) as u64);
        let mut l = Limb::new(class, n("model", 0).clamp(0, 255) as u8, seat, r.next_u64() as u32);
        (l.grade, l.coat) = (n("grade", 5).clamp(0, 5) as u8, n("coat", 0).clamp(0, book::SPRAYS.len() as i64) as u8);
        part_dict(Lump::from(l))
    }
    /// Into the player's bag, or at their feet if there is no room.
    #[func]
    fn part_gain(&self, no: i64) {
        let Some(l) = seen(no).filter(|l| l.limb.soul == 0) else { return };
        self.stage(|st| st.give(Stack::part(l)));
    }
    #[func]
    fn part_lay(&self, no: i64, at: Vector3) {
        let Some(l) = seen(no).filter(|l| l.limb.soul == 0) else { return };
        self.stage(|st| st.drop_at(Stack::part(l), conv::g3(at) + Vec3::Y * 0.05, Vec3::ZERO));
    }
}

/// What a whole new one of a model can do, as `does` tells it of a part.
fn model_does(c: Class, m: u8) -> VarArray {
    let k = book::model(c, m).can;
    [("speed", "Pace", k.speed), ("lift", "Lifts", k.lift), ("deft", "Fine work", k.deft), ("hit", "A blow", k.hit), ("sight", "Sight", k.sight), ("hearing", "Hearing", k.hearing)]
        .into_iter()
        .map(|(key, n, v)| vdict! { "k" => key, "name" => n, "v" => if v <= 0.0 { 0.0 } else { share(v) }, "text" => if v >= 1.95 { format!("{v:.1} x") } else { format!("{:.0}%", v * 100.0) }.as_str() }.to_variant())
        .collect()
}
pub(crate) fn paid(r: Option<Result<f32, String>>) -> VarDictionary {
    match r {
        Some(Ok(v)) => vdict! { "word" => "", "coins" => v },
        Some(Err(e)) => vdict! { "word" => e.as_str(), "coins" => 0.0 },
        None => vdict! { "word" => "There is no world to do that in.", "coins" => 0.0 },
    }
}
fn billed(r: Option<Result<bloom_core::life::works::Bill, String>>) -> VarDictionary {
    match r {
        Some(Ok(b)) => vdict! { "word" => "", "coins" => b.coins, "hours" => b.hours },
        Some(Err(e)) => vdict! { "word" => e.as_str(), "coins" => 0.0, "hours" => 0.0 },
        None => vdict! { "word" => "There is no world to do that in.", "coins" => 0.0, "hours" => 0.0 },
    }
}

impl BloomWorld {
    /// So far that way, or to whatever is in the way.
    fn within(&self, from: Vec3, dir: Vec3, most: f32) -> Vector3 {
        let Some(t) = &self.terrain else { return conv::v3(from + dir * most) };
        let store = t.bind().store.clone();
        let far = bloom_core::life::space::cast(&mut bloom_core::world::chunk::Reader::new(&store), from, dir, most, false).map_or(most, |h| (h.dist - 0.02).max(0.0));
        conv::v3(from + dir * far)
    }
}
