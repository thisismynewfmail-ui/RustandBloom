//! Those who were here before.
//!
//! Two or three of the lost cities were never empty (`civ::history::Settlement::kept`, `civ::fallen`). To everybody else they are
//! places that ended before there were years: they are nobody's neighbours, no road goes there, no map has them, the machines do
//! not count them, and of the people in them there is nothing in any book but a rumour. Inside, the middle is swept and the lamps
//! are lit. They have names and clothes of their own (`Person::elder`, `names::elder`, `wardrobe::elder`), talk of what there is to talk of
//! (`patter`), write what they have to write (`inkwell::KEPT_BOOKS`), and do not go out.
//!
//! What they are waiting for is somebody from outside. That happens to a city once: the player comes in by the gate, or an
//! explorer who has seen the smoke is sent back to say good day (`trek`). They have had the words ready for a very long time, and
//! do not waste them on anybody whom they run into out in the wood.

use super::person::{Deed, Id};
use super::society::*;
use crate::civ::history::{Deed as Turn, Event};

impl Society {
    /// Somebody from outside stands in a city that nobody has ever come to. What there is to tell about it, the first time;
    /// nothing, ever after.
    pub fn first_met(&mut self, city: u16, who: Id) -> Option<String> {
        let p = self.land.history.places.get(city as usize).filter(|p| p.kept())?.clone();
        if self.towns[city as usize].first.is_some() || self.p(who).elder {
            return None;
        }
        self.towns[city as usize].first = Some((who, self.clock.t));
        let said = *self.rng.pick(super::patter::at_last());
        let text = format!("{} was the first who ever came to {} from outside. They had the words ready: \"{said}\"", self.name(who), p.name);
        let n = News { t: self.clock.t, town: city, act: Deed::Explored, by: who, to: self.head_of(city as usize), text: text.clone() };
        self.towns[city as usize].news.push(n.clone());
        self.notable.push(n);
        let c = self.p(who).culture.min(8);
        self.land.history.since.push(Event { year: self.clock.year(), deed: Turn::Wonder, cultures: vec![c], place: Some(city), people: vec![self.name(who)], text: text.clone() });
        Some(text)
    }

