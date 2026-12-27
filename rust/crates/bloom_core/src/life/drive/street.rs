//! The same in a real town, with real people in it: what stood there as a picture can be driven
//! off, somebody gets to where they were going, and whoever is run over is hurt and is seen to be.

use super::*;
use crate::civ::history::Kind as Size;
use crate::civ::style::*;
use crate::life::live::Live;
use crate::life::mind::{Errand, Goal};
use crate::life::person::{Deed, Id, PLAYER};
use crate::life::stage::Stage;
use crate::time::HOUR;
use crate::world::block::ASPHALT;
use crate::world::chunk::Store;
use crate::world::gen::Generator;
use crate::world::props::Prop;
use std::sync::Arc;

/// The middle of the largest place of a people, built, furnished and lived in.
fn town(culture: u8, kind: Size, hour: f32) -> Stage {
    let mut s = crate::life::society::tests::world(5);
    let land = s.land.clone();
    let p = land.history.living().filter(|p| p.culture == culture && p.kind == kind).max_by_key(|p| p.people).expect("such a place").clone();
    let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    for z in -4..=4 {
        for x in -4..=4 {
            store.insert(gen.column((p.x >> 5) + x, (p.z >> 5) + z));
        }
    }
    let t = s.clock.t + (hour - s.clock.hour()).rem_euclid(24.0) as f64 * HOUR;
    s.advance(t);
    let mut st = Stage::new(s, store);
    st.you.pos = Vec3::new(p.x as f32, land.level(p.x as f32, p.z as f32) + 25.0, p.z as f32);
    st.you.here = true;
    st
}
/// Everything on wheels that the builders laid down, as they left it.
fn laid(st: &Stage) -> Vec<Prop> {
    let (cx, cz) = ((st.you.pos.x as i32) >> 5, (st.you.pos.z as i32) >> 5);
    (-4..=4).flat_map(|z| (-4..=4).map(move |x| (cx + x, cz + z))).filter_map(|(x, z)| st.store.col(x, z)).flat_map(|c| c.read().wheels.clone()).collect()
}

#[test]
fn a_picture_of_a_car_becomes_one_car() {
    let mut st = town(METRO, Size::Capital, 10.0);
    let all = laid(&st);
    let kinds: std::collections::BTreeSet<u16> = all.iter().map(|q| q.kind).collect();
    println!("{} were laid down, of {} sorts", all.len(), kinds.len());
    assert!(all.len() > 12 && kinds.len() > 1);
    for _ in 0..30 {
        st.tick(0.05);
    }
    let near = |q: &&Prop| (q.pos[0] - st.you.pos.x).hypot(q.pos[2] - st.you.pos.z) < 105.0;
    let here: Vec<&Prop> = all.iter().filter(near).collect();
    assert!(here.len() > 4, "only {} near", here.len());
    for q in &here {
        let v = st.soc.fleet.get(q.id).unwrap_or_else(|| panic!("nothing came of {} at {:?}", q.kind, q.pos));
        assert!(v.placed && (v.pos - Vec3::from(q.pos)).length() < 14.0 || v.touched, "{} was put at {:?} and is at {}", v.title(), q.pos, v.pos);
    }
    // nothing of the kind is left among the furniture, and none of them stand in one another
    for z in -4..=4 {
        for x in -4..=4 {
            if let Some(c) = st.store.col(((st.you.pos.x as i32) >> 5) + x, ((st.you.pos.z as i32) >> 5) + z) {
                assert!(!c.read().props.iter().any(|q| is_vehicle(q.kind)));
            }
        }
    }
    let placed: Vec<&Vehicle> = st.soc.fleet.near.iter().filter_map(|i| st.soc.fleet.get(*i)).filter(|v| v.placed && v.crew == [0; 6]).collect();
    for (i, a) in placed.iter().enumerate() {
        for b in &placed[..i] {
            assert!((a.pos - b.pos).length() > 0.5, "{} and {} both stand at {}", a.title(), b.title(), a.pos);
        }
    }
    // take one away and break another up; write it all down, and open it again
    let (gone, moved) = (here[0].id, here[1].id);
    let v = st.soc.fleet.get_mut(moved).expect("it is there");
    (v.pos, v.touched, v.fuel) = (v.pos + Vec3::new(7.0, 0.0, 3.0), true, 0.37);
    let at = v.pos;
    st.soc.fleet.scrap(gone);
    let n = st.soc.fleet.all.len();
    let text = serde_json::to_string(&st.soc.fleet.ledger()).expect("written");
    let mut f = Fleet::restore(serde_json::from_str(&text).expect("read"));
    assert_eq!(f.all.len(), n);
    let v = f.get(moved).expect("still there");
    assert!((v.pos - at).length() < 0.01 && (v.fuel - 0.37).abs() < 1e-4);
    // the ground is laid out afresh, with the same pictures on it: nobody is fooled twice
    let q = here[1];
    assert_eq!(f.wake(q, &st.soc.land, &st.soc.people, &st.soc.lots, &st.soc.clock), Some(moved));
    assert!((f.get(moved).expect("still there").pos - at).length() < 0.01);
    assert_eq!(f.wake(here[0], &st.soc.land, &st.soc.people, &st.soc.lots, &st.soc.clock), None);
    assert_eq!(f.all.len(), n);
}

