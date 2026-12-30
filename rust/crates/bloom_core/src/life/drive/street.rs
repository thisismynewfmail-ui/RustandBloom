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
use crate::world::block::COBBLE;
use crate::world::chunk::Store;
use crate::world::gen::Generator;
use crate::world::props::Prop;
use glam::Vec2;
use std::sync::Arc;

/// The largest place of a people, built, furnished and lived in, seen from above: where most of what
/// people own stands, or (`laid`) where the plan of the streets has most to put down.
fn town(culture: u8, kind: Size, hour: f32, laid: bool) -> Stage {
    let mut s = crate::life::society::tests::world(5);
    let land = s.land.clone();
    let p = land.history.living().filter(|p| p.culture == culture && p.kind == kind).max_by_key(|p| p.people).expect("such a place").clone();
    let all: Vec<Vec2> = if laid {
        land.town_at(p.x, p.z).expect("it has a plan").kit.iter().filter(|q| is_vehicle(q.0)).map(|q| Vec2::new(q.1, q.2)).collect()
    } else {
        s.fleet.all.values().filter(|v| v.owner > PLAYER && s.p(v.owner).town == p.id).map(|v| Vec2::new(v.pos.x, v.pos.z)).collect()
    };
    let mid = all.iter().copied().max_by_key(|a| all.iter().filter(|b| (**b - *a).length() < 60.0).count()).unwrap_or(Vec2::new(p.x as f32, p.z as f32));
    let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    for z in -4..=4 {
        for x in -4..=4 {
            store.insert(gen.column((mid.x as i32 >> 5) + x, (mid.y as i32 >> 5) + z));
        }
    }
    let t = s.clock.t + (hour - s.clock.hour()).rem_euclid(24.0) as f64 * HOUR;
    s.advance(t);
    let mut st = Stage::new(s, store);
    st.you.pos = Vec3::new(mid.x, land.level(mid.x, mid.y) + 25.0, mid.y);
    st.you.here = true;
    st
}
/// Everything on wheels that the builders laid down, as they left it.
fn laid(st: &Stage) -> Vec<Prop> {
    let (cx, cz) = ((st.you.pos.x as i32) >> 5, (st.you.pos.z as i32) >> 5);
    (-4..=4).flat_map(|z| (-4..=4).map(move |x| (cx + x, cz + z))).filter_map(|(x, z)| st.store.col(x, z)).flat_map(|c| c.read().wheels.clone()).collect()
}

#[test]
fn a_picture_of_a_cart_becomes_one_cart() {
    let mut st = town(CROWN, Size::Capital, 10.0, true);
    let all = laid(&st);
    let kinds: std::collections::BTreeSet<u16> = all.iter().map(|q| q.kind).collect();
    println!("{} were laid down, of {} sorts", all.len(), kinds.len());
    assert!(all.len() > 1);
    for _ in 0..30 {
        st.tick(0.05);
    }
    let near = |q: &&Prop| (q.pos[0] - st.you.pos.x).hypot(q.pos[2] - st.you.pos.z) < 105.0;
    let here: Vec<&Prop> = all.iter().filter(near).collect();
    assert!(here.len() > 1, "only {} near", here.len());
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
    // whatever is pulled has something to pull it, and that does not stand in a wall
    let mut r = crate::world::chunk::Reader::new(&st.store);
    let (mut teams, mut walled) = (0, vec![]);
    for v in placed.iter().filter(|v| v.spec().team > 0) {
        assert_eq!(v.team.len(), v.spec().team, "{} at {}", v.title(), v.pos);
        teams += 1;
        for b in v.team.iter().filter_map(|b| st.beast(*b)) {
            let (x, y, z) = (b.pos.x.floor() as i32, (b.pos.y + 1.1).floor() as i32, b.pos.z.floor() as i32);
            if !crate::world::block::passable(r.get(x, y, z)) {
                walled.push(b.pos.round());
            }
        }
    }
    println!("{} stand about, {teams} of them behind a beast", placed.len());
    assert!(teams > 0 && walled.is_empty(), "in the walls: {walled:?}");
    // take one away and break another up; write it all down, and open it again
    let (gone, moved) = (here[0].id, here[1].id);
    let v = st.soc.fleet.get_mut(moved).expect("it is there");
    (v.pos, v.touched, v.dirt) = (v.pos + Vec3::new(7.0, 0.0, 3.0), true, 0.37);
    let at = v.pos;
    st.soc.fleet.scrap(gone);
    let n = st.soc.fleet.all.len();
    let text = serde_json::to_string(&st.soc.fleet.ledger()).expect("written");
    let mut f = Fleet::restore(serde_json::from_str(&text).expect("read"));
    assert_eq!(f.all.len(), n);
    let v = f.get(moved).expect("still there");
    assert!((v.pos - at).length() < 0.01 && (v.dirt - 0.37).abs() < 1e-4);
    // the ground is laid out afresh, with the same pictures on it: nobody is fooled twice
    let q = here[1];
    assert_eq!(f.wake(q, &st.soc.land, &st.soc.people, &st.soc.lots, &st.soc.clock), Some(moved));
    assert!((f.get(moved).expect("still there").pos - at).length() < 0.01);
    assert_eq!(f.wake(here[0], &st.soc.land, &st.soc.people, &st.soc.lots, &st.soc.clock), None);
    assert_eq!(f.all.len(), n);
}

