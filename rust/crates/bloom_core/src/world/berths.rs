//! Where somebody can be put.
//!
//! A head is a person, and thinks, sees, hears and speaks wherever it is. So a good many things have been made with a
//! place in them for one: a lantern with a collar in the floor of it, a rack, a till, a signal post. In both languages
//! the word for such a thing is *attended*. Which pieces of furniture have such places, where on each, which way whoever
//! is in it has to look, and what is wanted of them all day, is said here and nowhere else.
//!
//! Then there are things a whole body stands on or is strapped into, and pegs for the parts nobody is using. The
//! numbers come from the tables beside the shapes (`goods/heads.rs`, `goods/fitter.rs`), so that nothing can be moved in
//! the one place and forgotten in the other. Everything here is a property of the *kind* of thing: who is in this one is
//! known by asking the people (`droid::Berth::Set`), and is written down with them and not with the furniture.

use super::goods::fitter;
use super::goods::heads::{self, Seat as Spot};
use super::props::{p, Prop};
use super::rig;
use crate::civ::arch::{Cat, ARCHES};
use crate::civ::land::Land;
use crate::civ::own::machina;
use crate::civ::place::Placed;
use crate::civ::style::{KURO, METRO};
use crate::civ::town::{Town, LOT};
use crate::droid::Seat;
use crate::rng::hash;
use glam::{Affine3A, EulerRot, Quat, Vec3};

/// An ordinary head, metres: across, from the end of the neck to the crown, from front to back.
pub const HEAD: Vec3 = Vec3::new(0.36, 0.38, 0.37);

/// What whoever is in it does all day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trade {
    /// sees that a street has light when it is dark
    Light,
    /// lets people across, and stops them
    Signal,
    /// counts, files and remembers, and is asked about it
    Reckon,
    /// is asked the way, the hour, and whether it is always like this
    Answer,
    /// knows what everything costs, and who has been in before
    Till,
    /// asks who is there
    Door,
    /// tells people what will become of them, for a coin
    Fortune,
    /// nothing: waits to be woken, bought, fetched, or tipped into the belt
    Wait,
    /// is looked at
    Show,
}
impl Trade {
    pub const ALL: [Trade; 9] = [Trade::Light, Trade::Signal, Trade::Reckon, Trade::Answer, Trade::Till, Trade::Door, Trade::Fortune, Trade::Wait, Trade::Show];
    /// What it would say if one asked it what it does.
    pub fn says(self) -> &'static str {
        match self {
            Trade::Light => "sees to the light",
            Trade::Signal => "sees people across",
            Trade::Reckon => "keeps the accounts",
            Trade::Answer => "answers questions",
            Trade::Till => "keeps the till",
            Trade::Door => "minds the door",
            Trade::Fortune => "tells fortunes",
            Trade::Wait => "waits",
            Trade::Show => "is looked at",
        }
    }
    /// Is it work, for whoever has work in them? (To stand on a shelf is not, and neither is it to be admired.)
    pub fn work(self) -> bool {
        !matches!(self, Trade::Wait | Trade::Show)
    }
    /// Is it there to be spoken to by whoever comes by?
    pub fn spoken_to(self) -> bool {
        matches!(self, Trade::Reckon | Trade::Answer | Trade::Till | Trade::Door | Trade::Fortune)
    }
}

/// The places for a head there are on a thing of this kind.
fn spots(kind: u16) -> &'static [Spot] {
    match kind {
        p::HEAD_SHELF => &heads::SHELF,
        p::WAKING_FRAME => &heads::WAKING,
        p::HEAD_CRADLE => &heads::CRADLE,
        p::HEAD_LAMP => &heads::LAMP,
        p::HEAD_KIOSK => &heads::KIOSK,
        p::HEAD_SIGNAL => &heads::SIGNAL,
        p::HEAD_BELL => &heads::BELL,
        p::HEAD_TILL => &heads::TILL,
        p::DOOR_NICHE => &heads::NICHE,
        p::FORTUNE_BOX => &heads::FORTUNE,
        p::HEAD_HEAP => &heads::HEAP,
        _ => &[],
    }
}
fn stand(s: &Spot) -> Affine3A {
    let [x, y, z] = s.turn.map(f32::to_radians);
    Affine3A::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, y, x, z), Vec3::from(s.at) / 32.0)
}