#[test]
fn somebody_drives_there_and_gets_out() {
    let mut st = town(METRO, Size::Capital, 10.0);
    st.tick(0.05);
    // somebody with a car by the kerb, and somewhere to go that is worth it
    let c = st.you.pos;
    let mine: Vec<(Vid, Id)> = st.soc.fleet.all.values().filter(|v| v.owner > PLAYER && v.spec().motor() && v.crew == [0; 6] && (v.pos.x - c.x).hypot(v.pos.z - c.z) < 60.0).map(|v| (v.id, v.owner)).collect();
    let lots = st.soc.land.towns[st.soc.land.town_at(c.x as i32, c.z as i32).expect("in it").place as usize].lots.len() as u16;
    let place = st.soc.land.town_at(c.x as i32, c.z as i32).expect("in it").place;
    let mut plan = None;
    'found: for (vid, who) in mine {
        let v = st.soc.fleet.get(vid).expect("listed");
        if !st.soc.fit_to_drive(who, v.make) || st.soc.fleet.trips.contains_key(&who) {
            continue;
        }
        let from = v.sits(0).0;
        for l in 0..lots {
            let to = st.soc.entry((place, l));
            let far = (to[0] - from.x).hypot(to[2] - from.z);
            if (90.0..150.0).contains(&far) && (to[0] - c.x).hypot(to[2] - c.z) < 95.0 && st.soc.land.stands((place, l)) {
                st.soc.p_mut(who).at = from.into();
                if st.soc.ride(who, from.into(), to, Goal::Shop, false).is_some_and(|r| r.1.id == vid) {
                    plan = Some((vid, who, l, to));
                    break 'found;
                }
            }
        }
    }
    let (vid, who, l, to) = plan.expect("nobody with a car has anywhere to go");
    let v = st.soc.fleet.get(vid).expect("listed");
    let (from, title) = (v.pos, v.title());
    // beside it, about to leave
    let at = v.pos + glam::Quat::from_rotation_y(v.yaw) * Vec3::new(-v.spec().half().x - 0.7, 0.1, 0.0);
    st.soc.drop_errand(who);
    if let Some(i) = st.at.remove(&who) {
        st.live[i] = None;
    }
    // (in sight, or the car would not be theirs to take: somebody is looking at it)
    st.soc.live.insert(who);
    let now = st.soc.clock.t;
    let arrive = now + st.soc.journey(who, at.into(), to, Goal::Shop, false);
    assert!(st.soc.fleet.trips.contains_key(&who));
    st.soc.set(who, Errand { goal: Goal::Shop, lot: Some((place, l)), spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + 2.0 * HOUR, from: at.into(), to, why: "a trial".into(), task: 0, haste: false });
    st.soc.live.remove(&who);
    st.embody(who);
    let at = st.get(who).expect("they are there").pos;
    let (mut drove, mut was, mut top) = (0.0f32, at, 0.0f32);
    let mut done = false;
    for i in 0..20 * 300 {
        st.tick(0.05);
        st.events.clear();
        let Some(a) = st.get(who) else { panic!("{} has gone from the stage after {:.0} s, {drove:.0} m driven", title, i as f32 * 0.05) };
        let step = (a.pos - was).length();
        assert!(step < 2.6, "from {was} to {} in one step", a.pos);
        if a.ride.is_some() {
            drove += step;
            top = top.max(st.soc.fleet.get(vid).map_or(0.0, |v| v.m.speed()));
        }
        was = a.pos;
        if std::env::var("TALK").is_ok() && i % 100 == 0 {
            let v = st.soc.fleet.get(vid);
            let a = v.and_then(|v| v.auto.as_ref());
            println!("{:5.1} at {:.1} v {:.1} {:?} corner {:?} of {:?}", i as f32 * 0.05, was, v.map_or(0.0, |v| v.m.speed()), a.map(|a| (a.why, a.limit)), a.map(|a| a.i), a.map(|a| a.line.iter().skip(a.i).take(6).map(|l| l.0.round()).collect::<Vec<_>>()));
        }
        if drove > 40.0 && a.ride.is_none() && (a.pos.x - to[0]).hypot(a.pos.z - to[2]) < 9.0 {
            done = true;
            println!("{} went {drove:.0} m in the {title} in {:.0} s, at most {:.0} km/h", st.soc.p(who).name(), i as f32 * 0.05, top * 3.6);
            break;
        }
        // (whoever looks on hangs in the air above it)
        st.you.pos = Vec3::new(was.x, was.y + 25.0, was.z);
    }
    assert!(done, "{drove:.0} m driven, at {was}, and it was to be {to:?}");
    let v = st.soc.fleet.get(vid).expect("still there");
    assert!((v.pos - from).length() > 40.0 && v.crew[0] == 0 && (v.pos.x - to[0]).hypot(v.pos.z - to[2]) < 75.0, "it stands at {}", v.pos);
    assert!(v.fuel < 1.0 && v.touched);
}