#[test]
fn somebody_rides_there_and_gets_off() {
    gets_there(METRO, Power::Legs, 40.0);
}
#[test]
fn somebody_drives_there_behind_a_horse() {
    gets_there(CROWN, Power::Beast, 60.0);
}
/// Somebody with one of them by the kerb, and somewhere to go that is worth it: what it is, who they are, the house, and its door.
fn somebody_with_an_errand(st: &mut Stage, power: Power) -> (Vid, Id, (u16, u16), [f32; 3]) {
    let c = st.you.pos;
    let mine: Vec<(Vid, Id)> = st.soc.fleet.all.values().filter(|v| v.owner > PLAYER && v.spec().power == power && v.crew == [0; 6] && (v.pos.x - c.x).hypot(v.pos.z - c.z) < 85.0).map(|v| (v.id, v.owner)).collect();
    let lots = st.soc.land.towns[st.soc.land.town_at(c.x as i32, c.z as i32).expect("in it").place as usize].lots.len() as u16;
    let place = st.soc.land.town_at(c.x as i32, c.z as i32).expect("in it").place;
    let talk = std::env::var("TALK").is_ok();
    if talk {
        println!("{} in sight of {c:.0}, {} of them to be had", st.soc.fleet.near.len(), mine.len());
        for v in st.soc.fleet.near.iter().filter_map(|i| st.soc.fleet.get(*i)) {
            println!("   {} of {} at {:.0}, crew {:?}, placed {}", v.title(), v.owner, v.pos, v.crew, v.placed);
        }
    }
    for (vid, who) in mine {
        let v = st.soc.fleet.get(vid).expect("listed");
        if !st.soc.fit_to_drive(who, v.make) || st.soc.fleet.trips.contains_key(&who) {
            continue;
        }
        let from = v.sits(0).0;
        for l in 0..lots {
            let to = st.soc.entry((place, l));
            let far = (to[0] - from.x).hypot(to[2] - from.z);
            if (90.0..210.0).contains(&far) && (to[0] - c.x).hypot(to[2] - c.z) < 125.0 && st.soc.land.stands((place, l)) {
                // (whoever is out of sight does not ride off in front of whoever is looking: so, in sight)
                st.soc.p_mut(who).at = from.into();
                let new = st.soc.live.insert(who);
                let ok = st.soc.ride(who, from.into(), to, Goal::Shop, false).is_some_and(|r| r.1.id == vid);
                if talk && !ok {
                    let way = st.soc.way(vid, to).map(|w| (road::by_road(&w.0), (w.1.0.x - to[0]).hypot(w.1.0.z - to[2])));
                    println!("   {vid} of {who} to {l}, {far:.0} m off: by road, and then on foot {way:.0?}");
                }
                if new {
                    st.soc.live.remove(&who);
                }
                if ok {
                    return (vid, who, (place, l), to);
                }
            }
        }
    }
    panic!("nobody who has one has anywhere to go")
}
fn gets_there(culture: u8, power: Power, least: f32) {
    let mut st = town(culture, Size::Capital, 10.0, false);
    st.tick(0.05);
    let (vid, who, (place, l), to) = somebody_with_an_errand(&mut st, power);
    let v = st.soc.fleet.get(vid).expect("listed");
    let (from, title) = (v.pos, v.title());
    // beside it, about to leave
    let at = v.pos + glam::Quat::from_rotation_y(v.yaw) * Vec3::new(-v.spec().half().x - 0.7, 0.1, 0.0);
    st.soc.drop_errand(who);
    if let Some(i) = st.at.remove(&who) {
        st.live[i] = None;
    }
    // (in sight, or it would not be theirs to take: somebody is looking at it)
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
        if drove > least && a.ride.is_none() && (a.pos.x - to[0]).hypot(a.pos.z - to[2]) < 9.0 {
            done = true;
            println!("{} went {drove:.0} m in the {title} in {:.0} s, at most {:.0} km/h", st.soc.p(who).name(), i as f32 * 0.05, top * 3.6);
            break;
        }
        // (whoever looks on hangs in the air above it)
        st.you.pos = Vec3::new(was.x, was.y + 25.0, was.z);
    }
    assert!(done, "{drove:.0} m driven, at {was}, and it was to be {to:?}");
    let v = st.soc.fleet.get(vid).expect("still there");
    assert!((v.pos - from).length() > least * 0.8 && v.crew[0] == 0 && (v.pos.x - to[0]).hypot(v.pos.z - to[2]) < 75.0, "it stands at {}", v.pos);
    assert!(v.far > least && v.touched && v.team.len() == v.spec().team);
}