/// The machines that have places for heads in them, and say themselves where those are (`rig::Rig::hold`): as they stand when nothing is going on.
fn rigged(kind: u16) -> &'static [Affine3A] {
    static ALL: std::sync::OnceLock<Vec<(u16, Vec<Affine3A>)>> = std::sync::OnceLock::new();
    let all = ALL.get_or_init(|| {
        [p::CHOIR, p::TWINNER, p::READER, p::BLANKER, p::SPLICER].into_iter().filter_map(|k| {
            let r = rig::of(k)?;
            let c = rig::Cue { load: Some(rig::Cargo::only_head()), ..rig::Cue::default() };
            let j = rig::Joints::still(r);
            Some((k, (0..r.places).filter_map(|i| (r.hold)(&c, &j, i)).map(|g| Affine3A { translation: g.at.translation / 32.0, ..g.at }).collect()))
        }).collect()
    });
    all.iter().find(|q| q.0 == kind).map_or(&[], |q| &q.1)
}
/// Does somebody live in one of those? In a lamp, a till or on a shelf they do; in a machine they only sit for as long as something is being done to them, and nobody is found there of a morning.
pub fn lived_in(kind: u16) -> bool {
    !matches!(kind, p::TWINNER | p::READER | p::BLANKER | p::SPLICER)
}
/// Is it a store of heads: one next to another, waiting?
pub fn rack(kind: u16) -> bool {
    matches!(kind, p::HEAD_SHELF | p::CHOIR)
}

/// How many heads it has places for.
pub fn sockets(kind: u16) -> usize {
    spots(kind).len().max(rigged(kind).len())
}
/// Where the end of the neck of whoever is in that place goes, and which way they look (to -z), in the thing's own frame:
/// metres, its front to -z, its foot at nought. A place there is not is the first.
pub fn seat_at(kind: u16, place: u8) -> Affine3A {
    let r = rigged(kind);
    if !r.is_empty() {
        return r[(place as usize).min(r.len() - 1)];
    }
    let v = spots(kind);
    v.get(place as usize).or(v.first()).map_or(Affine3A::IDENTITY, stand)
}
/// What whoever is in it does there, if it has a place at all.
pub fn trade_of(kind: u16) -> Option<Trade> {
    Some(match kind {
        p::HEAD_LAMP => Trade::Light,
        p::HEAD_SIGNAL => Trade::Signal,
        p::HEAD_CRADLE => Trade::Reckon,
        p::HEAD_KIOSK => Trade::Answer,
        p::HEAD_TILL => Trade::Till,
        p::DOOR_NICHE => Trade::Door,
        p::FORTUNE_BOX => Trade::Fortune,
        p::HEAD_BELL => Trade::Show,
        p::HEAD_SHELF | p::WAKING_FRAME | p::HEAD_HEAP | p::CHOIR | p::TWINNER | p::READER | p::BLANKER | p::SPLICER => Trade::Wait,
        _ => return None,
    })
}
/// The same place as `seat_at`, on one that stands somewhere: in the world.
pub fn placed(q: &Prop, place: u8) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into()) * seat_at(q.kind, place)
}
/// Which of its places somebody means who points at this spot of it.
pub fn meant(q: &Prop, at: Vec3) -> Option<u8> {
    let far = |i: &u8| (placed(q, *i).transform_point3(Vec3::Y * HEAD.y * 0.5) - at).length();
    (0..sockets(q.kind) as u8).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// How a whole body, or what there is of one, is kept in a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    /// on its feet, or on whatever it goes about on
    Standing,
    /// sat up and strapped in
    Strapped,
}
/// Does somebody with a body stand on it, or sit in it?
pub fn holds_body(kind: u16) -> bool {
    how_held(kind).is_some()
}
pub fn how_held(kind: u16) -> Option<Hold> {
    match kind {
        p::PLINTH | p::CHARGING_POST | p::DIAGNOSTIC_FRAME | p::PACKING_CASE => Some(Hold::Standing),
        p::STRAPPED_RIG => Some(Hold::Strapped),
        // (whoever still has a body stands in those, with their neck in the collar)
        p::READER | p::BLANKER => Some(Hold::Standing),
        _ => None,
    }
}
/// Where the soles go, or, of somebody in straps, the underside of the hips; and which way they look.
pub fn stand_at(kind: u16) -> Affine3A {
    match kind {
        p::PLINTH => stand(&fitter::PLINTH_AT),
        p::CHARGING_POST => stand(&fitter::POST_AT),
        p::DIAGNOSTIC_FRAME => stand(&fitter::FRAME_AT),
        p::PACKING_CASE => stand(&fitter::CASE_AT),
        p::STRAPPED_RIG => stand(&fitter::RIG_AT),
        p::READER | p::BLANKER => Affine3A::from_translation(Vec3::new(0.0, 0.0, seat_at(kind, 0).translation.z)),
        _ => Affine3A::IDENTITY,
    }
}