/// A road on a plain, and some of the people of the world standing on it.
fn road_with(n: usize, at: impl Fn(usize) -> (Vec3, f32)) -> (Stage, Vec<Id>) {
    let store: Store = super::tests::yard(ASPHALT, |_, _| vec![]);
    let mut st = Stage::new(crate::life::society::tests::world(5), Arc::new(store));
    st.you.pos = Vec3::new(0.5, 89.0, -10.0);
    st.you.here = true;
    // somebody has to be at the wheel
    let me = (20..6000).find(|i| st.soc.p(*i).alive() && st.soc.p(*i).adult(&st.soc.clock) && !st.soc.p(*i).role.law()).expect("somebody");
    let me = crate::life::person::Person { id: PLAYER, ties: vec![], memory: Default::default(), ..st.soc.p(me).clone() };
    st.soc.people[PLAYER as usize] = me;
    let v: Vec<Id> = (20..6000).filter(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&st.soc.clock) && p.body.gait() > 0.9 && !p.role.law() && p.culture != 9 }).take(n).collect();
    for (i, id) in v.iter().enumerate() {
        let (p, yaw) = at(i);
        let k = st.live.len();
        st.soc.live.insert(*id);
        st.soc.p_mut(*id).at = p.into();
        let mut a = Live::new(*id, p, yaw, 1.6, 3 + i as u64);
        // (taken up with something else, over there)
        a.react = crate::life::live::React::Gawk { at: p + crate::life::live::dir_of(yaw) * 20.0, who: 0, t: 60.0 };
        st.live.push(Some(Box::new(a)));
        st.at.insert(*id, k);
    }
    (st, v)
}
fn drives_down_it(st: &mut Stage, make: Make, z: f32, speed: f32) -> Vid {
    let id = st.soc.fleet.number();
    let mut v = Vehicle::new(id, make, METRO, 2, 7, Vec3::new(0.5, 64.0, z), 0.0);
    (v.owner, v.touched, v.fuel) = (PLAYER, true, 1.0);
    st.soc.fleet.put(v);
    st.tick(0.05);
    st.take_seat(PLAYER, id, 0);
    st.you.drive = Some(Want { gas: 1.0, ..Default::default() });
    let v = st.soc.fleet.get_mut(id).expect("just made");
    v.m.vel = Vec3::new(0.0, 0.0, -speed);
    v.on = true;
    id
}

