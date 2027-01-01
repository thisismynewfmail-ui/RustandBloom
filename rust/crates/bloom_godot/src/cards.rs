//! Weapons on the page: what a card says of one, its picture, what the screen has to know of the one in the hand,
//! and the gardener's bench.
//!
//! Whatever shows a weapon has had it through `stack_dict` a moment before, and that writes down which one it was
//! ([`note`]). So a card or a picture is asked for by that number alone: there is nobody's bag to look through and no
//! lock to wait for. Pictures are drawn on a thread of their own, whichever was asked for last before all others,
//! and handed over a few a frame; until one is there, there is a sign of what sort of thing it is.

use crate::conv;
use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_arms::dice::Dice;
use bloom_arms::piece::{GRADES, GRADE_HUE};
use bloom_arms::story::STORIES;
use bloom_arms::{Load, Maker, Weapon};
use bloom_core::anim::wield::Grasp;
use bloom_core::color::Canvas;
use bloom_core::life::hands::Aim;
use bloom_core::life::item::{self, *};
use bloom_core::life::person::{Id, Person, PLAYER};
use bloom_core::world::things;
use crossbeam_channel::{unbounded, Receiver, Sender, TryRecvError};
use glam::Vec3;
use godot::classes::{ArrayMesh, Engine, ImageTexture};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

pub fn hue(v: u32) -> Color {
    Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

// ------------------------------------------------------------------ which one was that?

/// Those that have been shown to somebody lately, by a number that is theirs alone, and those before them.
struct Shown {
    new: BTreeMap<u64, Piece>,
    old: BTreeMap<u64, Piece>,
}
static SHOWN: Mutex<Shown> = Mutex::new(Shown { new: BTreeMap::new(), old: BTreeMap::new() });
const MOST_SHOWN: usize = 3000;

/// Write a weapon down before it is shown: the number is what the interface asks about it by. Two with the same
/// number are the same in every way. (Nobody may lock the stage while holding this.)
pub fn note(p: &Piece) -> i64 {
    let mut h = FxHasher::default();
    p.hash(&mut h);
    // (never nought: that is one of a kind, and nobody in particular's)
    let k = h.finish() | 1;
    let mut s = SHOWN.lock();
    if !s.new.contains_key(&k) {
        if s.new.len() >= MOST_SHOWN {
            s.old = std::mem::take(&mut s.new);
        }
        s.new.insert(k, *p);
    }
    k as i64
}
pub fn seen(look: i64) -> Option<Piece> {
    let (mut s, k) = (SHOWN.lock(), look as u64);
    if let Some(p) = s.new.get(&k) {
        return Some(*p);
    }
    let p = *s.old.get(&k)?;
    s.new.insert(k, p);
    Some(p)
}

/// What a slot has to know of a weapon, over and above what it has to know of a loaf of bread.
pub fn tell(s: &Stack, d: &mut VarDictionary) {
    let Some(p) = s.arms().filter(|_| class_of(s.id).is_some()) else { return };
    let f = p.facts();
    d.set("look", note(&p));
    d.set("tone", hue(GRADE_HUE[p.grade.min(5) as usize]));
    d.set("sign", sort(p.class));
    d.set("weight", f.weight);
    d.set("load", s.data as i64);
    d.set("most", f.load as i64);
    d.set("info", format!("harm {:.0}, {}", f.damage * f.pellets as f32, if f.load > 0 { format!("{} in it", s.data) } else { format!("reach {:.1} m", f.reach) }).as_str());
    if let Some(t) = &s.text {
        // somebody has written on a ticket what they take it for. How good it is does not show from across a shop
        d.set("ticket", t.as_str());
        d.set("tone", hue(GRADE_HUE[1]));
        d.set("info", "second hand");
    }
}

/// What a handful of brass is for: which weapons take it, and what it goes into. Nothing, for whatever has nothing to do
/// with weapons.
pub fn good_for(id: u16) -> &'static str {
    static M: OnceLock<FxHashMap<u16, String>> = OnceLock::new();
    let and = |v: Vec<String>| match v.as_slice() { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) };
    M.get_or_init(|| {
        let ammo = Class::ALL.iter().map(|c| item::feed(*c)).filter(|i| *i != 0).collect::<std::collections::BTreeSet<_>>();
        let mut m = FxHashMap::default();
        for i in &ammo {
            m.insert(*i, format!("for {}", and(Class::ALL.iter().filter(|c| item::feed(**c) == *i).map(|c| c.plural().to_string()).collect())));
        }
        for i in BRASS_CASE..=GUN_OIL {
            let mut v: Vec<String> = vec![];
            for r in RECIPES.iter().filter(|r| r.take.iter().any(|t| t.0 == i)) {
                let n = many(r.make.0);
                if !v.contains(&n) && r.make.0 >= THING0 {
                    v.push(n);
                }
            }
            v.truncate(4);
            m.insert(i, if i == GUN_OIL { "keeps a weapon from wearing out: at a bench, or in your lap".into() } else if v.is_empty() { continue } else { format!("goes into {}", and(v)) });
        }
        m
    })
    .get(&id)
    .map_or("", |s| s.as_str())
}