/// What sort of part is hung up on it, if any is: an arm, a leg or a body. (Either arm, and either leg.)
pub fn hangs(kind: u16) -> Option<Seat> {
    match kind {
        p::ARM_RACK => Some(Seat::ArmL),
        p::LEG_RACK => Some(Seat::LegL),
        p::TRUNK_RAIL => Some(Seat::Torso),
        _ => None,
    }
}
/// How many of them.
pub fn pegs(kind: u16) -> usize {
    hung(kind).len()
}
fn hung(kind: u16) -> &'static [Spot] {
    match kind {
        p::ARM_RACK => &fitter::ARMS,
        p::LEG_RACK => &fitter::LEGS,
        p::TRUNK_RAIL => &fitter::TRUNKS,
        _ => &[],
    }
}
/// Where the first joint of a part goes that hangs there (the shoulder, the hip, the ring its head was on), and it hangs
/// straight down, its front to the room.
pub fn peg_at(kind: u16, i: u8) -> Affine3A {
    let v = hung(kind);
    v.get(i as usize).or(v.first()).map_or(Affine3A::IDENTITY, stand)
}

// ---------------------------------------------------------------- where they are in a town

/// One place for one head, where it is in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// the piece of furniture, by the number it has wherever it is met with, and which of its places
    pub prop: u32,
    pub place: u8,
    pub kind: u16,
    /// where the end of the neck goes, and which way whoever it is looks
    pub at: [f32; 3],
    pub yaw: f32,
    /// the house it is in; none, if it stands in the street
    pub lot: Option<u16>,
    /// how well off whoever put it there was, 0..4
    pub tier: u8,
}
fn each(q: &Prop, lot: Option<u16>, out: &mut Vec<Place>) {
    for place in 0..sockets(q.kind) as u8 {
        let m = placed(q, place);
        let to = m.transform_vector3(Vec3::NEG_Z);
        out.push(Place { prop: q.id, place, kind: q.kind, at: m.translation.into(), yaw: (-to.x).atan2(-to.z), lot, tier: q.tier });
    }
}
/// Every place there is in one house. (Whatever has a number here has the same one in the world: see `Placed::furnish`.)
pub fn in_house(p: &Placed, lot: u16) -> Vec<Place> {
    let (s, mut out) = (&p.stand, vec![]);
    for (i, q) in p.plan.c.props.iter().enumerate().filter(|q| sockets(q.1.kind) > 0) {
        let (x, z) = s.point(q.pos[0], q.pos[2]);
        let id = (hash(0x9A0B, &[s.x as i64, s.z as i64, i as i64]) & 0x7FFF_FFFF) as u32 | 1;
        each(&Prop { id, pos: [x, q.pos[1] + s.y as f32, z], yaw: s.yaw(q.yaw), ..q.clone() }, Some(lot), &mut out);
    }
    out
}
/// And every one along the streets of a town: its lamps, its signals, the posts one asks.
pub fn in_street(t: &Town) -> Vec<Place> {
    let mut out = vec![];
    for (kind, x, z, face) in t.kit.iter().filter(|k| sockets(k.0) > 0) {
        let Some(j) = t.ix(x.floor() as i32, z.floor() as i32).filter(|j| !t.wet.at(*j) && t.tile.at(*j) != LOT) else { continue };
        let id = (hash(0x51DE, &[(x * 8.0) as i64, (z * 8.0) as i64, *kind as i64]) & 0x7FFF_FFFF) as u32 | 1;
        let tier = t.tier_of(x.floor() as i32, z.floor() as i32).round().clamp(0.0, 4.0) as u8;
        each(&Prop { id, kind: *kind, pos: [*x, t.h2.at(j) as f32 * 0.5 + 1.0, *z], yaw: -face * std::f32::consts::FRAC_PI_2, culture: t.culture, tier, seed: 0, fill: 1.0, owner: 0 }, None, &mut out);
    }
    out
}
/// So many of them in one town, or all there are: first those in the streets, then the two houses where androids are
/// made and unmade, then wherever people work, and their homes last. (A house has to be drawn before one knows what is in
/// it, some milliseconds each: ask for as many as are wanted, and keep the answer.)
pub fn of_town(land: &Land, ti: u16, most: usize) -> Vec<Place> {
    let t = &land.towns[ti as usize];
    let mut out = in_street(t);
    let rank = |a: u16| if machina::makes(a) || machina::unmakes(a) { 0 } else if ARCHES[a as usize].cat != Cat::Home { 1 } else { 2 };
    let mut lots: Vec<(u8, u16)> = t.lots.iter().enumerate().filter(|(i, l)| land.stands((ti, *i as u16)) && matches!(l.order.culture, METRO | KURO)).map(|(i, l)| (rank(l.order.arch), i as u16)).collect();
    lots.sort();
    for (_, li) in lots {
        if out.len() >= most {
            break;
        }
        out.extend(in_house(&land.raise(ti, li), li));
    }
    out.truncate(most);
    out
}