#[test]
fn whoever_is_run_over_is_hurt_and_somebody_saw_it() {
    // four abreast with their backs to it, and two on the pavement looking on
    let (mut st, who) = road_with(6, |i| if i < 4 { (Vec3::new(-0.9 + i as f32 * 0.9, 64.0, -30.0), 0.0) } else { (Vec3::new(if i == 4 { 6.5 } else { -6.0 }, 64.0, -27.0), if i == 4 { 1.57 } else { -1.57 }) });
    let id = drives_down_it(&mut st, Make::Estate, -20.0, 18.0);
    let before: Vec<f32> = who.iter().map(|i| st.soc.p(*i).body.health()).collect();
    let mut loud = false;
    for k in 0..80 {
        st.tick(0.05);
        if std::env::var("TALK").is_ok() && k % 8 == 0 {
            let v = st.soc.fleet.get(id).expect("there it is");
            println!("{:.1} {:.1} {:?}", v.pos, v.m.vel, who.iter().filter_map(|i| st.get(*i)).map(|a| (a.pos * 10.0).round() / 10.0).collect::<Vec<_>>());
        }
        loud |= st.events.iter().any(|e| matches!(e, crate::life::stage::Event::Sound { name: "crash", .. }));
        st.events.clear();
    }
    let hurt: Vec<Id> = who[..4].iter().zip(&before).filter(|(i, b)| st.soc.p(**i).body.health() < **b - 4.0 || !st.soc.p(**i).alive()).map(|(i, _)| *i).collect();
    assert!(!hurt.is_empty() && loud, "nobody was hurt: {before:?}");
    for i in &who[4..] {
        assert!((st.soc.p(*i).body.health() - before[who.iter().position(|w| w == i).expect("one of them")]).abs() < 3.0, "the pavement is no safe place");
    }
    let knows = |i: &Id| st.soc.p(*i).memory.iter().any(|m| m.by == PLAYER && hurt.contains(&m.to) && matches!(m.act, Deed::Hit | Deed::Killed));
    assert!(who[4..].iter().any(knows), "and nobody saw a thing");
    let v = st.soc.fleet.get(id).expect("there it is");
    assert!(v.blood > 0.0 || v.harm.front > 0.0, "not a mark on it");
}

#[test]
fn people_get_out_of_the_way_when_they_can() {
    // it comes from afar, slowly, and they are looking at it
    let mut struck = 0;
    let (mut st, who) = road_with(5, |i| (Vec3::new(-1.2 + i as f32 * 0.7, 64.0, -60.0 - i as f32 * 4.0), std::f32::consts::PI));
    drives_down_it(&mut st, Make::City, 10.0, 8.0);
    st.you.drive = Some(Want { gas: 0.25, ..Default::default() });
    let before: Vec<f32> = who.iter().map(|i| st.soc.p(*i).body.health()).collect();
    for _ in 0..20 * 12 {
        st.tick(0.05);
        st.events.clear();
    }
    for (i, b) in who.iter().zip(&before) {
        struck += (st.soc.p(*i).body.health() < b - 6.0) as usize;
    }
    assert!(struck <= 1, "{struck} of five stood there and waited for it");
}

#[test]
fn no_child_is_let_near_an_engine() {
    let mut s = crate::life::society::tests::world(5);
    let kids: Vec<Id> = s.people.iter().filter(|p| p.id > PLAYER && p.alive() && !p.adult(&s.clock)).map(|p| p.id).collect();
    assert!(kids.len() > 100);
    for id in &kids {
        for m in Make::ALL.iter().filter(|m| m.spec().motor()) {
            assert!(!s.fit_to_drive(*id, *m), "{} at {} in a {}", s.p(*id).name(), s.p(*id).age(&s.clock), m.spec().name);
        }
    }
    // not even in one of their own
    let id = kids[7];
    let (k, at) = (s.fleet.number(), Vec3::from(s.p(id).at));
    let mut v = Vehicle::new(k, Make::City, METRO, 2, 7, at, 0.0);
    v.owner = id;
    s.fleet.put(v);
    let to = [at.x + 150.0, at.y, at.z];
    assert!(s.ride(id, at.into(), to, Goal::Play, false).is_none_or(|r| r.1.id != k));
    // nor the player, before that birthday
    let (mut st, _) = road_with(0, |_| (Vec3::ZERO, 0.0));
    let now = st.soc.clock.t;
    st.soc.p_mut(PLAYER).born = now - 15.0 * st.soc.clock.year_days() as f64 * crate::time::DAY;
    let id = st.soc.fleet.number();
    let mut v = Vehicle::new(id, Make::City, METRO, 2, 7, Vec3::new(0.5, 64.0, 0.0), 0.0);
    v.owner = PLAYER;
    st.soc.fleet.put(v);
    st.tick(0.05);
    st.you.eye = Vec3::new(-2.0, 65.5, 0.0);
    let _ = st.with_vehicle(crate::life::hands::Verb::Board, id, Side::Seat(0));
    assert!(st.ridden().is_none());
}

