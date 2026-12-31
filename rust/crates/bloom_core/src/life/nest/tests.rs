use super::*;
use crate::civ::history::Kind as Size;
use crate::life::person::PLAYER;
use crate::life::society::tests::world;
use crate::time::{DAY, HOUR};

/// A world with one nest in it, near a town of some size.
pub fn with_a_nest(seed: u64) -> (Society, u16, u16) {
    let mut s = world(seed);
    let mut near: Vec<(usize, u16)> = s.land.history.living().filter(|p| p.culture < 9 && !p.kept() && matches!(p.kind, Size::Town | Size::Village)).map(|p| (s.towns[p.id as usize].folk.len(), p.id)).collect();
    near.sort_by_key(|n| std::cmp::Reverse(n.0));
    for (_, t) in near {
        if let Some(n) = s.found_nest(t, 60.0, 0.3, crate::civ::own::nest::site::OFF, None) { return (s, n, t) }
    }
    panic!("nowhere for a nest in all of world {seed}")
}

/// It lies near a town, where nobody there can see it or hardly, on dry ground of its own; and everybody has it on their map from the first day, but nobody has been there.
#[test]
fn it_lies_near_a_town_and_out_of_sight() {
    let (s, n, t) = with_a_nest(5);
    let (p, q) = (&s.land.history.places[n as usize], &s.land.history.places[t as usize]);
    let far = ((p.x - q.x) as f32).hypot((p.z - q.z) as f32) - s.land.towns[t as usize].radius;
    assert!((100.0..560.0).contains(&far), "{far} m off");
    assert!(p.kind == Size::Nest && s.land.towns[n as usize].lots.len() == 1 && s.land.stands((n, 0)));
    assert!(s.land.towns[n as usize].lots[0].stand.y > 62, "it would be under the sea");
    assert_eq!(s.bearings.of(n), crate::life::bearings::Ken::Told);
    assert_eq!(crate::life::bearings::sort_of(&s.land, n as usize, 30).0, crate::life::bearings::Sort::Nest);
    // (no house of anybody's is in the way)
    assert!(s.land.history.places.iter().filter(|o| o.id != n).all(|o| ((o.x - p.x) as f32).hypot((o.z - p.z) as f32) > s.land.towns[o.id as usize].radius + 60.0));
}

/// A fifth to two fifths of it is full, of women who are grown and were not expecting anything, each in a place of their own; and there are cuckoos of every sort.
#[test]
fn it_holds_some_already() {
    let (s, n, _) = with_a_nest(5);
    let nest = s.nest(n).expect("there");
    let room = plan().room();
    assert!((room / 5..=room * 2 / 5).contains(&nest.held.len()), "{} of {room}", nest.held.len());
    let mut at = vec![];
    for (id, h) in &nest.held {
        let p = s.p(*id);
        assert!(p.alive() && !p.male && p.adult(&s.clock) && p.expecting.is_none() && !p.made() && p.role == Role::Stock && p.town == n, "{}", p.name());
        assert!(p.fast == Some(By::Nest(n, *id)) && !at.contains(&h.at), "{} shares {:?} with somebody", p.name(), h.at);
        assert!(p.bag.iter().next().is_none() && p.coins == 0.0, "{} still has {:?}", p.name(), p.bag);
        let seat = s.nest_seat(n, *id, 0.0).expect("somewhere");
        assert!(seat.at.is_finite() && seat.how.tilt.is_normalized());
        at.push(h.at);
    }
    for c in Caste::ALL { assert!(s.people.iter().any(|p| p.town == n && p.cuckoo.as_ref().is_some_and(|k| k.caste == c)), "no {}", c.name()); }
    // (some of them are missed by somebody who is still there)
    assert!(nest.held.keys().filter(|i| s.p(**i).ties.iter().any(|t| t.who > PLAYER && s.p(t.who).alive() && s.p(t.who).role != Role::Stock)).count() > nest.held.len() / 3);
}