#[cfg(test)]
mod tests {
    use super::super::props::{self, Motion, Now, Q_BLEND, DEFS};
    use super::*;

    /// How it stands at one moment: everything of it that moves, and where a head is in each of its places. Whatever has joints stands as it does with somebody in it and nobody near.
    fn at_a_moment(k: u16, c: u8, t: u8, seed: u32, fill: f32, secs: f32) -> (Vec<[Vec3; 4]>, Vec<Affine3A>) {
        let posed = rig::of(k).map(|r| {
            let mut q = rig::Cue { load: Some(rig::Cargo::only_head()), full: fill, ..rig::Cue::idle(secs, seed) };
            q.seats.iter_mut().take(r.places as usize).for_each(|s| *s = rig::Sitter { here: true, awake: 1.0, voice: 0.0, fear: 0.2 });
            let j = r.posed(&q);
            (r, q, j)
        });
        let mut whole = vec![];
        if let Some((_, _, j)) = &posed { j.all(&mut whole) }
        let mut out = vec![];
        for (part, q) in props::quick(k, c, t, seed, fill) {
            match (part.how, &posed) {
                (Motion::Joint(id), Some((_, _, j))) => {
                    let Some(m) = j.number(id).and_then(|n| whole.get(n)) else { continue };
                    out.extend(q.iter().map(|q| q.p.map(|p| m.transform_point3(part.at + p))));
                }
                (how, _) if part.on.is_none() => {
                    if let Some((o, r, s)) = how.pose(&Now { t: secs, hour: 3.0, wind: 0.4 }) { out.extend(q.iter().map(|q| q.p.map(|p| part.at + o + r * (p * s)))) }
                }
                _ => {}
            }
        }
        let places = (0..sockets(k) as u8).map(|i| posed.as_ref().and_then(|(r, q, j)| (r.hold)(q, j, i)).map_or(seat_at(k, i), |g| Affine3A { translation: g.at.translation / 32.0, ..g.at })).collect();
        (out, places)
    }