/// One stands where somebody will draw up, and waits for them. They do not come out of thin air before one's eyes; but they do not go round the
/// block for ever either, they come up the road. And if one sleeps there meanwhile, they are there when one wakes.
#[test]
fn one_waits_where_they_draw_up() {
    for asleep in [false, true] {
        let mut st = town(METRO, Size::Capital, 10.0, false);
        st.tick(0.05);
        let (vid, who, lot, to) = somebody_with_an_errand(&mut st, Power::Legs);
        st.soc.drop_errand(who);
        if let Some(i) = st.at.remove(&who) {
            st.live[i] = None;
        }
        // (nobody has seen them off)
        let at = st.soc.fleet.get(vid).expect("listed").sits(0).0;
        st.soc.live.insert(who);
        let now = st.soc.clock.t;
        let arrive = now + st.soc.journey(who, at.into(), to, Goal::Shop, false);
        st.soc.set(who, Errand { goal: Goal::Shop, lot: Some(lot), spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + 9.0 * HOUR, from: at.into(), to, why: "a trial".into(), task: 0, haste: false });
        st.soc.live.remove(&who);
        let t = st.soc.fleet.trips.get_mut(&who).expect("it is worth the drive");
        t.gone = true;
        let (there, far, due) = (t.to.0, t.far, t.due);
        // a few steps from the kerb, on the side of the door, and with an eye on it
        st.you.pos = there + (Vec3::from(to) - there).with_y(0.0).normalize_or(Vec3::X) * 5.0;
        st.you.look = (there - st.you.pos).with_y(0.0).normalize();
        // an hour has gone by at once, and by the books they are there: only that nobody comes out of thin air where one is looking
        st.soc.fleet.eye = Some(st.you.pos);
        st.soc.advance(due + 60.0);
        assert!(st.soc.fleet.trips.contains_key(&who) && st.get(who).is_none() && st.soc.errands[who as usize].as_ref().is_some_and(|e| e.arrive > st.soc.clock.t));
        if asleep {
            st.let_pass(due + 75.0);
            let e = st.soc.errands[who as usize].as_ref().expect("they have hours to spend there");
            assert!(e.lot == Some(lot) && e.arrive <= st.soc.clock.t, "one has slept, and they are on the road still: {}", st.soc.status(who));
            let v = st.soc.fleet.get(vid).expect("still there");
            assert!((v.pos - there).length() < 3.0 && !st.soc.fleet.trips.contains_key(&who), "it stands at {}, and not at {there}", v.pos);
            continue;
        }
        let mut seen: Option<Vec3> = None;
        let mut secs = 0.0;
        while !st.get(who).is_some_and(|a| a.ride.is_none() && (a.pos - Vec3::from(to)).with_y(0.0).length() < 9.0) {
            assert!(secs < 400.0, "nobody has come: {}, {seen:?}", st.soc.status(who));
            st.tick(0.05);
            st.events.clear();
            secs += 0.05;
            if let (None, Some(a)) = (seen, st.get(who)) {
                let d = (a.pos - st.you.pos).with_y(0.0);
                assert!(d.length() > 60.0 || d.length() > 23.0 && d.normalize().dot(st.you.look) < 0.2, "{} metres off, before one's eyes", d.length());
                seen = Some(a.pos);
            }
        }
        println!("{} came up the road from {:.0} m away after {secs:.0} s, {far:.0} m by road", st.soc.p(who).name(), (seen.expect("they were seen to come") - st.you.pos).length());
    }
}