// ------------------------------------------------------------------ pictures

/// Which picture: of what, how wide and how high.
type Ask = (u64, i32, i32);
/// How much is kept, in bytes of paint, and how many are hung in one frame (one that is larger than a slot counts as three).
const ROOM: usize = 24 << 20;
const A_FRAME: i8 = 12;

/// Who sits for it: a weapon, or whatever else takes a moment to draw (`plenty.rs`; with what a flower looks like).
enum Sitter {
    Arm(Piece),
    Thing(Box<Stack>, u32),
}
struct Easel {
    jobs: Sender<(Ask, Sitter)>,
    done: Receiver<(Ask, Canvas)>,
    asked: FxHashSet<Ask>,
    /// painted, and not hung yet
    dry: Vec<(Ask, Canvas)>,
    /// and the last frame in which anybody looked at it
    hung: FxHashMap<Ask, (Gd<ImageTexture>, u64)>,
    bytes: usize,
    frame: u64,
    left: i8,
}
impl Easel {
    fn new() -> Easel {
        let (jobs, rx) = unbounded::<(Ask, Sitter)>();
        let (tx, done) = unbounded();
        bloom_core::crew::run("engraver", move || {
            let mut pile: Vec<(Ask, Sitter)> = vec![];
            // (one is often wanted small and large, one after the other)
            let mut last: Vec<(u64, bloom_arms::Model)> = vec![];
            loop {
                if pile.is_empty() {
                    match rx.recv() { Ok(j) => pile.push(j), Err(_) => return }
                }
                loop {
                    match rx.try_recv() { Ok(j) => pile.push(j), Err(TryRecvError::Empty) => break, Err(_) => return }
                }
                let Some((ask, who)) = pile.pop() else { continue };
                let p = match who {
                    Sitter::Arm(p) => p,
                    Sitter::Thing(s, bloom) => {
                        if tx.send((ask, crate::plenty::draw(&s, bloom, ask.1))).is_err() {
                            return;
                        }
                        continue;
                    }
                };
                let k = last.iter().position(|m| m.0 == ask.0).unwrap_or_else(|| {
                    if last.len() > 5 {
                        last.remove(0);
                    }
                    last.push((ask.0, p.model()));
                    last.len() - 1
                });
                let (_, w, h) = ask;
                let m = &last[k].1;
                if tx.send((ask, things::drawn(m, w, h, &things::posed(p.class, w, h)))).is_err() {
                    return;
                }
            }
        });
        Easel { jobs, done, asked: Default::default(), dry: vec![], hung: Default::default(), bytes: 0, frame: 0, left: 0 }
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
            self.left -= if ask.1 * ask.2 > 160 * 160 { 3 } else { 1 };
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
    static EASEL: RefCell<Option<Easel>> = const { RefCell::new(None) };
}
/// Before the engine goes, everything that is its goes back.
pub fn give_back() {
    drop(EASEL.with(|r| r.borrow_mut().take()));
}
/// A picture of one, `w` by `h`: across the corner of a square, along anything wider. Nothing, for as long as it takes to
/// draw: ask again.
pub fn picture(p: &Piece, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
    hung((p.look_key(), w.clamp(16, 1400), h.clamp(16, 900)), || Sitter::Arm(*p))
}
/// The same of anything else, by a number that is its own, in a square.
pub fn likeness(key: u64, s: Stack, bloom: u32, px: i32) -> Option<Gd<ImageTexture>> {
    let px = px.clamp(16, 160);
    hung((key, px, px), || Sitter::Thing(Box::new(s), bloom))
}
fn hung(ask: Ask, who: impl FnOnce() -> Sitter) -> Option<Gd<ImageTexture>> {
    EASEL.with(|r| {
        let mut r = r.borrow_mut();
        let e = r.get_or_insert_with(Easel::new);
        e.turn();
        if let Some(q) = e.hung.get_mut(&ask) {
            q.1 = e.frame;
            return Some(q.0.clone());
        }
        if e.asked.insert(ask) {
            let _ = e.jobs.send((ask, who()));
        }
        None
    })
}
/// Slots come in a dozen sizes, and the one that is chosen swells: they share a few pictures.
pub fn icon(p: &Piece, px: i32) -> Option<Gd<ImageTexture>> {
    let s = (px.clamp(16, 256) + 15) / 16 * 16;
    picture(p, s, s)
}

// ------------------------------------------------------------------ the card

/// The pictogram for a kind of harm (`world/glyph.rs`), and the colour it is shown in when the weapon does not say.
fn sign(h: How) -> (&'static str, u32) {
    const PLAIN: u32 = 0xD3DAE2;
    match h {
        How::Blunt => ("fist", PLAIN), How::Edge => ("sword", PLAIN), How::Point => ("point", PLAIN), How::Shock => ("bolt", 0x9CD8FF), How::Gun => ("rounds", PLAIN), How::Bow => ("bow", PLAIN), How::Heavy => ("slug", PLAIN),
        How::Shot => ("shot", PLAIN), How::Club => ("club", PLAIN), How::Crush => ("crush", PLAIN), How::Whip => ("whip", PLAIN), How::Fire => ("fire", 0xFF8A30), How::Cold => ("snow", 0xB0F0FF), How::Acid => ("acid", 0xA8FF40),
        How::Plasma => ("plasma", 0x50F0F0), How::Beam => ("beam", 0xFF6A5A), How::Sonic => ("music", 0xD8C0FF), How::Force => ("force", 0xFFE090), How::Toxin => ("venom", 0xC8E040), How::Blast => ("blast", 0xFFC060),
    }
}
/// And for a sort of weapon, while there is no picture of it yet.
fn sort(c: Class) -> &'static str {
    match c {
        Class::Bow | Class::Crossbow => "bow",
        Class::Knife | Class::Cleaver | Class::Scalpel | Class::Sword | Class::Curved | Class::Great => "sword",
        Class::Spear | Class::Bill => "point",
        Class::Hatchet | Class::Mace | Class::Cudgel | Class::Board => "club",
        Class::Sledge => "crush",
        Class::Whip => "whip",
        Class::Baton | Class::Prod | Class::Stick => "bolt",
        _ => "gun",
    }
}
/// How far along a bar a number goes, when ten times as much is not ten times as long.
fn share(v: f32, low: f32, high: f32) -> f32 {
    ((v.max(low) / low).ln() / (high / low).ln()).clamp(0.03, 1.0)
}
/// More than one of whatever goes into it.
fn many(id: u16) -> String {
    let n = item::def(id).name;
    if n.contains(" and ") || matches!(id, WADDING | FLETCHING | GUNPOWDER | GUN_OIL | LEAD_SHOT | STAR_GLASS) { n.to_string() } else { format!("{n}s") }
}