    fn all() -> impl Iterator<Item = u16> {
        (0..DEFS.len() as u16).filter(|k| sockets(*k) > 0)
    }
    /// Everybody who has one, and how well off.
    fn owners(k: u16) -> Vec<(u8, u8)> {
        let d = &DEFS[k as usize];
        (0..9u8).filter(|c| d.who >> c & 1 == 1).flat_map(|c| (d.tier.0..=d.tier.1).map(move |t| (c, t))).collect()
    }

    /// There is somewhere for whoever it is to be, on it or in it, the right way up unless they were thrown there, and
    /// they look at whoever comes.
    #[test]
    fn every_place_is_on_the_thing_it_belongs_to() {
        let mut n = 0;
        for k in all() {
            let d = &DEFS[k as usize];
            for i in 0..sockets(k) as u8 {
                let at = seat_at(k, i);
                let c = at.transform_point3(Vec3::Y * HEAD.y * 0.5) * 32.0;
                assert!(c.x.abs() < d.size[0] * 0.5 && c.z.abs() < d.size[2] * 0.5 + 1.0 && c.y > 0.0 && c.y < d.size[1] + 12.0, "place {i} of the {} is at {c}", d.name);
                // (on the drum they look out all round it, and it is the drum that turns)
                let face = at.transform_vector3(Vec3::NEG_Z);
                let out = if k == p::CHOIR { Vec3::new(at.translation.x, 0.0, at.translation.z).normalize_or_zero() } else { Vec3::NEG_Z };
                assert!(k == p::HEAD_HEAP || at.transform_vector3(Vec3::Y).y > 0.99 && face.dot(out) > 0.8, "nobody can talk to whoever is in place {i} of the {}", d.name);
                assert!((0..i).all(|j| (seat_at(k, j).translation - at.translation).length() > HEAD.x), "two people in one place in the {}", d.name);
                n += 1;
            }
            assert!(trade_of(k).is_some(), "there is nothing to do in the {}", d.name);
        }
        assert!(n >= 18 && all().count() >= 10);
        for t in Trade::ALL {
            assert!(!t.says().is_empty() && all().any(|k| trade_of(k) == Some(t)), "nobody {t:?}");
        }
        assert!((0..DEFS.len() as u16).all(|k| sockets(k) > 0 || trade_of(k).is_none()));
    }