    /// Has the rest of the world heard of what goes on in a place? Of a city that nobody has found it has not.
    pub fn heard_of(&self, town: u16) -> bool {
        !self.land.history.places.get(town as usize).is_some_and(|p| p.kept()) || self.towns[town as usize].first.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::bearings::Ken;
    use super::super::live::{Live, Stay, Step};
    use super::super::mind::{Errand, Goal};
    use super::super::patter;
    use super::super::person::*;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::stage::{Stage, You};
    use super::super::trek::{Aim, Sort};
    use super::*;
    use crate::body::wardrobe::Slot;
    use crate::civ::history::Kind as Size;
    use crate::civ::names;
    use crate::civ::style::ELDER;
    use crate::rng::Rng;
    use crate::time::{DAY, HOUR};
    use crate::world::block::STONE;
    use crate::world::chunk::{Column, Store};
    use crate::world::props::{p, Prop};
    use glam::Vec3;
    use std::sync::Arc;

    fn cities(s: &Society) -> Vec<u16> {
        s.land.history.places.iter().filter(|p| p.kept()).map(|p| p.id).collect()
    }

    /// Names, clothes and beds of their own, in houses of black stone that stand, in the middle of a city that does not; and
    /// nobody anywhere else is one of them.
    #[test]
    fn a_city_that_was_never_empty() {
        let s = world(5);
        let c = s.clock;
        let all = cities(&s);
        assert!((2..=3).contains(&all.len()));
        for id in all {
            let (q, t) = (&s.land.history.places[id as usize], &s.land.towns[id as usize]);
            let folk: Vec<&Person> = s.towns[id as usize].folk.iter().map(|i| s.p(*i)).collect();
            let grown = folk.iter().filter(|p| p.adult(&c)).count();
            let work = folk.iter().filter(|p| p.post.is_some()).count();
            let whole = t.lots.iter().filter(|l| l.roofed()).count();
            eprintln!("{}: {} people, {grown} of them grown and {work} with something to do, in {whole} of {} houses; {}", q.name, folk.len(), t.lots.len(), folk[0].name());
            let mut what: std::collections::BTreeMap<&str, usize> = Default::default();
            t.lots.iter().filter(|l| l.roofed()).for_each(|l| *what.entry(l.arch().name).or_insert(0) += 1);
            eprintln!("    {what:?}\n    streets: {}", t.ways.iter().take(9).cloned().collect::<Vec<_>>().join(", "));
            assert!((20..=60).contains(&folk.len()) && grown * 2 > folk.len() && work * 4 > grown, "{} people", folk.len());
            assert!(whole > 8 && t.lots.len() > whole + 5, "{whole} of {} stand", t.lots.len());
            assert!((0..t.lots.len()).all(|i| t.lots[i].roofed() || !s.lots.contains_key(&(id, i as u16)) && s.towns[id as usize].uses.iter().all(|u| !u.contains(&(i as u16)))), "somebody keeps shop in a ruin");
            let mut r = Rng::new(3);
            let given: Vec<&str> = (0..400).flat_map(|_| [names::elder(true, &mut r), names::elder(false, &mut r)]).collect();
            for p in &folk {
                assert!(p.elder && given.contains(&p.given.as_str()) && !p.family.contains(' '), "{}", p.name());
                let l = &t.lots[p.home.expect("a bed").lot as usize];
                assert!(l.order.wear < 20 && l.order.look == ELDER, "{} sleeps in a ruin", p.name());
                for g in p.wear.items.iter().filter(|g| !matches!(g.slot(), Slot::InnerTop | Slot::InnerBottom)) {
                    assert!(["robe", "haori", "hakama", "tunic", "footwraps", "sandals", "coif", "circlet", "cloak"].contains(&g.def().id), "{} has on {}", p.name(), g.label());
                }
                assert!(p.wear.exposure() < 0.35, "{} is not dressed", p.name());
            }
        }
        assert!(s.people.iter().filter(|p| p.elder).all(|p| s.land.history.places[p.town as usize].kept()));
    }

    /// Nobody's neighbour, on nobody's map, and in no book except as a rumour that says whose it is.
    #[test]
    fn nobody_has_heard_of_it() {
        let mut s = world(5);
        let all = cities(&s);
        let homes: Vec<usize> = (0..s.towns.len()).filter(|t| !s.towns[*t].folk.is_empty() && !all.contains(&(*t as u16)) && s.land.towns[*t].culture < 9).collect();
        for ti in &homes {
            let v = s.neighbours(*ti);
            assert!(all.iter().all(|c| !v.contains(c) && !s.has_met(*ti, *c)), "{} knows", s.land.history.places[*ti].name);
        }
        for c in &all {
            assert!(s.neighbours(*c as usize).is_empty() && !homes.iter().any(|t| s.has_met(*c as usize, *t as u16)), "they know somebody");
            assert!(!s.heard_of(*c));
        }
        s.first_bearings(homes[0] as u16);
        assert!(all.iter().all(|c| s.bearings.of(*c) == Ken::Not));
        let names: Vec<(u16, String)> = all.iter().map(|c| (*c, s.land.history.places[*c as usize].name.clone())).collect();
        // whoever brings the news brings none from there
        s.notable.push(News { t: s.clock.t, town: all[0], act: Deed::Died, by: 0, to: 0, text: format!("Somebody died in {}", names[0].1) });
        let at = |s: &Society, t: usize| { let q = &s.land.history.places[t]; [q.x as f32, 70.0, q.z as f32] };
        let spots: Vec<[f32; 3]> = homes.iter().step_by(homes.len() / 24 + 1).map(|t| at(&s, *t)).chain(s.land.history.lore.secrets.iter().filter(|k| all.contains(&k.place)).map(|k| at(&s, k.at as usize))).collect();
        let st = Stage::new(s, Arc::new(Store::default()));
        let (mut n, mut rumours) = (0, 0);
        for at in spots {
            for kind in [p::BOOK, p::LETTER, p::NEWSPAPER, p::BILL, p::ALMANAC, p::GLOBE, p::SIGNPOST, p::PLAQUE, p::SCRAWL, p::NOTEBOOK, p::TOMBSTONE] {
                for seed in 0..24u32 {
                    let g = st.compose(&Prop { id: 5, kind, pos: at, yaw: 0.0, culture: 1, tier: 2, seed, fill: 1.0, owner: 0 });
                    n += 1;
                    for (c, name) in names.iter().filter(|x| g.text.contains(&x.1) || g.title.contains(&x.1)) {
                        assert_eq!(g.gives, c + 1, "{name} is in {:?} {}:\n{}", g.paper, g.title, g.text);
                        rumours += 1;
                    }
                }
            }
        }
        eprintln!("{rumours} rumours in {n} things to read");
        assert!(rumours > 0 && rumours * 20 < n);
    }

    /// What lies on their own tables is about what they know, which is not much, and there is nothing in it of anybody else.
    #[test]
    fn what_they_read() {
        let st = Stage::new(world(5), Arc::new(Store::default()));
        let others: Vec<String> = st.soc.land.history.places.iter().filter(|p| !p.lost() && p.kind == Size::Capital).map(|p| p.name.clone()).chain(crate::civ::style::PEOPLES.iter().map(|p| p.trim_start_matches("the ").to_string())).collect();
        for c in cities(&st.soc) {
            let q = &st.soc.land.history.places[c as usize];
            let mut seen = std::collections::HashSet::new();
            for kind in [p::BOOK, p::LETTER, p::NEWSPAPER, p::BLACKBOARD, p::ALMANAC, p::DIARY] {
                for seed in 0..20u32 {
                    let g = st.compose(&Prop { id: 5, kind, pos: [q.x as f32, 70.0, q.z as f32], yaw: 0.0, culture: 1, tier: 2, seed, fill: 1.0, owner: 0 });
                    assert!(crate::civ::phrase::whole(&g.text) && crate::civ::phrase::whole(&g.title), "{}\n{}", g.title, g.text);
                    if kind != p::DIARY {
                        assert!(!others.iter().any(|o| g.text.contains(o.as_str())), "they have heard of somebody:\n{}\n{}", g.title, g.text);
                    }
                    if seen.insert(g.text.clone()) && seed == 3 {
                        eprintln!("---- {}\n{}\n", g.title, g.text);
                    }
                }
            }
            assert!(seen.len() > 40, "{} different ones", seen.len());
        }
    }

    /// Days go by behind the wall: nobody starves, nobody leaves, nothing is built; and whoever is born is one of them.
    #[test]
    fn behind_the_wall() {
        let mut s = world(5);
        let all = cities(&s);
        let had: Vec<usize> = all.iter().map(|c| s.towns[*c as usize].folk.len()).collect();
        let (from, days) = (s.clock.t, std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(4));
        for h in 0..24 * days {
            s.advance(from + (h + 1) as f64 * HOUR);
            for c in &all {
                // what grows between the ruins has to do: nobody goes out by the gate for it
                let (q, r) = (&s.land.history.places[*c as usize], s.land.towns[*c as usize].radius);
                let out = s.towns[*c as usize].folk.iter().find(|i| s.errands[**i as usize].as_ref().is_some_and(|e| e.goal == Goal::Forage && (e.to[0] - q.x as f32).hypot(e.to[2] - q.z as f32) > r));
                assert!(out.is_none(), "{} has gone out: {}", s.p(*out.unwrap_or(&0)).name(), s.status(*out.unwrap_or(&0)));
            }
        }
        // (as well as other people do, who have neighbours)
        let everybody: Vec<f32> = s.people.iter().filter(|p| p.alive() && !p.elder && p.role != Role::Stock && p.id > PLAYER).map(|p| p.need.food).collect();
        let usual = everybody.iter().sum::<f32>() / everybody.len() as f32;
        eprintln!("everybody else is fed {usual:.2}, and {} in a hundred are starving", everybody.iter().filter(|f| **f < 0.08).count() * 100 / everybody.len());
        for (c, n) in all.iter().zip(had) {
            let t = &s.towns[*c as usize];
            let folk: Vec<&Person> = t.folk.iter().map(|i| s.p(*i)).filter(|p| p.alive()).collect();
            let fed = folk.iter().map(|p| p.need.food).sum::<f32>() / folk.len() as f32;
            let starved = folk.iter().filter(|p| p.need.food < 0.08).count();
            eprintln!("{}: {n} people, {} after {days} days, fed {fed:.2}, {starved} of them starving", s.land.history.places[*c as usize].name, folk.len());
            assert!(folk.len() * 10 >= n * 9 && fed > usual * 0.7 && starved * 8 < folk.len(), "{} of {n} left, fed {fed:.2} where {usual:.2} is usual, {starved} starving", folk.len());
            assert!(folk.iter().all(|p| p.elder), "{} has come from somewhere", folk.iter().find(|p| !p.elder).map_or(String::new(), |p| p.name()));
            let out: Vec<String> = folk.iter().filter(|p| p.role == Role::Explorer).map(|p| format!("{} is an explorer, {}", p.name(), s.status(p.id))).chain(s.treks.iter().filter(|k| k.home == *c).map(|k| format!("{:?} of {}, for {:?}, {} days", k.leg, k.who.iter().map(|i| s.p(*i).name()).collect::<Vec<_>>().join(", "), k.aim, ((s.clock.t - k.since) / DAY) as i32))).collect();
            assert!(out.is_empty(), "somebody has gone out: {out:?}");
            assert!(t.sites.is_empty(), "somebody is building: {:?}", t.sites.iter().map(|x| (x.lot, x.work, x.why.clone())).collect::<Vec<_>>());
        }
        let (mo, fa) = {
            let t = &s.towns[all[0] as usize];
            let one = |male: bool| t.folk.iter().copied().find(|i| s.p(*i).alive() && s.p(*i).adult(&s.clock) && s.p(*i).male == male).expect("somebody");
            (one(false), one(true))
        };
        let k = s.birth(mo, fa);
        let mut r = Rng::new(3);
        assert!(s.p(k).elder && (0..400).any(|_| names::elder(s.p(k).male, &mut r) == s.p(k).given), "{}", s.p(k).name());
    }

    /// Explorers see smoke where there ought to be none, and somebody is sent back to say good day. It is the first time, and it is
    /// told everywhere; and then it is a place like others.
    #[test]
    fn somebody_knocks() {
        let mut s = world(5);
        let c = cities(&s)[0];
        let q = s.land.history.places[c as usize].clone();
        let cell = (q.x >> 5, q.z >> 5);
        // the nearest town that has somebody to send, and somebody who could have seen it
        let mut near: Vec<usize> = (0..s.towns.len()).filter(|t| s.towns[*t].folk.len() > 40 && s.land.towns[*t].culture < 9 && !s.land.history.places[*t].kept()).collect();
        near.sort_by_key(|t| { let p = &s.land.history.places[*t]; (p.x - q.x).pow(2) + (p.z - q.z).pow(2) });
        let home = near.into_iter().find(|t| s.send(*t, Aim::Call(c), cell)).expect("nobody would go");
        let who = s.towns[home].folk.iter().copied().find(|i| s.p(*i).role == Role::Explorer).expect("an explorer");
        s.look_over(who, cell);
        let f = s.towns[home].finds.iter().find(|f| f.sort == Sort::People && f.place == c + 1).expect("nobody saw the smoke").clone();
        assert!(f.what.contains("on no map") && f.what.contains(&q.name) && s.has_met(home, c), "{}", f.what);
        assert!(s.towns[c as usize].first.is_none(), "seeing is not meeting");
        // they walk it leg by leg over the country there is, and nothing else moves. Whoever thinks better of it on the way comes
        // home, and others go
        let (from, mut sent, mut legs) = (s.clock.t, 1, 0);
        while s.towns[c as usize].first.is_none() {
            let Some(k) = s.treks.iter().position(|t| t.home as usize == home && t.aim == Aim::Call(c)) else {
                sent += 1;
                assert!(sent < 12 && s.send(home, Aim::Call(c), cell), "nobody ever got there, and {sent} set out");
                continue;
            };
            legs += 1;
            assert!(legs < 3000, "they walk and walk: {:?}", s.treks[k].leg);
            s.clock.t = s.clock.t.max(s.treks[k].until);
            s.onward(k);
        }
        let (by, when) = s.towns[c as usize].first.expect("somebody");
        let text = s.notable.iter().rev().find(|n| n.town == c && n.by == by).expect("news").text.clone();
        eprintln!("after {:.0} days, and {sent} set out from {}: {text}", (when - from) / DAY, s.land.history.places[home].name);
        assert!(s.p(by).town as usize == home && patter::at_last().iter().any(|l| text.contains(l)) && s.heard_of(c));
        assert!(s.land.history.since.iter().any(|e| e.place == Some(c) && e.text == text));
        assert!(s.first_met(c, by).is_none() && s.first_met(home as u16, by).is_none(), "that is told once, and of nowhere else");
    }

    /// The player comes in by the gate, and somebody looks up. The same two had been met in the wood before that, and had said nothing of it;
    /// and nothing had been over.
    #[test]
    fn the_first_from_outside() {
        let mut st = Stage::new(world(5), floor());
        let c = cities(&st.soc)[0];
        // (the same bare floor once more, in the middle of the city)
        let m = st.soc.middle(c);
        for i in 0..25 {
            let mut col = Column::empty((m[0] as i32 >> 5) + i % 5 - 2, (m[2] as i32 >> 5) + i / 5 - 2);
            for k in 0..1024 {
                col.set(k & 31, 63, k >> 5, STONE);
            }
            col.rebuild_top();
            st.store.insert(col);
        }
        let clock = st.soc.clock;
        let ids: Vec<Id> = st.soc.towns[c as usize].folk.iter().copied().filter(|i| st.soc.p(*i).age(&clock) > 25.0).take(2).collect();
        let meet = |st: &mut Stage, at: Vec3| {
            st.you = You { pos: at, eye: at + Vec3::Y * 1.6, here: true, ..Default::default() };
            (st.live, st.at) = (vec![], Default::default());
            for (k, id) in ids.iter().enumerate() {
                st.at.insert(*id, k);
                // five steps off, looking their way, and with nothing in particular to do
                let (at, now) = (at + Vec3::new(k as f32, 0.0, 5.0), st.soc.clock.t);
                st.soc.errands[*id as usize] = Some(Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, from: at.into(), to: at.into(), why: String::new(), task: 0, haste: false });
                let mut a = Live::new(*id, at, 0.0, 1.7, 3);
                a.plan = std::iter::once(Step::Stay(Stay::Mill)).collect();
                a.arrived = true;
                st.live.push(Some(Box::new(a)));
                st.soc.live.insert(*id);
            }
            let (mut said, mut seen) = (vec![], false);
            for _ in 0..90 {
                st.time += 0.1;
                st.sit_in(0.1);
                for i in 0..st.live.len() {
                    let mut a = st.live[i].take().expect("somebody");
                    st.notice(&mut a, &[], 0.1);
                    seen |= a.seen.iter().any(|q| q.id == PLAYER && q.sure > 0.5);
                    st.live[i] = Some(a);
                }
                for a in st.live.iter().flatten() {
                    if let Some(l) = a.say.as_ref().filter(|l| l.to == PLAYER && !said.contains(&(a.id, l.text.clone()))) {
                        said.push((a.id, l.text.clone()));
                    }
                }
            }
            eprintln!("{said:?}");
            assert!(seen, "nobody looked up");
            said
        };
        // ---- a long way from any gate
        let said = meet(&mut st, Vec3::new(2.0, 64.0, 2.0));
        assert!(st.soc.towns[c as usize].first.is_none() && !st.soc.heard_of(c), "whoever has met two of them in the wood has not been in the city");
        assert!(!said.iter().any(|(_, l)| patter::at_last().contains(&l.as_str())), "and it was said all the same");
        // ---- and where they live
        let said = meet(&mut st, Vec3::new(m[0], 64.0, m[2]));
        assert_eq!(st.soc.towns[c as usize].first.map(|f| f.0), Some(PLAYER));
        let news = &st.soc.towns[c as usize].news.last().expect("news").text;
        assert!(said.iter().any(|(_, l)| news.contains(l.as_str()) && patter::at_last().contains(&l.as_str())), "what was said is what is told: {news}");
        assert!(ids.iter().all(|i| st.soc.p(*i).tie(PLAYER).is_some_and(|t| t.known > 0.05)), "and both have seen them");
    }
}