/// Everything there is to read on the weapon itself.
///
/// `name` what it is called by those who know it; `about` whose work it is; `signs` what it hurts with, each `glyph word hue`; `stats` rows of `k name v text more`: `k` ties a
/// row to the same row of another weapon, `v` 0..1 is how long its bar is, `more` false where less is better; `lines` what
/// its maker and its quirks do for it, each a pictogram and some words; `words` what is said of it; `worn` how far gone it is.
fn card(p: &Piece) -> VarDictionary {
    let f = p.facts();
    let about = format!("{} {}, {}", GRADES[p.grade.min(5) as usize], p.class.name(), p.maker.of());
    let mut signs = VarArray::new();
    let (g, c) = sign(f.harm);
    let c = if f.extra.is_none() && p.load != Load::Plain { f.hue } else { c };
    signs.push(&vdict! { "glyph" => g, "word" => f.harm.name(), "hue" => hue(c) }.to_variant());
    if let Some((h, k)) = f.extra {
        signs.push(&vdict! { "glyph" => sign(h).0, "word" => format!("{} +{:.0}%", h.name(), k * 100.0).as_str(), "hue" => hue(f.hue) }.to_variant());
    }
    let flies = p.class.flies();
    let mut v = vec![
        ("harm", "Harm", share(f.damage * f.pellets as f32, 6.0, 220.0), if f.pellets > 1 { format!("{:.0} x {}", f.damage, f.pellets) } else { format!("{:.0}", f.damage) }, true),
        ("pace", if flies { "Rate" } else { "Quickness" }, share(1.0 / f.pace, 0.5, 20.0), format!("{:.1} /s", 1.0 / f.pace), true),
        ("reach", "Reach", share(f.reach, 1.0, 320.0), if f.reach < 9.5 { format!("{:.1} m", f.reach) } else { format!("{:.0} m", f.reach) }, true),
    ];
    if f.load > 0 {
        v.push(("load", "Holds", share(f.load as f32, 0.8, 250.0), f.load.to_string(), true));
    }
    if flies {
        v.push(("spread", "Scatter", share(f.spread, 0.04, 14.0), format!("{:.1}°", f.spread), false));
        v.push(("kick", "Kick", (f.kick / 1.4).clamp(0.03, 1.0), format!("{:.0}", f.kick * 100.0), false));
    }
    if f.reload > 0.0 && f.load > 0 {
        v.push(("reload", "Loading", share(f.reload, 0.6, 8.0), format!("{:.1} s", f.reload), false));
    }
    if flies {
        v.push(("noise", "Heard", share(f.noise, 2.0, 130.0), format!("{:.0} m", f.noise), false));
    }
    let stats: VarArray = v.iter().map(|(k, n, x, t, m)| vdict! { "k" => *k, "name" => *n, "v" => *x, "text" => t.as_str(), "more" => *m }.to_variant()).collect();
    let mut lines = VarArray::new();
    let mut say = |g: &str, s: &str| lines.push(&varray![g, s].to_variant());
    if let Some(f) = bloom_arms::finish::FINISHES.get(p.finish as usize) {
        say("brush", &format!("finish: {}", f.id));
    }
    // (what is said of their shots, their barrels and their jams is not said of a sword)
    if flies || !matches!(p.maker, Maker::Verrier | Maker::Wrackham | Maker::Gutter) {
        say("gear", p.maker.gift());
    }
    for q in p.quirk.iter().filter_map(|q| bloom_arms::quirk::at(*q)) {
        say("star", q.line);
    }
    if f.jam > 0.015 {
        say("warn", &format!("one in {:.0} does not go off", 1.0 / f.jam));
    }
    if p.tally > 0 {
        say("skull", &format!("{} cut into it", if p.tally == 1 { "one notch".to_string() } else { format!("{} notches", p.tally) }));
    }
    let worn = ["as new", "a little worn", "worn", "badly worn", "nearly finished"][(p.worn / 21).min(4) as usize];
    vdict! { "name" => f.name.as_str(), "about" => about.as_str(), "signs" => &signs, "stats" => &stats, "lines" => &lines, "words" => p.story().map_or(p.maker.line(), |s| s.line), "worn" => worn, "hue" => hue(f.hue), "tone" => hue(GRADE_HUE[p.grade.min(5) as usize]), "grade" => p.grade as i64, "sort" => sort(p.class) }
}