/// Everything in it goes on: people are taken off the rail, made into something, carried to where that is, and taken out of it again; nobody is lost in it, nobody is in two places, and nobody goes through a wall.
#[test]
fn it_goes_on() {
    let (mut s, n, _) = with_a_nest(5);
    let nest = s.nest_mut(n).expect("there");
    // (somebody stands at every desk)
    nest.manned = u32::MAX;
    let who: Vec<Id> = nest.held.keys().copied().collect();
    let mut r = Rng::new(9);
    let mut haps = vec![];
    let mut was: std::collections::HashMap<Id, glam::Vec3> = Default::default();
    let (mut worst, mut fast) = (0.0f32, None);
    for i in 0..24_000 {
        nest.step(0.1, &mut r, &mut haps);
        if i % 5 == 0 { continue }
        for id in &who {
            let h = nest.holds(*id, 0.0).expect("somewhere");
            let p = h.at.transform_point3(glam::Vec3::Y * 0.92);
            if let Some(w) = was.insert(*id, p) {
                let v = (p - w).length() / if i % 5 == 1 { 0.2 } else { 0.1 };
                if v > worst { (worst, fast) = (v, Some((*id, nest.held[id].clone(), w, p, i))); }
            }
        }
    }
    assert!(worst < 7.0, "somebody goes {worst} m/s: {fast:?}");
    let count = |f: fn(&Hap) -> bool| haps.iter().filter(|h| f(h)).count();
    let (made, undone, sat, stones) = (count(|h| matches!(h, Hap::Formed(..))), count(|h| matches!(h, Hap::Undone(_))), count(|h| matches!(h, Hap::Seated(..))), nest.stock.stones);
    eprintln!("in forty minutes {made} made, {undone} undone, {sat} put in their place, {stones} stones, {:?}", nest.stock);
    assert!(made > 45 && undone > 30 && sat > 45, "{made} made, {undone} undone, {sat} seated");
    // every one of its machines has had somebody in it, but for those that only the newly come go through
    for w in Works::ALL { if !matches!(w, Works::Count | Works::Table) { assert!(nest.benches[w as usize].runs > 0, "nobody has been in the {}", w.name()); } }
    assert!(nest.held.len() == who.len());
    let mut at: Vec<At> = nest.held.values().map(|h| h.at).collect();
    let all = at.len();
    at.dedup_by(|a, b| a == b);
    for (i, a) in at.iter().enumerate() { assert!(!at[..i].contains(a), "two of them are {a:?}"); }
    assert_eq!(at.len(), all);
    assert!(nest.stock.air > 0.4 && nest.stock.heat > 0.4 && nest.stock.light > 0.4 && nest.stock.cord > 0.0 && stones > 0);
}
/// Whoever has just been fetched is in a cage, is read, has everything taken from them, and hangs on the rail before long.
#[test]
fn somebody_who_has_just_come() {
    let (mut s, n, t) = with_a_nest(5);
    let id = s.towns[t as usize].folk.iter().copied().find(|i| s.has_a_line(*i)).expect("somebody");
    s.p_mut(id).bag.give(crate::life::item::RUBY, 2);
    let mut r = Rng::new(4);
    let now = s.clock.t;
    let _ = now;
    s.is_brought_in(n, id, At::Loose);
    s.is_caught(n, id, glam::Vec3::new(48.0, 1.0, 20.0));
    assert!(s.nest(n).expect("n").coffers.iter().any(|b| b.count(crate::life::item::RUBY) >= 2), "nobody has put her things by");
    assert!(matches!(s.nest(n).expect("n").held[&id].at, At::Fetched(..)));
    let mut seen = vec![];
    let mut led = 0;
    for _ in 0..560 {
        let to = s.clock.t + 12.5 * s.pace as f64;
        s.advance(to);
        led += s.towns[n as usize].folk.iter().any(|i| s.p(*i).cuckoo.as_ref().is_some_and(|c| c.duty == Duty::Lead(id))) as u32;
        let at = s.nest(n).expect("n").held[&id].at;
        let k = match at { At::Fetched(..) => "yard", At::Seat(Form::Caged, _) => "cage", At::Led(..) => "lead", At::In(Works::Count) => "count", At::In(Works::Table) => "table", At::On(_) => "bearer", At::In(Works::Hang) => "hang", At::Rack(_) => "rail", _ => "more" };
        if seen.last() != Some(&k) {
            seen.push(k);
            // (as long as there is somebody hanging about, those in the yard are left there for days: she has been there for days)
            if k == "cage" { s.nest_mut(n).expect("n").held.get_mut(&id).expect("she").since -= 90_000.0; }
        }
        if k == "more" { break }
    }
    assert!(led > 3, "nobody has led her");
    for k in ["yard", "cage", "lead", "count", "table", "bearer", "hang", "rail"] { assert!(seen.contains(&k), "never on the {k}: {seen:?}"); }
    let h = &s.nest(n).expect("n").held[&id];
    assert!(h.read && h.bare && s.p(id).bag.iter().next().is_none(), "she still has {:?}", s.p(id).bag);
}
/// If those who breathe for it are taken away it gets slow; and if its heart is, it all but stops.
#[test]
fn it_lives_on_those_it_has() {
    let (mut s, n, _) = with_a_nest(5);
    let nest = s.nest_mut(n).expect("there");
    let mut r = Rng::new(9);
    for _ in 0..400 { nest.step(0.5, &mut r, &mut vec![]); }
    let q = nest.quick();
    assert!(q > 0.7, "{q}");
    let of = |n: &Nest, f: Form| n.held.iter().filter(|h| matches!(h.1.at, At::Seat(g, _) if g == f)).map(|h| *h.0).collect::<Vec<_>>();
    for id in of(nest, Form::Reeded) { nest.held.remove(&id); }
    nest.desk.want[Form::Reeded as usize] = 0.0;
    for _ in 0..200 { nest.step(0.5, &mut r, &mut vec![]); }
    let slow = nest.quick();
    assert!(slow < q * 0.75, "{slow} after {q}");
    for id in of(nest, Form::Hearted) { nest.held.remove(&id); }
    assert!(nest.quick() < 0.25);
}
/// It does not cost anybody anything who is somewhere else.
#[test]
fn it_is_cheap_to_have() {
    let (mut s, n, _) = with_a_nest(5);
    let nest = s.nest_mut(n).expect("there");
    let mut r = Rng::new(9);
    let t = std::time::Instant::now();
    for _ in 0..1000 { nest.step(4.0, &mut r, &mut vec![]); }
    let each = t.elapsed().as_secs_f64() * 1e6 / 1000.0;
    eprintln!("a step takes {each:.0} us with {} people", nest.held.len());
    assert!(each < 2500.0);
    // a day of it, as it goes by in the world
    let t = std::time::Instant::now();
    let to = s.clock.t + DAY;
    s.the_nests_go_on(to);
    eprintln!("and a day {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    let _ = HOUR;
}
/// They find something to do by themselves, each of them what is theirs to do: machines, guard, rounds, the tables, the book, the chart; they sleep, get warm, play, and put their heads together. And wherever one of them
/// is said to be on the way there is a floor under it, and nothing in its way.
#[test]
fn they_find_something_to_do() {
    let (mut s, n, _) = with_a_nest(5);
    let brood: Vec<Id> = s.towns[n as usize].folk.iter().copied().filter(|i| s.p(*i).hatched()).collect();
    let mut did: std::collections::BTreeMap<String, u32> = Default::default();
    let mut by: std::collections::HashMap<Id, std::collections::BTreeSet<String>> = Default::default();
    let room = s.nest_room(n).expect("a room").inverse();
    let (mut full, mut at_it) = (0u32, 0u32);
    let mut runs: std::collections::BTreeMap<String, [u32; 2]> = Default::default();
    for _ in 0..720 {
        let to = s.clock.t + 4.0;
        s.advance(to);
        {
            let q = s.nest(n).expect("n");
            // (whoever is done with only waits there for a bearer, and nobody has to stand by for that)
            let v = q.benches.iter().enumerate().filter(|b| b.1.who.is_some() && b.1.on && if b.1.back { b.1.t > 0.1 } else { b.1.t < 0.9 }).map(|b| q.manned >> b.0 & 1);
            for m in v { full += 1; at_it += m; }
            for w in Works::ALL { let b = &q.benches[w as usize]; if b.who.is_some() { runs.entry(format!("{w:?}")).or_insert([0u32; 2])[(q.manned >> w as u32 & 1) as usize] += 1; } }
        }
        for id in &brood {
            // (whoever is out of the gate is somewhere else)
            if s.p(*id).cuckoo.as_ref().is_some_and(|c| c.out.is_some()) { *did.entry("Out".into()).or_default() += 1; continue }
            let d = s.p(*id).cuckoo.as_ref().expect("one").duty;
            let k = format!("{d:?}").split('(').next().unwrap_or("").to_string();
            *did.entry(k.clone()).or_default() += 1;
            by.entry(*id).or_default().insert(k);
            let p = room.transform_point3(glam::Vec3::from(s.whereabouts(*id)));
            assert!(p.x > -2.0 && p.x < 98.0 && p.z > -12.0 && p.z < 114.0 && p.y > -54.0 && p.y < 8.0, "{} is at {p} for {d:?}", s.p(*id).given);
        }
    }
    eprintln!("{did:?}");
    for k in ["Hand", "Post", "Round", "Table", "Book", "Chart", "Rest", "Warm", "Play", "Speak"] { assert!(did.get(k).copied().unwrap_or(0) > 20, "hardly anybody ever does {k}: {did:?}"); }
    // (nobody does only one thing)
    assert!(by.values().all(|v| v.len() >= 2) && by.values().map(|v| v.len()).sum::<usize>() > by.len() * 9 / 2, "{by:?}");
    // machines with somebody in them have somebody at the desk a good deal of the time (there are more machines than wrights)
    eprintln!("{full} times somebody was in a machine, and {at_it} times somebody stood by it; without, and with: {runs:?}");
    assert!(at_it as f32 > full as f32 * 0.17, "{at_it} of {full}");
}
/// The house gets to know that somebody is there who has no number, sends somebody, and forgets them again; and whoever gets out at the gate goes home to where she lived.
#[test]
fn it_looks_for_whoever_is_loose() {
    let (mut s, n, t) = with_a_nest(5);
    let id = s.towns[t as usize].folk.iter().copied().find(|i| s.has_a_line(*i) && s.p(*i).home.is_some()).expect("somebody");
    let (home, was) = (s.p(id).home, s.p(id).role);
    s.is_brought_in(n, id, At::Seat(Form::Caged, 0));
    assert!(s.p(id).role == Role::Stock && s.p(id).home.is_none() && s.p(id).fast.is_some());
    assert_eq!(s.is_loose(id), Some(n));
    assert!(s.p(id).fast.is_none() && s.is_a_stranger_to(n, id));
    let nest = s.nest_mut(n).expect("n");
    assert!(!nest.has_a_sign_of(id, glam::Vec3::new(48.0, -37.0, 40.0), 0.3) && nest.has_a_sign_of(id, glam::Vec3::new(48.0, -37.0, 41.0), 0.3));
    for _ in 0..80 { nest.time += 1.0; nest.forgets(1.0); }
    assert!(nest.sought.is_empty() && nest.alarm < 0.2, "{:?}", nest.sought);
    s.is_out_of_there(id, PLAYER);
    let p = s.p(id);
    assert!(p.home == home && p.role == was && p.town == t && s.nest_of(id).is_none(), "{:?} {:?}", p.home, p.role);
    assert!(p.memory.iter().any(|m| m.act == Deed::Saved && m.by == PLAYER));
}
/// Whoever is sent for by name is fetched: it rises, it takes her, and it brings her back; and whoever they have no use for they leave alone.
#[test]
fn it_fetches_whom_it_is_sent_for() {
    let (mut s, n, t) = with_a_nest(5);
    let her = s.towns[t as usize].folk.iter().copied().find(|i| s.has_a_line(*i)).expect("somebody");
    let him = s.towns[t as usize].folk.iter().copied().find(|i| s.p(*i).male && s.p(*i).adult(&s.clock)).expect("him");
    let kid = s.people.iter().skip(2).find(|p| p.alive() && !p.male && !p.adult(&s.clock)).map(|p| p.id).expect("a child");
    for no in [him, kid] { assert!(s.sends_the_craft(n, vec![no], true).is_err()); }
    s.sends_the_craft(n, vec![her], true).expect("it goes");
    let mut legs = vec![];
    for _ in 0..4000 {
        let to = s.clock.t + 0.5 * s.pace as f64;
        s.advance(to);
        let l = s.nest(n).expect("n").craft.leg;
        if legs.last() != Some(&l) { legs.push(l); }
        if s.nest(n).expect("n").held.get(&her).is_some_and(|h| matches!(h.at, At::Seat(Form::Caged, _))) { break }
    }
    use super::craft::Leg;
    for l in [Leg::Rise, Leg::Fly, Leg::Seek, Leg::Lift, Leg::Back, Leg::Land, Leg::Empty] { assert!(legs.contains(&l), "never {l:?}: {legs:?}"); }
    let h = s.nest(n).expect("n").held.get(&her).cloned().expect("she is not there");
    assert!(matches!(h.at, At::Seat(Form::Caged, _)), "{h:?}");
}
/// Whoever has a helmet on is walked about by it: to the racks and to the machines that have run out of something, with husks to the fire and with stones up into the store. A machine that nobody brings anything creeps; and
/// on none of these ways is there a wall.
#[test]
fn whoever_has_a_helmet_on_is_walked_about() {
    use super::toil::Load;
    let (mut s, n, _) = with_a_nest(5);
    let mut r = Rng::new(3);
    let nest = s.nest_mut(n).expect("there");
    let first = plan().store.len();
    for b in &mut nest.benches { b.parts = 0.1; }
    nest.coffers[first].give(crate::life::item::LODE, 40);
    let below = |n: &Nest| n.coffers.iter().skip(first).map(|b| b.count(crate::life::item::LODE)).sum::<u32>();
    let mut seen = std::collections::BTreeSet::new();
    let mut far = 0.0f32;
    let mut was: std::collections::HashMap<Id, glam::Vec3> = Default::default();
    for _ in 0..4800 {
        nest.step(0.25, &mut r, &mut vec![]);
        for (id, q) in &nest.toil {
            seen.insert((match q.what { Load::Parts(_) => "parts", Load::Husks => "husks", Load::Stones(_) => "stones" }, q.leg));
            let at = glam::Vec3::from(nest.holds(*id, 0.0).expect("somewhere").at.translation);
            // (she goes there: she is not put there)
            if let Some(p) = was.insert(*id, at) { let d = p.distance(at); assert!(d < 1.2, "{} m in a quarter of a second at {at}", d); far += d; }
        }
        was.retain(|id, _| nest.toil.contains_key(id));
    }
    assert!(far > 400.0, "they have gone {far} m altogether");
    for what in ["parts", "husks", "stones"] { assert!(seen.contains(&(what, 2)), "nobody has carried any {what}: {seen:?}"); }
    assert!(nest.benches.iter().map(|b| b.parts).sum::<f32>() / nest.benches.len() as f32 > 0.35, "{:?}", nest.benches.iter().map(|b| b.parts).collect::<Vec<_>>());
    assert!(nest.coffers.iter().take(first).any(|b| b.count(crate::life::item::LODE) >= 6), "no stones have come up into the store; {} lie below", below(nest));
    // ---- if somebody gets the helmets off them, nothing is brought any more
    let v: Vec<Id> = nest.toil.keys().copied().collect();
    let stones = nest.stones() + nest.toil.values().map(|q| q.n as u32).sum::<u32>();
    for id in nest.held.iter().filter(|h| h.1.form == Some(Form::Helmed)).map(|h| *h.0).collect::<Vec<_>>() { nest.held.remove(&id); }
    nest.desk.want[Form::Helmed as usize] = 0.0;
    nest.desk.belt = 0.0;
    nest.step(0.25, &mut r, &mut vec![]);
    assert!(!v.is_empty() && nest.toil.is_empty());
    assert_eq!(nest.stones(), stones, "what they had in their arms is gone");
    // ---- and there is a floor under every one of their ways, and nothing across it
    let bad = crate::civ::own::nest::faults::carrying(&crate::civ::own::nest::faults::drawn(5));
    assert!(bad.is_empty(), "{} of them: {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}
/// Before one's eyes: whoever lies in wait gets up when somebody comes by at night and by herself, comes as near as he can, throws his cord, and leads her away on it; she goes behind him, and she is one of the nest's from then on.
#[test]
fn whoever_lies_in_wait_takes_who_comes_by() {
    use super::sortie::{Leg, Sortie};
    use crate::life::ropes::tests::floor;
    use crate::life::stage::Stage;
    use glam::Vec3;
    let (mut s, n, t) = with_a_nest(5);
    let mut r = Rng::new(11);
    let her = s.towns[t as usize].folk.iter().copied().find(|i| s.has_a_line(*i) && !s.p(*i).role.armed()).expect("somebody");
    let night = (s.clock.t / DAY).floor() * DAY + 23.0 * HOUR;
    s.clock.t = night;
    let (a, b) = (Vec3::new(5.0, 64.0, 8.0), Vec3::new(23.0, 64.0, 8.0));
    let him = s.hatch(Caste::Drover, n, a.to_array(), &mut r);
    s.p_mut(him).cuckoo.as_mut().expect("one").out = Some(Box::new(Sortie { leg: Leg::Lurks, to: t, mark: 0, since: night, met: 0, tries: 0 }));
    let mut st = Stage::new(s, floor());
    st.put_here(him, a);
    st.put_here(her, b);
    st.you.here = false;
    let mut at = vec![];
    for i in 0..20 * 150 {
        st.tick(0.05);
        // (she stays about there: she has something to do)
        if st.soc.p(her).fast.is_none() { if let Some(q) = st.get_mut(her) { if i % 20 == 0 && q.pos.distance(b) > 3.0 && q.react.is_none() { q.pos = b; } } }
        if let Some(h) = st.soc.nest(n).expect("n").held.get(&her) { at.push(h.at); if at.len() > 20 * 6 { break } }
        assert!(st.soc.p(him).alive() && st.get(him).is_some(), "he is gone after {} s", i / 20);
    }
    let leg = st.soc.p(him).cuckoo.as_ref().and_then(|c| c.out.as_ref()).map(|o| o.leg);
    assert!(at.first().is_some_and(|q| *q == At::Walked(him)), "{at:?}; he is at {:?} for {leg:?}, {:?}", st.get(him).map(|a| a.pos), st.get(her).map(|a| (a.pos, a.react)));
    assert_eq!(leg, Some(Leg::Brings));
    let (p, q) = (st.get(him).expect("him").pos, st.get(her).expect("her").pos);
    assert!(p.distance(q) < 6.0, "she is {} m behind him", p.distance(q));
    assert!(st.soc.p(her).role == Role::Stock && st.soc.p(her).fast.is_some());
}
