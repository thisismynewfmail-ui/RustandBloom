//! For whoever wants to see how something comes about, and does not only want to be told that it does: each of these does nothing unless it is asked for by its word (`TRIAL=owners`), and
//! then prints what it has seen. (`tb/current life::mill::trial --nocapture`)

use super::*;
use crate::life::bay::tests::both;
use crate::life::owners::Aim;
use crate::life::person::{Id, PLAYER};
use crate::life::society::Society;
use crate::time::DAY;
use std::collections::BTreeMap;

fn asked_for(what: &str) -> bool {
    std::env::var("TRIAL").is_ok_and(|t| t.split(',').any(|t| t == what))
}
fn number(what: &str, or: f64) -> f64 {
    std::env::var(what).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}
fn aim(a: Aim) -> String {
    format!("{a:?}").split('(').next().unwrap_or("").to_string()
}

/// Those who have one, those who mean to be rid of it, and what comes of that: night after night.
#[test]
fn owners() {
    if !asked_for("owners") { return; }
    let (mut s, _, _) = both();
    let from = s.clock.t;
    let mut had: BTreeMap<Id, (String, Id, f64)> = BTreeMap::new();
    let (mut began, mut ended): (BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
    let owned = |s: &Society| s.people.iter().filter(|q| q.alive() && q.made() && q.droid.as_deref().is_some_and(|d| d.owner > PLAYER)).count();
    let with_both = (0..s.towns.len() as u16).filter(|t| s.house_in(*t, false).is_some() && s.house_in(*t, true).is_some()).count();
    let with_one = (0..s.towns.len() as u16).filter(|t| s.house_in(*t, false).is_some()).count();
    eprintln!("{} towns, {with_one} with a scrap works that has somebody in it, {with_both} of them with a works that makes them; {} of them are somebody's", s.towns.len(), owned(&s));
    for l in s.houses() { if !l.1 { let t = l.0 .0 as usize; eprintln!("  {:?}: {} people, {} of them somebody's, till {:.0}, staff {}", l.0, s.mortals(t).count(), s.towns[t].folk.iter().filter(|i| s.p(**i).droid.as_deref().is_some_and(|d| d.owner > PLAYER)).count(), s.till(l.0), s.lots[&l.0].staff.len()); } }
    let days = number("DAYS", 6.0);
    let mut went = 0;
    while s.clock.t < from + days * DAY {
        let t = s.clock.t + 30.0;
        s.advance(t);
        let now: BTreeMap<Id, (String, Id)> = s.works.wants.iter().map(|(k, w)| (*k, (aim(w.aim), w.whom))).collect();
        for (k, w) in &now { if !had.contains_key(k) {
            if matches!(w.0.as_str(), "Fill" | "Buy" | "Mend" | "Sell" | "Trade") { eprintln!("  {} of {:?} means to {} {}: {:?}; {:.0} coins, class {}, from {:?}, to {:?}", s.p(*k).name(), s.p(*k).town, w.0, s.p(w.1).given, s.works.wants[k].seat, s.p(*k).coins, s.p(*k).class(), s.p(*k).post.map(|p| p.lot), s.where_about_parts(*k)); } *began.entry(w.0.clone()).or_default() += 1; had.insert(*k, (w.0.clone(), w.1, s.clock.t)); } }
        let gone: Vec<Id> = had.keys().copied().filter(|k| !now.contains_key(k)).collect();
        for k in gone {
            let (a, whom, since) = had.remove(&k).expect("just looked");
            let done = matches!(a.as_str(), "Sell" | "Trade") && s.p(whom).droid.as_deref().is_none_or(|d| d.owner != k);
            *ended.entry(format!("{a}: {}", if !matches!(a.as_str(), "Sell" | "Trade") { "over" } else if done { "done" } else { "not done" })).or_default() += 1;
            if matches!(a.as_str(), "Sell" | "Trade") { eprintln!("  {} of {:?}: {a} {}, after {:.1} hours: {}", s.p(k).name(), s.p(k).town, s.p(whom).given, (s.clock.t - since) / 60.0, if done { "done" } else { "let it be" }); }
        }
        went += s.errands.iter().flatten().filter(|e| e.goal == crate::life::mind::Goal::Refit).count();
    }
    eprintln!("in {days} days: meant to {began:?}; came of it {ended:?}; on the way {went} times half an hour; still {:?}", had.values().map(|h| h.0.as_str()).fold(BTreeMap::<&str, usize>::new(), |mut m, k| { *m.entry(k).or_default() += 1; m }));
    let signed: usize = s.works.mills.all.iter().map(|(_, m)| m.lots.iter().filter(|t| t.by > PLAYER && t.when > from).count()).sum();
    eprintln!("{signed} given up over the scales; {} are somebody's now", owned(&s));
}

/// From which levers one gets to the stairs on foot, with all the machines set up for feet, in both houses; and of the others how far one gets.
#[test]
fn levers() {
    if !asked_for("levers") { return; }
    use crate::civ::arch::RECYCLER;
    let whole = crate::life::society::tests::world(5);
    for black in [false, true] {
        let l = whole.lots.keys().copied().filter(|l| whole.arch(*l) == RECYCLER && !crate::civ::own::great::is_great(whole.drawn(*l)) && whole.land.stands(*l) && (whole.land.towns[l.0 as usize].lots[l.1 as usize].order.culture == crate::civ::style::KURO) == black).min().expect("a works like that");
        let mut s = crate::life::society::tests::world(5);
        s.works.mills.fitted = true;
        assert!(s.has_a_works(l));
        let id = s.make_android(&crate::life::made::Draft::new(crate::droid::Class::Basic, crate::life::person::Role::None, l.0, s.land.towns[l.0 as usize].culture), s.entry(l));
        let mut st = super::lives::in_there(s, l, "hang");
        st.set_up_the_machines();
        let (street, store) = (Vec3::from(st.soc.entry(l)), st.store.clone());
        let at = st.soc.lever_of(l, "hang").expect("a lever").0;
        st.put_here(id, at);
        let legs = { let a = st.get(id).expect("they stand there"); st.legs(a) };
        for o in super::crew::posts_of_a_house(black as u8) {
            let (at, face, _) = st.soc.lever_of(l, o).expect("it stands somewhere");
            let to = st.soc.by_the_stairs(at, street).first().copied().unwrap_or(street);
            let (way, good) = st.space.path(&store, at, to, 1.0, &legs, 20_000);
            let far = way.iter().map(|w| (w.at - at).length()).fold(0.0f32, f32::max);
            println!("{} {o:<10} {}  at {:.1} {:.1} {:.1}, the face {:.1} m off; {} steps, {far:.1} m from it at the most, and it is {:.1} m", if black { "black    " } else { "municipal" }, if good { "yes" } else { "NO " }, at.x, at.y, at.z, (face - at).length(), way.len(), (to - at).length());
            if good { continue; }
            // (what stands round it, at the height of somebody's legs and chest: boxes of the machines and of the ways)
            let Some((_, room)) = st.soc.works_at(l) else { continue };
            for b in crate::civ::own::mill::course::solid(black as u8).iter().map(|b| crate::civ::own::mill::course::boxed(&room, b)) {
                if b[1] > at.y + 1.6 || b[4] < at.y + 0.3 { continue; }
                let off = Vec3::new((b[0] - at.x).max(at.x - b[3]).max(0.0), 0.0, (b[2] - at.z).max(at.z - b[5]).max(0.0)).length();
                if off < 1.6 { println!("            {off:.2} m from it: x {:.2} .. {:.2}, y {:.2} .. {:.2}, z {:.2} .. {:.2}", b[0] - at.x, b[3] - at.x, b[1] - at.y, b[4] - at.y, b[2] - at.z, b[5] - at.z); }
            }
            // (and where one could stand instead, in the machine's own room, for the table `BESIDE` in `crew.rs`: the nearest first)
            let h = crate::civ::own::mill::layout(black as u8);
            let Some(m) = h.machine(o).or_else(|| h.machines.iter().find(|q| q.make == o)) else { continue };
            let house = crate::civ::own::mill::in_the_world(&st.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand);
            let mut v: Vec<(f32, [f32; 2])> = vec![];
            for x in -9..=9 { for z in -12..=2 {
                let p = [x as f32 * 0.5, z as f32 * 0.5];
                let q = house.transform_point3(m.spot([p[0], 0.0, p[1]]));
                if (q - at).length() < 4.0 && st.standable(q) && st.space.path(&store, q, to, 1.0, &legs, 20_000).1 { v.push(((q - at).length(), p)); }
            } }
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("            one could at {:?}", v.iter().take(14).map(|p| (p.1, (p.0 * 10.0).round() / 10.0)).collect::<Vec<_>>());
        }
    }
}

/// How long every way of both houses has been laid, in metres, a line for each: what `examples/busy.rs` of the machines reads as `LAID` to go as the real houses go.
#[test]
fn laid() {
    if !asked_for("laid") { return; }
    for house in 0..2u8 { for w in &super::run::plan_of(house).ways { println!("{house} {} {:.2}", w.id, w.um as f64 / 1e6); } }
}

/// What it takes to reckon a night, for whoever lies down in the town with a works in it, or in the works itself: the whole world with all its works, and the same world without any.
#[test]
fn night() {
    if !asked_for("night") { return; }
    for with in [true, false, true, false] {
        let mut s = crate::life::society::tests::world(5);
        s.fits_out_the_mills();
        let (y, n) = (s.works.mills.all.iter().map(|m| m.0).max_by_key(|l| s.towns[l.0 as usize].folk.len()).expect("a works"), s.works.mills.all.len());
        if with { s.is_full_of_people(y); s.works.mills.watched = Some(y); } else { s.works.mills.all.clear(); }
        let to = s.clock.t + number("HOURS", 8.0) * crate::time::HOUR;
        let t = std::time::Instant::now();
        s.advance(to);
        eprintln!("{} people, {}: {:.2} s for {:.0} hours", s.people.iter().filter(|q| q.alive()).count(), if with { format!("{n} works, and somebody lies down in one of them") } else { "no works anywhere".into() }, t.elapsed().as_secs_f64(), number("HOURS", 8.0));
    }
}

/// What whoever has been through it takes up in a world that is put away: those who are in there still, and those of whom there was an end.
#[test]
fn size() {
    if !asked_for("size") { return; }
    let (mut s, _, y) = both();
    s.works.mills.fitted = true;
    s.has_a_works(y);
    s.is_full_of_people(y);
    let long = |x: &dyn Fn() -> String| x().len() as f64 / 1024.0;
    let (from, had, world) = (s.clock.t, s.people.len(), long(&|| serde_json::to_string(&s.people).expect("json")));
    s.works.mills.watched = Some(y);
    while s.clock.t < from + number("DAYS", 2.0) * DAY { s.works.mills.said.clear(); s.clock.t += 5.0; let t = s.clock.t; s.runs_on(y, t); }
    let of = |s: &Society, ok: &dyn Fn(&crate::life::person::Person) -> bool| -> (usize, f64) { let v: Vec<f64> = s.people.iter().skip(had).filter(|q| ok(q)).map(|q| long(&|| serde_json::to_string(q).expect("json"))).collect(); (v.len(), v.iter().sum::<f64>() / v.len().max(1) as f64) };
    let (alive, dead) = (of(&s, &|q| q.alive()), of(&s, &|q| !q.alive()));
    eprintln!("{had} people take up {world:.0} KB; {} have come since: {} are there still, {:.1} KB each; of {} there was an end, {:.1} KB each; the works itself {:.0} KB", s.people.len() - had, alive.0, alive.1, dead.0, dead.1, long(&|| serde_json::to_string(&s.works.mills).expect("json")));
    if let Some(q) = s.people.iter().skip(had).find(|q| !q.alive()) {
        let v = serde_json::to_value(q).expect("json");
        let mut parts: Vec<(usize, String)> = v.as_object().into_iter().flatten().map(|(k, v)| (v.to_string().len(), k.clone())).collect();
        parts.sort_unstable_by(|a, b| b.cmp(a));
        eprintln!("  one of them: {}", parts.iter().take(12).map(|p| format!("{} {}", p.1, p.0)).collect::<Vec<_>>().join(", "));
    }
}

/// How many kilos go through in a shift of eight hours, in either house: with somebody in it, and on short time, when nobody has been there for days. For whoever says what is due ([`Mill::quota`]).
#[test]
fn kilos() {
    if !asked_for("kilos") { return; }
    for black in [0u8, 1] {
        for there in [true, false] {
            let mut s = crate::life::society::tests::world(5);
            s.fits_out_the_mills();
            let mut v: Vec<Place> = s.works.mills.all.iter().filter(|m| m.1.house == black).map(|m| m.0).collect();
            v.sort_by_key(|l| std::cmp::Reverse(s.towns[l.0 as usize].folk.len()));
            // (the greatest town of its kind, and the smallest)
            for y in [v.first(), v.last()].into_iter().flatten().copied().collect::<std::collections::BTreeSet<_>>() {
                let (folk, from) = (s.towns[y.0 as usize].folk.len(), s.clock.t);
                if there { s.is_full_of_people(y); }
                if let Some(m) = s.works.mills.at_mut(y) { m.due = number("DUE", 0.0) as i8; }
                s.works.mills.watched = there.then_some(y);
                let (mut last, mut all, mut hurry) = (None, vec![], vec![]);
                let mut t = from;
                while t < from + number("DAYS", 2.0) * DAY {
                    s.works.mills.said.clear();
                    t += 5.0;
                    s.clock.t = t;
                    s.runs_on(y, t);
                    let m = s.works.mills.at(y).expect("a works");
                    hurry.push(m.works.rules.haste);
                    if let Some((n, kg, due)) = last.replace((m.shift.0, m.shift.1 / 1000, m.quota() / 1000)).filter(|x| x.0 != m.shift.0) { all.push((n, kg, due)); }
                }
                s.clock.t = from;
                let kg: Vec<String> = all.iter().skip(1).map(|x| format!("{} of {}", x.1, x.2)).collect();
                eprintln!("{} {y:?}, {folk} people in the town, {}: {} kilos in a shift; haste {:.2} on the average", ["municipal", "black"][black as usize], if there { "somebody is there" } else { "nobody has been there" },
                    kg.join(", "), hurry.iter().sum::<f32>() / hurry.len() as f32);
            }
        }
    }
}
