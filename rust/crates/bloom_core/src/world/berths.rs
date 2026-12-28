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
use crate::civ::arch::{Cat, ARCHES};
use crate::civ::land::Land;
use crate::civ::own::machina;
use crate::civ::place::Placed;
use crate::civ::style::{KURO, METRO};
use crate::civ::town::{Town, LOT};
use crate::droid::Seat;
use crate::rng::{hash, Rng};
use bloom_mill::station::Spec;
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

/// How many heads it has places for.
pub fn sockets(kind: u16) -> usize {
    spots(kind).len()
}
/// Where the end of the neck of whoever is in that place goes, and which way they look (to -z), in the thing's own frame:
/// metres, its front to -z, its foot at nought. A place there is not is the first.
pub fn seat_at(kind: u16, place: u8) -> Affine3A {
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
        p::HEAD_SHELF | p::WAKING_FRAME | p::HEAD_HEAP => Trade::Wait,
        _ => return None,
    })
}
/// The machine that has been grown on to a thing of this kind, by the name it is saved by (`bloom_mill::station`): all of it that moves. What stands in
/// the room is its foot.
pub fn make_of(kind: u16) -> Option<&'static str> {
    Some(match kind {
        p::HEAD_SHELF => "rack",
        p::WAKING_FRAME => "frame",
        p::HEAD_CRADLE => "terminal",
        p::HEAD_LAMP => "lamp",
        p::HEAD_KIOSK => "post",
        p::HEAD_SIGNAL => "signal",
        p::HEAD_BELL => "bell",
        p::HEAD_TILL => "till",
        p::DOOR_NICHE => "niche",
        p::FORTUNE_BOX => "fortune",
        p::HEAD_HEAP => "heap",
        _ => return None,
    })
}
/// And which kind of thing a machine of that name has been grown on to.
pub fn kind_of(make: &str) -> Option<u16> {
    [p::HEAD_SHELF, p::WAKING_FRAME, p::HEAD_CRADLE, p::HEAD_LAMP, p::HEAD_KIOSK, p::HEAD_SIGNAL, p::HEAD_BELL, p::HEAD_TILL, p::DOOR_NICHE, p::FORTUNE_BOX, p::HEAD_HEAP].into_iter().find(|k| make_of(*k) == Some(make))
}
/// Which of that make: the pale house's or the black one's, and how much of it has been mended by whoever had something left over.
pub fn spec_of(q: &Prop) -> Spec {
    Spec { variant: (q.tier <= 1) as u8, long: 0.0, house: (q.culture == KURO) as u8 }
}
/// Would a head so wide and so high (metres) go into it? A lantern shuts round it, a glass goes over it, and a hole in a wall is as large as it is.
pub fn takes(kind: u16, size: Vec3) -> bool {
    !matches!(kind, p::HEAD_LAMP | p::HEAD_BELL | p::DOOR_NICHE | p::FORTUNE_BOX) || size.x <= 0.56 && size.y <= 0.60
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
/// Places for about so many heads and a good few more, for when a world begins and somebody is found in some of them: one in the street, two in one shop,
/// office or home after another, and one in the houses where androids are made and unmade, and so round and round; so that whoever goes into a shop has as
/// good a chance of being looked at as whoever stands under a lamp. (`of_town` has those two houses before any shop, and there are more places in them than
/// anybody would want.) A few houses are drawn for it, and no more.
pub fn by_turns(land: &Land, ti: u16, most: usize, r: &mut Rng) -> Vec<Place> {
    let t = &land.towns[ti as usize];
    let (mut street, mut works, mut houses) = (in_street(t), vec![], vec![]);
    let (mut trade, mut homes): (Vec<u16>, Vec<u16>) = Default::default();
    for (i, l) in t.lots.iter().enumerate().filter(|(i, l)| land.stands((ti, *i as u16)) && matches!(l.order.culture, METRO | KURO)) {
        let i = i as u16;
        if machina::makes(l.order.arch) || machina::unmakes(l.order.arch) { works.extend(in_house(&land.raise(ti, i), i)) } else if ARCHES[l.order.arch as usize].cat != Cat::Home { trade.push(i) } else { homes.push(i) }
    }
    r.shuffle(&mut trade);
    r.shuffle(&mut homes);
    let mut look = (most * 2 / 3).clamp(4, 30);
    while look > 0 && !(trade.is_empty() && homes.is_empty()) {
        for l in [trade.pop(), trade.pop(), trade.pop(), homes.pop()].into_iter().flatten().take(look) {
            houses.extend(in_house(&land.raise(ti, l), l));
            look -= 1;
        }
    }
    r.shuffle(&mut street);
    r.shuffle(&mut works);
    r.shuffle(&mut houses);
    let mut out = vec![];
    while !(street.is_empty() && works.is_empty() && houses.is_empty()) {
        out.extend([street.pop(), houses.pop(), houses.pop(), works.pop()].into_iter().flatten());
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
    use super::super::props::{self, Now, Q_BLEND, DEFS};
    use super::*;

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
                assert!(k == p::HEAD_HEAP || at.transform_vector3(Vec3::Y).y > 0.99 && at.transform_vector3(Vec3::NEG_Z).z < -0.8, "nobody can talk to whoever is in place {i} of the {}", d.name);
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
                    let mut v: Vec<[Vec3; 4]> = props::still(k, c, t, seed, fill).iter().map(|q| q.p).collect();
                    for (part, q) in props::quick(k, c, t, seed, fill).iter().filter(|(p, _)| p.on.is_none()) {
                        for i in 0..24 {
                            let Some((o, r, s)) = part.how.pose(&Now { t: i as f32 * 0.57, hour: 3.0, wind: 0.4 }) else { continue };
                            v.extend(q.iter().map(|q| q.p.map(|p| part.at + o + r * (p * s))));
                        }
                    }
                    for i in 0..sockets(k) as u8 {
                        let back = seat_at(k, i).inverse();
                        for q in &v {
                            let [a, b, _, d] = q.map(|p| back.transform_point3(p / 32.0));
                            let (u, w) = (b - a, d - a);
                            let (n, m) = ((u.length() / 0.02).ceil().max(1.0) as i32, (w.length() / 0.02).ceil().max(1.0) as i32);
                            for x in 0..=n {
                                for y in 0..=m {
                                    let at = a + u * (x as f32 / n as f32) + w * (y as f32 / m as f32);
                                    if at.cmpgt(lo).all() && at.cmplt(hi).all() {
                                        bad.entry((k, i)).or_insert_with(|| format!("something of the {} (of {c}, {t}, {seed}, {fill}) goes into the head in place {i}, at {at}", DEFS[k as usize].name));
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
                for i in 0..sockets(k) as u8 {
                    // from two metres before it to the middle of the face
                    let to = seat_at(k, i).transform_point3(Vec3::new(0.0, HEAD.y * 0.5, -HEAD.z * 0.5)) * 32.0;
                    let from = Vec3::new(to.x, to.y.min(54.0), -d.size[2] * 0.5 - 64.0);
                    let e = to - from;
                    let hidden = v.iter().filter(|q| q.flags & Q_BLEND == 0).any(|q| {
                        let s = e.dot(q.n);
                        if s.abs() < 1e-4 { return false }
                        let h = (q.p[0] - from).dot(q.n) / s;
                        if !(0.02..0.985).contains(&h) { return false }
                        let r = from + e * h - q.p[1];
                        let (a, b) = (q.p[2] - q.p[1], q.p[0] - q.p[1]);
                        (0.0..=1.0).contains(&(r.dot(a) / a.dot(a).max(1e-6))) && (0.0..=1.0).contains(&(r.dot(b) / b.dot(b).max(1e-6)))
                    });
                    if hidden {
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
        assert!(v.len() > 200, "{} has only {}", land.history.places[ti].name, v.len());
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
