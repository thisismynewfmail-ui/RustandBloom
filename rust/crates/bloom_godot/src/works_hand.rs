//! One's own hands and feet in a scrap works, as far as the picture knows better than the books.
//!
//! What one points at there is what one sees, wherever it has swung to by now ([`Works::under`]): somebody, limb by limb; an arm where it lies; a frame with nobody in it. What that is, what it says
//! on its plate and what can be done about it is asked of the simulation, by its docket (`life/mill/touch.rs`); and so is what becomes of whatever one lets go of there ([`Works::places_for`]).
//!
//! And nothing there stands still. Legs that come by at the height of one's face push one aside, and swing ([`Works::shoves`]). Whoever stands on a belt is wherever the belt goes ([`Works::beds`]).
//! And a frame with nobody in it has hooks that shut on whatever comes between them ([`Works::catches`]); it does not mean anybody in particular. One can tear oneself loose; until then one goes where
//! it goes, along the gallery, out over the shaft, down past every floor.

use crate::cast::Cast;
use crate::works::{is_nobody, Here, Works};
use bloom_core::life::mill::look::Piece;
use bloom_core::life::mill::touch::There;
use bloom_core::life::person::Id;
use bloom_mill::flow::Tok;
use glam::Vec3;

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
