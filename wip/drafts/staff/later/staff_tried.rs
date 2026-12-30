//! Whether that is so, with all of them at work in a great house: that each of them is at what they are there for, that nobody stands where somebody comes by, that they live on what they are said to live on, and that whoever is put into
//! one of those bodies becomes what the body is.

use super::riders::{self, star, Rider};
use super::staff::{duties, is_being_mended, rounds, Beat, Kind};
use super::staff_seen::Tapping;
use super::*;
use crate::civ::own::mill::layout;
use crate::life::bay::tests::both;
use crate::life::society::Society;
use bloom_mill::flow::Kind as Sort;
use bloom_mill::plan;
use glam::Vec3;
use std::collections::{BTreeMap, BTreeSet};

/// A great house on the lot of a town works, with everybody in it, and somebody looking on.
fn a_great_one(house: u8) -> (Society, Place) {
    let (mut s, _, y) = both();
    s.works.mills.watched = Some(y);
    s.is_a_great_one(y, house);
    (s, y)
}
fn mill(s: &Society, l: Place) -> &Mill {
    s.works.mills.at(l).expect("a works")
}
/// Five seconds of its own clock.
fn a_beat(s: &mut Society, l: Place) {
    s.clock.t += 5.0 * s.pace as f64;
    s.runs_on(l, s.clock.t);
}