/// A road on a plain, and some of the people of the world standing on it.
fn road_with(n: usize, at: impl Fn(usize) -> (Vec3, f32)) -> (Stage, Vec<Id>) {
    let store: Store = super::tests::yard(COBBLE, |_, _| vec![]);
    let mut st = Stage::new(crate::life::society::tests::world(5), Arc::new(store));
    st.you.pos = Vec3::new(0.5, 89.0, -10.0);
    st.you.here = true;
    // somebody has to have the reins
    let me = (20..6000).find(|i| st.soc.p(*i).alive() && st.soc.p(*i).adult(&st.soc.clock) && !st.soc.p(*i).role.law()).expect("somebody");
    let me = crate::life::person::Person { id: PLAYER, ties: vec![], memory: Default::default(), ..st.soc.p(me).clone() };
    st.soc.people[PLAYER as usize] = me;
    let v: Vec<Id> = (20..6000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&st.soc.clock) && p.body.gait() > 0.9 && !p.role.law() && p.culture != 9 }).take(n).collect();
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
    let mut v = Vehicle::new(id, make, CROWN, 2, 7, Vec3::new(0.5, 64.0, z), 0.0);
    (v.owner, v.touched) = (PLAYER, true);
    st.soc.fleet.put(v);
    st.tick(0.05);
    st.take_seat(PLAYER, id, 0);
    st.you.drive = Some(Want { go: 1.0, ..Default::default() });
    let v = st.soc.fleet.get_mut(id).expect("just made");
    v.m.vel = Vec3::new(0.0, 0.0, -speed);
    id
}

#[test]
fn whoever_is_run_over_is_hurt_and_somebody_saw_it() {
    // four abreast with their backs to it, and two on the pavement looking on
    let (mut st, who) = road_with(6, |i| if i < 4 { (Vec3::new(-0.9 + i as f32 * 0.9, 64.0, -30.0), 0.0) } else { (Vec3::new(if i == 4 { 6.5 } else { -6.0 }, 64.0, -27.0), if i == 4 { 1.57 } else { -1.57 }) });
    let id = drives_down_it(&mut st, Make::Coach, -22.0, 7.0);
    let before: Vec<f32> = who.iter().map(|i| st.soc.p(*i).body.health()).collect();
    let mut loud = false;
    for k in 0..80 {
        st.tick(0.05);
        if std::env::var("TALK").is_ok() && k % 8 == 0 {
            let v = st.soc.fleet.get(id).expect("there it is");
            println!("{:.1} {:.1} {:?}", v.pos, v.m.vel, who.iter().filter_map(|i| st.get(*i)).map(|a| (a.pos * 10.0).round() / 10.0).collect::<Vec<_>>());
        }
        loud |= st.events.iter().any(|e| matches!(e, crate::life::stage::Event::Sound { name: "bump", .. }));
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
    drives_down_it(&mut st, Make::Coach, 0.0, 5.0);
    st.you.drive = Some(Want { go: 0.5, ..Default::default() });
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
fn a_hundred_at_rest_cost_nothing() {
    let (mut st, _) = road_with(0, |_| (Vec3::ZERO, 0.0));
    let all: Vec<Make> = Make::ALL.iter().copied().filter(|m| !m.spec().floats()).collect();
    for i in 0..100 {
        let id = st.soc.fleet.number();
        let mut v = Vehicle::new(id, all[i % all.len()], CROWN, (i % 5) as u8, i as u32, Vec3::new((i % 10) as f32 * 11.0 - 49.0, 64.0, (i / 10) as f32 * 11.0 - 60.0), 0.3 * i as f32);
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
    println!("a hundred at rest: {:.4} ms a step, {:.3} at worst", v[100], v[199]);
    assert!(v[100] < 0.4, "{} ms a step for standing about", v[100]);
}