    /// An ordinary head goes in without anything of the furniture going through its face, whoever made it, however old,
    /// on or off, and whatever moves in it.
    #[test]
    fn a_head_fits() {
        // (what is under the chin is the collar, and is meant to touch)
        let mut bad = std::collections::BTreeMap::new();
        let (lo, hi) = (Vec3::new(-HEAD.x * 0.5 + 0.012, 0.055, -HEAD.z * 0.5 + 0.012), Vec3::new(HEAD.x * 0.5 - 0.012, HEAD.y - 0.004, HEAD.z * 0.5 - 0.012));
        for k in all().filter(|k| *k != p::HEAD_HEAP) {
            for (c, t) in owners(k) {
                for (seed, fill) in [(3u32, 1.0f32), (7, 0.0), (91, 1.0), (4004, 0.3125)] {
                    // everything that stands still, and everything that does not, at a good many moments
                    let still: Vec<[Vec3; 4]> = props::still(k, c, t, seed, fill).iter().map(|q| q.p).collect();
                    for n in 0..if rig::of(k).is_some() { 7 } else { 24 } {
                        let (quick, places) = at_a_moment(k, c, t, seed, fill, n as f32 * 0.57 + (n % 3) as f32 * 9.0);
                        for (i, m) in places.iter().enumerate() {
                            // (where nothing moves it is enough to have looked once)
                            let back = m.inverse();
                            for q in quick.iter().chain(still.iter().filter(|_| n == 0 || rig::of(k).is_some_and(|r| r.places > 6))) {
                                let v = q.map(|p| back.transform_point3(p / 32.0));
                                if v.iter().all(|p| p.x < lo.x) || v.iter().all(|p| p.x > hi.x) || v.iter().all(|p| p.y < lo.y) || v.iter().all(|p| p.y > hi.y) || v.iter().all(|p| p.z < lo.z) || v.iter().all(|p| p.z > hi.z) {
                                    continue;
                                }
                                let [a, b, _, d] = v;
                                let (u, w) = (b - a, d - a);
                                let (n, m) = ((u.length() / 0.02).ceil().max(1.0) as i32, (w.length() / 0.02).ceil().max(1.0) as i32);
                                for x in 0..=n {
                                    for y in 0..=m {
                                        let at = a + u * (x as f32 / n as f32) + w * (y as f32 / m as f32);
                                        // (nobody's head is a box: what touches only a corner of it touches hair, if there is any)
                                        let r = (at - (lo + hi) * 0.5) / ((hi - lo) * 0.5);
                                        if r.x.powi(4) + r.y.powi(4) + r.z.powi(4) < 1.0 {
                                            bad.entry((k, i)).or_insert_with(|| format!("something of the {} (of {c}, {t}, {seed}, {fill}) goes into the head in place {i}, at {at}", DEFS[k as usize].name));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.into_values().collect::<Vec<_>>().join("\n"));
    }

    /// Whoever is in a lantern, a window or under a bell can be seen from where one stands, through glass at most.
    #[test]
    fn one_can_see_who_it_is() {
        let mut bad = vec![];
        for k in all().filter(|k| !matches!(*k, p::HEAD_HEAP)) {
            let d = &DEFS[k as usize];
            for (c, t) in owners(k) {
                let v = props::still(k, c, t, 5, 1.0);
                // (what holds them may go round behind something. Then it comes out again on the other side)
                let moments: Vec<Vec<Affine3A>> = if rig::of(k).is_some() { (0..8).map(|n| at_a_moment(k, c, t, 5, 1.0, n as f32 * 11.0).1).collect() } else { vec![(0..sockets(k) as u8).map(|i| seat_at(k, i)).collect()] };
                for i in 0..sockets(k) {
                    // from two metres before it to the middle of the face
                    let hidden = |m: &Affine3A| {
                    let to = m.transform_point3(Vec3::new(0.0, HEAD.y * 0.5, -HEAD.z * 0.5)) * 32.0;
                    let from = if k == p::CHOIR { to + m.transform_vector3(Vec3::NEG_Z) * 64.0 } else { Vec3::new(to.x, to.y.min(54.0), -d.size[2] * 0.5 - 64.0) };
                    let e = to - from;
                    v.iter().filter(|q| q.flags & Q_BLEND == 0).any(|q| {
                        let s = e.dot(q.n);
                        if s.abs() < 1e-4 { return false }
                        let h = (q.p[0] - from).dot(q.n) / s;
                        if !(0.02..0.985).contains(&h) { return false }
                        let r = from + e * h - q.p[1];
                        let (a, b) = (q.p[2] - q.p[1], q.p[0] - q.p[1]);
                        (0.0..=1.0).contains(&(r.dot(a) / a.dot(a).max(1e-6))) && (0.0..=1.0).contains(&(r.dot(b) / b.dot(b).max(1e-6)))
                    })
                    };
                    if moments.iter().filter(|m| hidden(&m[i])).count() * 2 > moments.len() {
                        bad.push(format!("something of the {} (of {c}, {t}) is in front of the face in place {i}", d.name));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// And the rest of them: standing places are low enough to be stood on, pegs high enough to hang a leg from.
    #[test]
    fn bodies_and_parts_have_their_places_too() {
        let v: Vec<u16> = (0..DEFS.len() as u16).filter(|k| holds_body(*k)).collect();
        assert!(v.len() >= 4 && v.contains(&p::STRAPPED_RIG) && v.contains(&p::PLINTH) && v.contains(&p::CHARGING_POST));
        for k in v {
            let (at, d) = (stand_at(k), &DEFS[k as usize]);
            assert!(at.translation.y * 32.0 < d.size[1] && at.translation.y < 0.6 && at.translation.x.abs() < 0.2, "{}", d.name);
            assert!(at.transform_vector3(Vec3::NEG_Z).z < -0.8, "one stands in the {} with one's face to the wall", d.name);
        }
        for (k, long) in [(p::ARM_RACK, 0.8), (p::LEG_RACK, 1.0), (p::TRUNK_RAIL, 0.7)] {
            assert!(hangs(k).is_some() && pegs(k) >= 2);
            for i in 0..pegs(k) as u8 {
                let at = peg_at(k, i).translation;
                assert!(at.y > long && at.y * 32.0 < DEFS[k as usize].size[1] && at.x.abs() * 64.0 < DEFS[k as usize].size[0], "{}: {at}", DEFS[k as usize].name);
            }
        }
        assert!(pegs(p::CHAIR) == 0 && !holds_body(p::CHAIR) && sockets(p::STREET_LAMP) == 0);
    }

    /// Whoever is told of a place finds it: the number is the one the same thing has when one comes near enough to see it.
    #[test]
    fn a_place_has_the_number_its_furniture_has_in_the_world() {
        use crate::world::chunk::{Column, CS};
        use crate::world::gen::Overlay;
        let s = crate::life::society::tests::world(5);
        let land = &s.land;
        let (ti, t) = land.towns.iter().enumerate().find(|(ti, t)| matches!(t.culture, METRO | KURO) && t.kind == crate::civ::history::Kind::Town && land.history.places[*ti].ended.is_none()).expect("a modern town");
        let v = of_town(land, ti as u16, 4000);
        assert!(v.len() > 160, "{} has only {}", land.history.places[ti].name, v.len());
        assert!(v.iter().filter(|q| q.lot.is_none()).count() >= 4);
        let one = std::collections::HashSet::<(u32, u8)>::from_iter(v.iter().map(|q| (q.prop, q.place)));
        assert_eq!(one.len(), v.len(), "two places have the same number");
        // look at a few of them where they are
        let mut n = 0;
        for q in v.iter().step_by(v.len() / 24 + 1) {
            let mut c = Column::empty((q.at[0].floor() as i32).div_euclid(CS), (q.at[2].floor() as i32).div_euclid(CS));
            land.stamp(&mut c, &|_, _| 64);
            // (whoever is in it may lean out over the next field)
            let Some(k) = c.props.iter().find(|k| k.id == q.prop) else { continue };
            assert_eq!(k.kind, q.kind);
            assert!((Vec3::from(q.at) - Vec3::from(placed(k, q.place).translation)).length() < 0.01, "the {} is not where it was said to be", DEFS[k.kind as usize].name);
            n += 1;
        }
        assert!(n > 12 && t.kit.len() > 4, "{n}");
    }

    /// One points at a head on a shelf, and it is that head one means.
    #[test]
    fn one_means_the_one_one_points_at() {
        let q = Prop { id: 1, kind: p::HEAD_SHELF, pos: [40.0, 65.0, -12.0], yaw: 1.9, culture: 2, tier: 2, seed: 3, fill: 1.0, owner: 0 };
        for i in 0..sockets(q.kind) as u8 {
            assert_eq!(meant(&q, placed(&q, i).transform_point3(Vec3::new(0.05, 0.2, -0.2))), Some(i));
        }
        assert_eq!(meant(&Prop { kind: p::CHAIR, ..q }, Vec3::ZERO), None);
    }
}
