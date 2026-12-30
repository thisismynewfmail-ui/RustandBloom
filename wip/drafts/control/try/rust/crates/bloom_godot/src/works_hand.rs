//! One's own hands and feet in a scrap works, as far as the picture knows better than the books.
//!
//! What one points at there is what one sees, wherever it has swung to by now ([`Works::under`]): somebody, limb by limb; an arm where it lies; a frame with nobody in it. What that is, what it says
//! on its plate and what can be done about it is asked of the simulation, by its docket (`life/mill/touch.rs`); and so is what becomes of whatever one lets go of there ([`Works::places_for`]).
//!
//! And nothing there stands still. Legs that come by at the height of one's face push one aside, and swing ([`Works::shoves`]). Whoever stands on a belt is wherever the belt goes ([`Works::beds`]).
//! And a frame with nobody in it has hooks that shut on whatever comes between them ([`Works::catches`]); it does not mean anybody in particular. One can tear oneself loose; until then one goes where
//! it goes, along the gallery, out over the shaft, down past every floor.

use crate::cast::Cast;
use crate::conv;
use crate::works::{is_nobody, Here, Works};
use crate::works_ways::Ways;
use crate::world::BloomWorld;
use bloom_core::life::mill::control::FRONT;
use bloom_core::life::mill::look::{Look, Piece, Seen};
use bloom_core::life::mill::touch::There;
use bloom_core::life::mill::Ware;
use bloom_core::life::person::Id;
use bloom_mill::flow::Tok;
use bloom_mill::station::control;
use glam::Vec3;
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// Which works: its town, and its lot there.
pub type Lot = (u16, u16);

/// What it is that one points at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Points {
    Somebody(Id),
    /// something that is nobody, under such a docket
    Thing(Lot, Tok),
}
/// And where one does.
#[derive(Clone, Copy, Debug)]
pub struct Under {
    pub what: Points,
    pub dist: f32,
    pub at: Vec3,
    /// how far up them, 0 .. 1, and on which side of them, -1 .. 1
    pub high: f32,
    pub side: f32,
    /// the corners of whatever is no person
    pub corners: Option<[Vec3; 8]>,
}

/// One hangs on a frame of the Line.
#[derive(Clone, Copy, Debug)]
pub struct Hooked {
    pub no: u64,
    pub lot: Lot,
    pub tok: Tok,
    /// for how long, seconds
    pub t: f32,
    /// did one take hold of it oneself?
    pub meant: bool,
    /// how far one has got with tearing oneself loose, 0 .. 1
    pub torn: f32,
    /// from where one was drawn up into it
    from: Vec3,
}
/// Where the hooks are in the space of a frame that go under somebody's arms, and the loops for their feet.
const HOOKS: [Vec3; 2] = [Vec3::new(-0.24, -0.92, -0.02), Vec3::new(0.24, -0.92, -0.02)];
const LOOPS: [Vec3; 2] = [Vec3::new(-0.16, -2.43, 0.10), Vec3::new(0.16, -2.43, 0.10)];
/// So long it takes until one hangs as everybody does, seconds.
const DRAWN: f32 = 1.5;

/// Everything that is in a house, wherever it is just now.
fn everything<'a>(h: &'a Here<'a>) -> impl Iterator<Item = &'a Piece> + 'a {
    let l = h.look;
    let inside = l.stations.iter().filter_map(|s| s.doing.as_ref()).flat_map(|d| d.who.iter().flatten().chain(d.things.iter().map(|t| &t.1)));
    inside.chain(l.ways.iter().flat_map(|w| w.on.iter().map(|p| &p.1))).chain(l.kept.iter().map(|k| &k.2))
}