/// What somebody makes of a weapon that is in front of them. `me` is for the player, who is told it to their face.
fn made_of_it(p: &mut Person, w: &Weapon, now: f64, me: bool) -> (f32, Vec<(String, bool)>) {
    let know = p.know(w);
    let mut v: Vec<(String, bool)> = vec![];
    let who = if me { "You".to_string() } else { p.given.clone() };
    let (has, does) = if me { ("have", "do") } else { ("has", "does") };
    // (nobody needs telling that they can hold a stick)
    let plain = !w.piece.class.flies() && w.harm != How::Shock;
    if !p.sees_weapon(w) {
        v.push((format!("{who} would not take it for a weapon."), true));
    } else if know < 0.3 {
        v.push((format!("{who} {has} no idea how this works."), true));
    } else if !plain {
        v.push(match know {
            k if k < 0.55 => (format!("{who} would have to think which end is which."), true),
            k if k < 0.88 => (format!("{who} can manage one of these."), false),
            _ => (format!("{who} could {} it in the dark.", if w.load > 0 { "load" } else { "use" }), false),
        });
    }
    if w.brawn > p.muscle + 0.12 {
        v.push((format!("It wants somebody stronger than {}.", if me { "you" } else { &who }), true));
    }
    if p.flinches(w, now) > 0.2 {
        v.push((if me { "You know what one of these feels like.".into() } else { format!("{who} knows what one of these feels like, and would rather not.") }, true));
    } else if !me {
        let k = p.fancy(w, now);
        if k > 0.34 {
            v.push((format!("{who} would like to be seen with it."), false));
        } else if k < -0.42 {
            v.push((format!("{who} would not be seen dead with it, and {does} not hide it."), true));
        }
    }
    (know, v)
}
fn told(v: &[(String, bool)]) -> VarArray {
    v.iter().map(|(s, bad)| varray![s.as_str(), *bad].to_variant()).collect()
}