#[test]
fn an_ambulance_comes() {
    let mut s = crate::life::society::tests::world(5);
    let home = s.fleet.all.values().filter(|v| v.make == Make::Ambulance).find_map(|v| v.house).expect("somebody has one");
    let t = s.clock.t + (11.0 - s.clock.hour()).rem_euclid(24.0) as f64 * HOUR;
    s.advance(t);
    let who = s.people.iter().filter(|p| p.id > PLAYER && p.alive() && p.town == home.0 && p.adult(&s.clock) && p.post.is_none_or(|w| (w.town, w.lot) != home)).map(|p| p.id).collect::<Vec<_>>();
    let by = *who.iter().find(|i| s.p(**i).bag.count(crate::life::item::HANDSET) > 0).expect("somebody with a handset");
    // hurt, and a long way from the hospital
    let door = Vec3::from(s.entry(home));
    let hurt = *who.iter().filter(|i| **i != by && (Vec3::from(s.whereabouts(**i)) - door).length() > 170.0).min_by(|a, b| (Vec3::from(s.whereabouts(**a)) - door).length().total_cmp(&(Vec3::from(s.whereabouts(**b)) - door).length())).expect("somebody else");
    let med = s.p_mut(hurt).pheno().med.clone();
    let mut r = crate::rng::Rng::new(4);
    for _ in 0..3 {
        s.p_mut(hurt).body.strike(crate::life::med::Part::Chest, crate::life::item::How::Edge, 30.0, 0.0, &med, &mut r);
    }
    let bad = s.p(hurt).body.plight();
    assert!(bad > 0.05, "a scratch: {bad}");
    let at = s.whereabouts(hurt);
    let medic = s.ring_medic(by, hurt, at).expect("nobody comes");
    assert!(s.errands[medic as usize].as_ref().is_some_and(|e| e.haste && e.with == hurt));
    let rides = s.fleet.trips.get(&medic).map(|t| s.fleet.get(t.id).map(|v| v.make));
    println!("{} the {} comes in {rides:?}, {:.0} min", s.p(medic).name(), s.p(medic).role.title(), s.fleet.calls[0].due - s.clock.t);
    assert_eq!(rides, Some(Some(Make::Ambulance)));
    assert!(s.ring_medic(by, hurt, at).is_none(), "one is enough");
    let due = s.fleet.calls[0].due;
    s.drop_errand(hurt);
    s.p_mut(hurt).at = at;
    s.set(hurt, Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: s.clock.t, arrive: s.clock.t, until: due + HOUR, from: at, to: at, why: "cannot get up".into(), task: 0, haste: false });
    while s.clock.t < due + 0.2 * HOUR {
        let t = s.clock.t + 2.0;
        s.advance(t);
    }
    assert!(s.fleet.calls.is_empty(), "still under way");
    assert!(s.p(medic).memory.iter().chain(s.p(hurt).memory.iter()).any(|m| m.act == Deed::Healed && m.to == hurt), "nobody was looked after");
}

#[test]
fn a_hundred_parked_cost_nothing() {
    let (mut st, _) = road_with(0, |_| (Vec3::ZERO, 0.0));
    let all: Vec<Make> = Make::ALL.iter().copied().filter(|m| !m.spec().floats()).collect();
    for i in 0..100 {
        let id = st.soc.fleet.number();
        let mut v = Vehicle::new(id, all[i % all.len()], METRO, (i % 5) as u8, i as u32, Vec3::new((i % 10) as f32 * 7.0 - 31.0, 64.0, (i / 10) as f32 * 8.0 - 50.0), 0.3 * i as f32);
        v.touched = true;
        st.soc.fleet.put(v);
    }
    for _ in 0..200 {
        st.tick(0.05);
    }
    assert!(st.soc.fleet.near.len() >= 100);
    // (half of the steps, and the quicker half: the machine this is tried on has other things to do)
    let mut v: Vec<f32> = (0..200).map(|_| { st.tick(0.05); st.laps.now[9] }).collect();
    v.sort_by(f32::total_cmp);
    println!("a hundred parked: {:.4} ms a step, {:.3} at worst", v[100], v[199]);
    assert!(v[100] < 0.4, "{} ms a step for standing about", v[100]);
}