/// How far off a line of sight goes into a box, if it does.
fn through(p: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<f32> {
    let (a, b) = ((lo - p) / d, (hi - p) / d);
    let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
    (near <= far && far > 0.0).then_some(near.max(0.0))
}

impl Works {
    /// The first thing or person of a works that a line of sight meets, as they are drawn at this moment.
    pub fn under(&self, eye: Vec3, dir: Vec3, reach: f32, cast: &Cast) -> Option<Under> {
        let mut best: Option<Under> = None;
        let far = |b: &Option<Under>| b.as_ref().map_or(reach, |b| b.dist);
        for (h, ways) in self.in_sight() {
            let mut somebody = |id: Id, what: Points, best: &mut Option<Under>| {
                if let Some(m) = cast.met(id, eye, dir, far(best)) { *best = Some(Under { what, dist: m.dist, at: eye + dir * m.dist, high: m.high, side: m.side, corners: None }); }
            };
            for p in everything(&h) {
                match h.who(p) {
                    Some(id) => somebody(id, if is_nobody(id) { Points::Thing(h.lot, p.tok) } else { Points::Somebody(id) }, &mut best),
                    None => if let Some((t, c)) = self.goods().met(h.key(p.tok), p, eye, dir, far(&best)) {
                        best = Some(Under { what: Points::Thing(h.lot, p.tok), dist: t, at: eye + dir * t, high: 0.5, side: 0.0, corners: Some(c) });
                    },
                }
            }
            for (id, _) in h.look.stations.iter().flat_map(|s| &s.heads) { somebody(*id, Points::Somebody(*id), &mut best); }
            // ---- the master desk of a great house: its whole front, from the paper up to the tube; its wheel, and its mains
            if let Some(m) = h.plan.machines.iter().position(|q| q.id == "control").filter(|_| crate::great::is(h.house)) {
                let own = h.room * h.plan.machines[m].at;
                let back = own.inverse();
                for (lo, hi) in control::FRONTS { if let Some(t) = through(back.transform_point3(eye), back.transform_vector3(dir), lo.into(), hi.into()).filter(|t| *t < far(&best)) {
                    let c = std::array::from_fn(|i| own.transform_point3(Vec3::new(if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] })));
                    best = Some(Under { what: Points::Thing(h.lot, FRONT | m as Tok), dist: t, at: eye + dir * t, high: 0.5, side: 0.0, corners: Some(c) });
                } }
            }
            if let Some((tok, t, c)) = ways.met(&h, eye, dir, far(&best)) {
                best = Some(Under { what: Points::Thing(h.lot, tok), dist: t, at: eye + dir * t, high: 0.5, side: 0.0, corners: Some(c) });
            }
        }
        best
    }
    /// Where whatever is in one's hand could go, looking there: the likeliest first. Whether it may is for the simulation to say.
    pub fn places_for(&self, eye: Vec3, dir: Vec3, reach: f32) -> Vec<(Lot, There, f32)> {
        let mut v = vec![];
        for (h, ways) in self.in_sight() {
            if let Some((tok, t, _)) = ways.met(&h, eye, dir, reach) { v.push((h.lot, There::Frame(tok), t)); }
            // ---- a peg with nothing on it: the one that is nearest to where one looks
            let taken: Vec<u16> = h.look.kept.iter().filter(|k| h.plan.machines.get(k.0 as usize).is_some_and(|m| m.id == "pegs")).map(|k| k.1).collect();
            let pegs = (0..h.plan.pegs.len() as u16).filter(|n| !taken.contains(n)).filter_map(|n| {
                let p = h.room.transform_point3(h.plan.pegs[n as usize].translation.into()) - Vec3::Y * 0.15;
                let along = (p - eye).dot(dir);
                let off = (p - eye - dir * along).length();
                (along > 0.3 && along < reach && off < 0.32).then_some((off, n, along))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, n, t)) = pegs { v.push((h.lot, There::Peg(n), t)); }
            if let Some((w, s, t)) = ways.aims_at(&h, eye, dir, reach) { v.push((h.lot, There::On(w, s), t)); }
        }
        v
    }

    // ------------------------------------------------------------- one's feet

    /// The belts between two corners in the world: how much room each piece takes up, and how whoever stands on it is carried, metres a second.
    pub fn beds(&self, lo: Vec3, hi: Vec3, out: &mut Vec<([f32; 6], Vec3)>) {
        for (h, ways) in self.in_sight() { ways.beds(&h, lo, hi, out); }
    }
    /// Whoever hangs there, and comes by where one stands, or into whom one has walked: how far that pushes one aside, metres. They have felt it as well.
    pub fn shoves(&mut self, at: Vec3, tall: f32, vel: Vec3, cast: &Cast) -> Vec3 {
        const ME: f32 = 0.24;
        let mut by = Vec3::ZERO;
        let mut felt = vec![];
        for (id, rounds) in cast.round_about(at + Vec3::Y * tall * 0.5, 1.3) {
            let mut most = (0.0f32, Vec3::ZERO, Vec3::ZERO);
            for r in rounds {
                // (as far as it is beside one, and not over one's head)
                let (lo, hi) = (r.a.y.min(r.b.y) - r.r, r.a.y.max(r.b.y) + r.r);
                if lo > at.y + tall || hi < at.y + 0.1 { continue; }
                let y = ((lo.max(at.y) + hi.min(at.y + tall)) * 0.5).clamp(r.a.y.min(r.b.y), r.a.y.max(r.b.y));
                let k = if (r.b.y - r.a.y).abs() > 0.02 { ((y - r.a.y) / (r.b.y - r.a.y)).clamp(0.0, 1.0) } else { 0.5 };
                let p = r.a.lerp(r.b, k);
                let d = (at - p).with_y(0.0);
                let deep = ME + r.r - d.length();
                if deep > most.0 { most = (deep, d.normalize_or(Vec3::X), r.vel); }
            }
            if most.0 <= 0.0 { continue; }
            // (they hang, and one stands: most of it is theirs)
            if most.0 * 0.55 > by.length() { by = most.1 * (most.0 * 0.55).min(0.09); }
            felt.push((id, (vel - most.2).with_y(0.0) * 0.55 - most.1 * most.0 * 1.6));
        }
        for (id, push) in felt {
            let Some((no, tok)) = self.in_sight().find_map(|(h, _)| h.look.ways.iter().flat_map(|w| &w.on).find(|p| h.who(&p.1) == Some(id)).map(|p| (h.no, p.1.tok))) else { continue };
            self.jostled(no, tok, push.clamp_length_max(1.2));
        }
        by
    }
    /// Has a frame that goes by with nobody in it got hold of one? One's collar has to be where its hooks are, or one's wrists where its loops are, and that does not happen to somebody who only
    /// walks under them: one has to reach up, or jump. `rises`: one is off the ground.
    pub fn catches(&self, at: Vec3, tall: f32, rises: bool) -> Option<Hooked> {
        if !rises { return None; }
        let (chin, top) = (at.y + tall * 0.74, at.y + tall * 1.05);
        for (h, ways) in self.in_sight() {
            for (tok, f) in ways.hooks_near(&h, at + Vec3::Y * tall, 3.4) {
                let near = HOOKS.iter().chain(&LOOPS).map(|p| f.transform_point3(*p)).any(|p| (p - at).with_y(0.0).length() < 0.24 && p.y > chin && p.y < top);
                if near { return Some(Hooked { no: h.no, lot: h.lot, tok, t: 0.0, meant: false, torn: 0.0, from: at }); }
            }
        }
        None
    }
    /// One takes hold of it oneself.
    pub fn cling(&self, lot: Lot, tok: Tok, at: Vec3) -> Option<Hooked> {
        self.in_sight().find(|(h, w)| h.lot == lot && w.frame(h, tok).is_some()).map(|(h, _)| Hooked { no: h.no, lot, tok, t: 0.0, meant: true, torn: 0.0, from: at })
    }
    /// So much later one's feet are here, and one goes so fast; nothing: it is not there any more, or has gone in somewhere, and has let go.
    pub fn hangs_at(&self, q: &mut Hooked, tall: f32, dt: f32) -> Option<(Vec3, Vec3)> {
        let (f, speed) = self.in_sight().find(|(h, _)| h.no == q.no).and_then(|(h, w)| w.frame(&h, q.tok))?;
        q.t += dt;
        // (by one's collar from the hooks; or by one's own hands, from the same)
        let up = if q.meant { 1.16 } else { 0.84 } * tall;
        let to = f.transform_point3((HOOKS[0] + HOOKS[1]) * 0.5) - Vec3::Y * up;
        let k = (q.t / DRAWN).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        Some((q.from.lerp(to, k), f.transform_vector3(Vec3::NEG_Z).with_y(0.0).normalize_or_zero() * speed))
    }
    /// One has thrown oneself about in it.
    pub fn tugs_at(&mut self, q: &Hooked, by: Vec3) {
        self.jostled(q.no, q.tok, by);
    }
}