// ------------------------------------------------------------------ in the hand

/// Which sort of crosshair suits it.
fn cross(c: Class) -> &'static str {
    match c {
        Class::Shotgun | Class::Scatter => "ring",
        Class::Rifle | Class::Long | Class::Rail | Class::Crossbow | Class::Bow => "dot",
        Class::Baton | Class::Prod | Class::Stick | Class::Arc => "prod",
        Class::Flamer | Class::Emitter => "cone",
        Class::Thumper => "lob",
        c if c.flies() => "cross",
        _ => "hand",
    }
}
/// What the screen shows of the weapon in one's own hand (`hold` in the scripts), beside what the animator says of it.
pub fn in_hand(g: &Grasp, spare: u32, sight: f32, speed: f32, skill: f32, out: &mut VarDictionary) {
    let f = g.piece.facts();
    out.set("look", note(&g.piece));
    out.set("hue", hue(f.hue));
    out.set("cross", cross(g.piece.class));
    out.set("reach", f.reach);
    if f.load > 0 {
        out.set("most", f.load as i64);
        out.set("spare", spare as i64);
    }
    // how far what is being done with it has got: a magazine on its way in, a jam being cleared
    out.set("done", if g.of > 0.0 { (g.t / g.of).clamp(0.0, 1.0) } else { 0.0 });
    out.set("hot", g.piece.has(Trick::Heat) || g.heat > 0.12);
    // degrees to either side that a shot may go astray just now (as `Trigger::shoots` reckons it)
    out.set("astray", (f.spread * (1.5 - 0.9 * sight) + speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * sight) + g.heat * 2.2).max(0.0));
}