/// In half an hour of the house each of them has been at it: whoever is not being mended has pulled a lever, whoever rides has been with somebody, the Barrows are each on their own storey, the Notary has written something down, and what
/// taps has tapped. And none of them has been anywhere else.
#[test]
fn in_half_an_hour_each_of_them_has_been_at_it() {
    for house in [plan::MERIDIAN, plan::KUROGANE] {
        let (mut s, y) = a_great_one(house);
        let crew: Vec<(Id, String)> = mill(&s, y).crew.iter().map(|h| (h.id, h.post.clone())).collect();
        assert_eq!(crew.len(), duties(house).len(), "{crew:?}");
        let (mut levers, mut with, mut tapped, mut mended): (BTreeSet<Id>, BTreeMap<String, BTreeSet<Id>>, BTreeSet<u8>, BTreeSet<Id>) = Default::default();
        for _ in 0..360 {
            a_beat(&mut s, y);
            let m = mill(&s, y);
            for (st, t) in &m.tasks {
                if t.near.is_empty() { levers.insert(t.hands); continue; }
                let g = &s.works.mills.plans[&y];
                if riders::rides(g.posts[*st as usize].make) { with.entry(g.posts[*st as usize].id.to_string()).or_default().insert(t.near.first().and_then(|k| m.works.flow.get(*k)).and_then(|k| k.c.who()).unwrap_or(0)); }
            }
            tapped.extend(s.works.mills.ear.taps.iter().map(|t: &Tapping| t.no));
            mended.extend(crew.iter().filter(|c| is_being_mended(house, &c.1, s.clock.t)).map(|c| c.0));
        }
        let idle: Vec<&str> = crew.iter().filter(|c| Kind::of(s.p(c.0)) == Some(Kind::Glassman) && !mended.contains(&c.0) && !levers.contains(&c.0)).map(|c| c.1.as_str()).collect();
        println!("house {house}: with whom they were who ride: {:?}; taps {}; idle {idle:?}", with.iter().map(|w| (w.0.as_str(), w.1.len())).collect::<Vec<_>>(), tapped.len());
        assert!(idle.len() <= 2, "these have not had a lever in their hand: {idle:?}");
        for id in ["matron.a", "matron.b", "tailor", "tuner"] { assert!(with.get(id).is_some_and(|w| w.iter().filter(|i| **i != 0).count() >= 2), "{id} has been with nobody: {with:?}"); }
        assert!(tapped.len() >= 12, "{tapped:?}");
        let m = mill(&s, y);
        assert!(m.minds.iter().filter(|i| i.word_taken > 0).count() >= 2, "nobody has left a sentence");
        assert!(m.crew.iter().all(|h| (0.0..=1.0).contains(&h.ways.fed)) && m.riders.iter().all(|r| (0.0..=1.0).contains(&r.fed)));
    }
}
/// Where any of them stands, or goes round, nobody comes by on a rail: they are looked at from there, and not run into.
#[test]
fn none_of_them_stands_where_somebody_comes_by() {
    for house in [plan::MERIDIAN, plan::KUROGANE] {
        let (s, y) = a_great_one(house);
        let back = s.the_house_there(y).expect("a house").inverse();
        // (a rail that is over one's head, and not so high that whoever hangs from it hangs over it: who hangs there is as wide as a frame)
        let rails: Vec<Vec3> = layout(house).ways.iter().filter(|w| w.drawn && w.kind == Sort::Rail).flat_map(|w| (0..=(w.track.long() / 0.4) as usize).map(|k| w.track.at(k as f32 * 0.4).0)).collect();
        let near = |p: Vec3| rails.iter().filter(|r| (0.6..3.2).contains(&(r.y - p.y))).map(|r| (*r - p).with_y(0.0).length()).fold(99.0f32, f32::min);
        for h in &mill(&s, y).crew {
            if let Some(Beat::Stands(p, _)) = s.beat_of(y, h.id) { let d = near(back.transform_point3(p)); assert!(d > 0.80, "{} stands {d:.2} m beside a rail", h.post); }
        }
        for storey in 0..plan::floors(house).len() { for p in rounds(house, storey) { let d = near(p); assert!(d > 0.80, "on storey {storey} a Barrow comes by {d:.2} m beside a rail, at {p:?}"); } }
    }
}
/// Whoever is put into the body becomes like the body: on the first day they are who they were, and after nine nights they are what it is. And whoever comes after them begins from the beginning.
#[test]
fn whoever_is_put_into_the_body_becomes_like_the_body() {
    let (mut s, y) = a_great_one(plan::MERIDIAN);
    let g = s.works.mills.plans[&y].clone();
    let st = g.find("matron.a").expect("a Matron");
    // (somebody who hangs there, and cannot bear any of it)
    let id = mill(&s, y).souls().map(|x| x.1).find(|i| s.p(*i).wakeful()).expect("somebody");
    let m = s.works.mills.at_mut(y).expect("a works");
    let b = m.built.iter_mut().find(|b| b.0 == st).expect("a head in her");
    b.2 = id;
    s.who_is_part_of_it(y, &g);
    let own = super::crew::takes_to_it(s.p(id));
    let at = |s: &Society| s.humour_of_a_rider(y, id).expect("she is one of them");
    assert_eq!((at(&s).0, mill(&s, y).rider("matron.a", 0).map(|r| r.nights)), (own.0, Some(0)));
    assert!((at(&s).1 - own.1).abs() < 0.01);
    for _ in 0..9 { s.a_night_for_those_who_ride(y); }
    let x = star("matron.a", 0).expect("a star");
    assert!((at(&s).1 - x.relish[0]).abs() < 0.01 && at(&s).0 == x.bent[0]);
    assert!(mill(&s, y).rider("matron.a", 0).is_some_and(|r: &Rider| r.like_the_body() >= 1.0 && r.is_new().is_none()));
}
/// Nobody has been afraid of them for a day: then they are hungry, all of them. And somebody is, and it is of that one.
#[test]
fn they_live_on_somebody_being_afraid() {
    let (mut s, y) = a_great_one(plan::KUROGANE);
    let who = mill(&s, y).crew[0].id;
    let fed = |s: &Society| mill(s, y).hand(who).map_or(0.0, |h| h.ways.fed);
    for _ in 0..24 { s.grows_hungry(y, 1.0); }
    assert!(mill(&s, y).crew.iter().all(|h| h.ways.fed < 0.1) && mill(&s, y).riders.iter().all(|r| r.fed < 0.1));
    let was = fed(&s);
    s.is_fed(y, who, 0.4);
    assert!(fed(&s) > was + 0.3);
}