// ------------------------------------------------------------------------------------------ for whoever tries it out, and takes pictures of it

/// What there is of somebody or something in a works in one picture: where it is drawn, and what has it.
#[derive(Clone, Debug)]
struct Was {
    at: Vec3,
    by: String,
    /// so many pictures it has not been worked out anew
    old: u32,
}
/// Where everybody was in the last picture, for whoever looks for seams ([`BloomWorld::works_seams`]).
#[derive(Default)]
pub struct Seams {
    were: FxHashMap<(u64, Tok), Was>,
}
/// What each of the things is called that were in somebody's pocket.
fn names(p: &Piece) -> PackedStringArray {
    match &p.is { Seen::Ware(w) => if let Ware::Goods(v) = &**w { v.iter().map(|s| GString::from(&bloom_core::life::mill::belongings::a(s))).collect() } else { PackedStringArray::new() }, _ => PackedStringArray::new() }
}
/// What sort of thing it is, in a word.
fn word(p: &Piece) -> &'static str {
    use bloom_mill::works::What::*;
    match p.what { Frame => "frame", Body => "body", Trunk => "trunk", Head => "head", Limb => "limb", Cube => "cube", Load => "load", Ware => "ware", Table => "table", Work => "somebody at a table" }
}
impl Works {
    /// Everything there is in sight, and what has it: the way so and so, so many metres along it; or the station; or the place that a station keeps it in.
    fn all_there(&self) -> Vec<(Here<'_>, &Ways, &Piece, &'static str, String, f32)> {
        let mut v = vec![];
        for (h, ways) in self.in_sight() {
            let name = |st: u8| h.plan.machines.get(st as usize).map_or(String::new(), |m| m.id.to_string());
            let l: &Look = h.look;
            for s in &l.stations { for p in s.doing.iter().flat_map(|d| d.who.iter().flatten().chain(d.things.iter().map(|t| &t.1))) { v.push((h, ways, p, "in", s.id.to_string(), s.doing.as_ref().map_or(0.0, |d| d.t))); } }
            for w in &l.ways { for (s, p) in &w.on { v.push((h, ways, p, "on", w.id.to_string(), *s)); } }
            for (st, n, p) in &l.kept { v.push((h, ways, p, "kept", name(*st), *n as f32)); }
        }
        v
    }
    /// Where that is drawn: the middle of somebody's face; whatever is no person where it lies. Nothing: there is nothing to be seen of it.
    fn drawn_at(&self, h: &Here, ways: &Ways, p: &Piece, cast: &Cast) -> Option<Vec3> {
        match h.who(p) {
            Some(id) if !is_nobody(id) => cast.face(id),
            Some(id) => cast.at(id).map(|a| a.0),
            // (a limb or a block of which nothing is to be seen is not drawn at all, unless it is one of many)
            None => self.goods().at(h.key(p.tok)).or_else(|| ways.spot(h, p.tok, matches!(p.is, Seen::Part(_) | Seen::Block(_)))),
        }
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Everything that is under way, at work or put away in the works that one is in, as it is drawn just now: `tok`; `id`, who it is (0: nobody); `what`: frame body trunk head limb cube load ware;
    /// `how`: on in kept; `where`, the way or the station; `far`, so many metres along it; `at`, where one sees it (nought, if one does not); `lot`, `letter`, `lump`, by which it could be asked for; `names`, of what was in somebody's pocket; `seen`: they are in the picture, by themselves or as one of many.
    #[func]
    fn works_there(&self) -> VarArray {
        let Some(cast) = &self.cast else { return VarArray::new() };
        self.works.all_there().into_iter().map(|(h, ways, p, how, at, far)| {
            let id = h.who(p).filter(|i| !is_nobody(*i)).unwrap_or(0);
            vdict! {
                "tok" => p.tok as i64, "id" => id as i64, "what" => word(p), "how" => how, "where" => at.as_str(), "far" => far, "at" => self.works.drawn_at(&h, ways, p, cast).map_or(Vector3::ZERO, conv::v3),
                "lot" => p.plate.lot as i64, "letter" => p.plate.letter.letter().to_string().as_str(), "town" => h.lot.0 as i64, "house" => h.lot.1 as i64, "seen" => id != 0 && cast.is_seen(id), "names" => &names(p),
            }.to_variant()
        }).collect()
    }
    /// A place in the works' own room (`civ/own/mill/numbers.rs`), in the world; and back, with `out`.
    #[func]
    fn works_spot(&self, at: Vector3, out: bool) -> Vector3 {
        let Some((h, _)) = self.works.in_sight().next() else { return at };
        conv::v3(if out { h.room.inverse() } else { h.room }.transform_point3(conv::g3(at)))
    }
    /// How much of it is drawn, and as what: `crowds` of a dozen each and how many are in them (`works_many.rs`), `frames` that have a model of their own, `goers`: cups, trays, pegs, heaps on the ways,
    /// `goods` with a node of their own, `parts`: models that are the ways.
    #[func]
    fn works_drawn(&self) -> VarDictionary {
        let mut n = [0i64; 5];
        for (_, w) in self.works.in_sight() { for (a, b) in n.iter_mut().zip(w.drawn()) { *a += b as i64; } }
        vdict! { "crowds" => n[0], "in_crowds" => n[1], "frames" => n[2], "goers" => n[3], "parts" => n[4], "goods" => self.works.goods().count() as i64 }
    }
    /// The belts that one could stand on, piece by piece: `id` of the way, `at` the middle of its top, `way` it goes and how fast (`speed`).
    #[func]
    fn works_belts(&self) -> VarArray {
        self.works.in_sight().flat_map(|(h, w)| w.all_beds(&h)).map(|(id, at, way, speed)| vdict! { "id" => id.as_str(), "at" => conv::v3(at), "way" => conv::v3(way), "speed" => speed }.to_variant()).collect()
    }
    /// What has been in two places since one asked last, or in none: one line for each of them. To be asked once in every picture; `dt` is how long that was.
    #[func]
    fn works_seams(&mut self, dt: f32) -> PackedStringArray {
        let Some(cast) = &self.cast else { return PackedStringArray::new() };
        let mut out = vec![];
        let mut now: FxHashMap<(u64, Tok), Was> = FxHashMap::default();
        for (h, ways, p, how, at, far) in self.works.all_there() {
            // (whom nobody sees is worked out once in a while, and that is what it looks like)
            if h.who(p).is_some_and(|i| !cast.is_seen(i)) { continue; }
            let Some(q) = self.works.drawn_at(&h, ways, p, cast).filter(|q| (*q - self.play.eye).length() < 40.0) else { continue };
            // (so fast it can go there: the wire goes as fast as somebody runs, and what falls falls)
            let fast = match (how, at.as_str()) { ("on", "strip.store") => 7.5, ("kept", "hopper") => 12.0, ("on", "vault.store" | "parts.wash") => 7.5, ("on", "broker.store" | "broker.hall") => 5.0, ("on", "yard.hopper" | "mouth.hopper" | "pull.mouth" | "parts.wash" | "parts.mouth" | "weigh.parts" | "chute.breaking" | "jaws.heap" | "shredder.heap" | "magnet.furnace") => 4.5, _ => 3.0 };
            let by = format!("{how} {at} {far:.2}");
            let who = h.who(p).filter(|i| !is_nobody(*i));
            let name = format!("{} {}{}", word(p), p.tok, who.map_or(String::new(), |i| format!(" ({i})")));
            let was = self.seams.were.get(&(h.no, p.tok));
            let old = was.map_or(0, |w| if q.distance(w.at) < 1e-4 { w.old + 1 } else { 0 });
            if let Some(w) = now.insert((h.no, p.tok), Was { at: q, by: by.clone(), old }) { out.push(format!("{name} is there twice: {} and {by}", w.by)); }
            if let Some(w) = was {
                let gone = q.distance(w.at);
                // (what a machine throws it throws hard)
                if gone > 0.10 + if how == "in" { 14.0 } else { fast } * dt * (1 + w.old.min(40)) as f32 { out.push(format!("{name} goes {gone:.2} m at once, from {} ({:.2}) to {by} ({:.2})", w.by, h.room.inverse().transform_point3(w.at), h.room.inverse().transform_point3(q))); }
            }
        }
        self.seams.were = now;
        out.iter().map(GString::from).collect::<Vec<_>>().into()
    }
}