// ------------------------------------------------------------------ what the scripts ask

fn number(d: &VarDictionary, k: &str) -> usize {
    d.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0).max(0) as usize
}
/// One made as it was asked for: `class maker grade load`, each one more than its place in its list, and 0 for any; and
/// `worn`, 0 .. 100.
fn rolled(o: &VarDictionary, d: &mut Dice) -> Option<Piece> {
    let nth = |k: &str| number(o, k).checked_sub(1);
    let mut p = bloom_core::life::plenty::armed(
        nth("class").map(|i| Class::ALL[i.min(Class::ALL.len() - 1)]),
        nth("maker").map(|i| Maker::ALL[i.min(Maker::ALL.len() - 1)]),
        nth("grade").map(|i| i.min(5) as u8),
        nth("load").map(|i| Load::ALL[i.min(Load::ALL.len() - 1)]),
        d,
    )?;
    p.worn = number(o, "worn").min(100) as u8;
    Some(p)
}

#[godot_api(secondary)]
impl BloomWorld {
    /// What there is to say of a weapon the interface has been shown (`card` says what is in it); and, if the
    /// simulation has a moment, what the player makes of it: `know` 0..1, `mind` lines, each with whether it is bad news.
    #[func]
    fn arm_card(&self, look: i64) -> VarDictionary {
        let Some(p) = seen(look) else { return VarDictionary::new() };
        let mut d = card(&p);
        let f = p.facts();
        let feed = item::feed(p.class);
        if let Some(mut st) = self.sim.as_ref().and_then(|s| s.stage.try_lock()) {
            let now = st.soc.clock.t;
            let me = st.me();
            let (know, v) = made_of_it(me, &f, now, true);
            d.set("know", know);
            d.set("mind", &told(&v));
            if feed != 0 {
                let n = me.bag.count(feed);
                d.set("feed", format!("takes {}: you have {}", many(feed), if n == 0 { "none".to_string() } else { n.to_string() }).as_str());
            }
        }
        d
    }
    /// Its picture, or nothing while it is being drawn.
    #[func]
    fn arm_picture(&self, look: i64, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
        picture(&seen(look)?, w, h)
    }
    /// A small square one, for slots.
    #[func]
    fn arm_icon(&self, look: i64, px: i32) -> Option<Gd<ImageTexture>> {
        icon(&seen(look)?, px)
    }
    /// The thing itself, for wherever it lies: in metres, its grip at the origin. Nothing until the smith has finished it.
    #[func]
    fn arm_mesh(&self, look: i64) -> Option<Gd<ArrayMesh>> {
        crate::arms::look(&seen(look)?, false).map(|l| l.mesh)
    }
    /// What somebody makes of it, or would: `know` 0..1, and `mind` as on the card.
    #[func]
    fn arm_mind(&self, id: i64, look: i64) -> VarDictionary {
        let (Some(p), Some(mut st)) = (seen(look), self.sim.as_ref().and_then(|s| s.stage.try_lock())) else { return VarDictionary::new() };
        if id < 1 || id as usize >= st.soc.people.len() {
            return VarDictionary::new();
        }
        let now = st.soc.clock.t;
        let clock = st.soc.clock;
        let q = st.soc.p_mut(id as Id);
        if !q.adult(&clock) {
            return vdict! { "know" => 0.0, "mind" => &VarArray::new() };
        }
        let (know, v) = made_of_it(q, &p.facts(), now, id as Id == PLAYER);
        vdict! { "know" => know, "mind" => &told(&v) }
    }

    /// What the screen would show of it in somebody's hand (`in_hand`), for pictures without a world.
    #[func]
    fn arm_held(&self, look: i64, sight: f32, speed: f32) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(p) = seen(look) {
            in_hand(&Grasp::of(p), 48, sight, speed, 0.4, &mut d);
        }
        d
    }

    // ---- the gardener's bench

    /// What a weapon can be asked to be: words for `class maker grade load`, "any" first.
    #[func]
    fn arm_lists(&self) -> VarDictionary {
        let of = |v: Vec<&str>| -> PackedStringArray { std::iter::once("any").chain(v).map(GString::from).collect::<Vec<_>>().into() };
        vdict! { "class" => &of(Class::ALL.iter().map(|c| c.name()).collect()), "maker" => &of(Maker::ALL.iter().map(|m| m.name()).collect()), "grade" => &of(GRADES.to_vec()), "load" => &of(Load::ALL.iter().map(|l| l.name()).collect()) }
    }
    /// One like that, as a slot would show it; nothing, if nobody makes such a thing.
    #[func]
    fn arm_roll(&self, o: VarDictionary, seed: i64) -> VarDictionary {
        rolled(&o, &mut Dice::new(seed as u64)).map_or_else(VarDictionary::new, |p| stack_dict(&Stack::armed(p)))
    }
    /// Many at once, to choose from: one from every maker who makes such a thing; if a maker is given, one of
    /// everything they make; if a kind is given as well, one of every grade.
    #[func]
    fn arm_row(&self, o: VarDictionary, seed: i64) -> VarArray {
        let mut d = Dice::new(seed as u64 ^ 0x51AB);
        let mut out = VarArray::new();
        let mut with = |k: &str, v: usize| {
            let mut q = o.duplicate_shallow();
            q.set(k, v as i64);
            if let Some(p) = rolled(&q, &mut d) {
                out.push(&stack_dict(&Stack::armed(p)).to_variant());
            }
        };
        match (number(&o, "maker"), number(&o, "class")) {
            (0, _) => (1..=Maker::ALL.len()).for_each(|m| with("maker", m)),
            (m, 0) => Class::ALL.iter().enumerate().filter(|c| Maker::ALL[(m - 1).min(Maker::ALL.len() - 1)].can_make(*c.1)).for_each(|c| with("class", c.0 + 1)),
            _ => (1..=GRADES.len()).for_each(|g| with("grade", g)),
        }
        out
    }
    /// Lay it on the ground.
    #[func]
    fn arm_lay(&self, look: i64, at: Vector3) {
        let Some(p) = seen(look) else { return };
        self.stage(|st| {
            st.drop_at(Stack::armed(p), conv::g3(at) + Vec3::Y * 0.01, Vec3::ZERO);
            // (nothing falls while the world is held still)
            if let Some(t) = st.things.last_mut() {
                t.rest = true;
            }
        });
    }
    /// Into the player's bag, and enough to feed it with.
    #[func]
    fn arm_gain(&self, look: i64) {
        let Some(p) = seen(look) else { return };
        self.stage(|st| {
            st.give(Stack::armed(p));
            let id = item::feed(p.class);
            if id != 0 && st.me().bag.count(id) < 12 {
                st.give(Stack::new(id, item::def(id).stack.min(24)));
            }
        });
    }
    /// Into somebody's hands. Says why not, if not.
    #[func]
    fn arm_hand(&self, id: i64, look: i64) -> GString {
        let Some(p) = seen(look) else { return GString::new() };
        self.stage(|st| st.press_on(id as Id, Stack::armed(p))).map_or(GString::new(), |r| GString::from(&r.err().unwrap_or_default()))
    }
    /// Which weapon on the ground the crosshair rests on, if it is one, as a slot would show it.
    #[func]
    fn arm_at(&self) -> VarDictionary {
        let Some(Aim::Thing { id, .. }) = self.play.last_pointed() else { return VarDictionary::new() };
        self.sim.as_ref().and_then(|s| s.stage.try_lock()).and_then(|st| st.things.iter().find(|t| t.id == id).map(|t| stack_dict(&t.stack))).unwrap_or_default()
    }
}
