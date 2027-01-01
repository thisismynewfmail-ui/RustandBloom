//! That nobody is ever lost, whatever becomes of what they are in.

use super::helps::At;
use super::wares::{Does, WARES};
use super::whereis::Where;
use super::*;
use crate::droid::Class;
use crate::life::hands::{Box_, Verb};
use crate::life::item::{self, Bag, CELL, HAND_LANTERN, HELVE_PICK, LATCHKEY, LODESTAR, OIL, STITCH, WALKING_STICK, WIRE};
use crate::life::made::Draft;
use crate::life::ropes::tests::floor;
use crate::life::society::tests::world;
use crate::life::stage::Stage;
use glam::Vec3;
use std::collections::BTreeMap;

/// One of them, new and whole, in a town of those who make them; and her papers are somebody's.
pub(super) fn somebody(s: &mut Society, c: Class, whose: Id) -> Id {
    let t = s.land.history.living().find(|p| p.culture == crate::civ::style::METRO && s.souls(p.id as usize) > 40).expect("a town of theirs").id;
    let at = s.middle(t);
    let id = s.make_android(&Draft::new(c, Role::Servant, t, crate::civ::style::METRO), at);
    if whose != 0 { s.give_android(id, whose) }
    id
}
/// Such a thing out of her, in the bag of whoever ordered it. Its number, and who is in it.
pub(super) fn made(s: &mut Society, kind: &'static str, c: Class, to: Id) -> (u32, Id) {
    let id = somebody(s, c, to);
    let no = s.is_made_at_once(id, kind, to).unwrap_or_else(|e| panic!("{kind}: {e}"));
    for g in s.goods_of(no, 0) {
        s.p_mut(to).bag.slots.push(Some(g));
    }
    (no, if ware(kind).expect("a row").awake() { id } else { 0 })
}
pub(super) fn grown(s: &Society, n: usize) -> Vec<Id> {
    (20..).filter(|i| { let q = s.p(*i); q.alive() && q.adult(&s.clock) && !q.made() }).take(n).collect()
}
fn a_child(s: &Society) -> Id {
    (20..).find(|i| { let q = s.p(*i); q.alive() && !q.adult(&s.clock) && !q.made() && q.mother != 0 && s.p(q.mother).alive() }).expect("a child")
}
pub(super) fn stage() -> Stage {
    Stage::new(world(5), floor())
}
/// Everything that has a number on it, wherever in the world it is.
fn all_found(st: &mut Stage) -> BTreeMap<u32, Vec<(Where, u16)>> {
    let mut v: BTreeMap<u32, Vec<(Where, u16)>> = BTreeMap::new();
    st.soc.past_everything(&mut |w, c| if c.no() != 0 { v.entry(c.no()).or_default().push((w, c.item())) });
    for t in st.things.iter().filter(|t| t.stack.no() != 0) { v.entry(t.stack.no()).or_default().push((Where::Ground(t.pos), t.stack.id)) }
    for (c, s) in st.chests.iter().flat_map(|(c, b)| b.iter().map(move |s| (c, s))).filter(|q| q.1.no() != 0) { v.entry(s.no()).or_default().push((Where::Chest(Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5)), s.id)) }
    v
}
fn found(st: &mut Stage, no: u32) -> Vec<(Where, u16)> {
    all_found(st).remove(&no).unwrap_or_default()
}
/// Out of wherever that is, into somebody's hand.
fn taken_out(st: &mut Stage, no: u32) -> Option<Stack> {
    let out = |b: &mut Bag| b.slots.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.no() == no)).and_then(Option::take);
    for p in st.soc.people.iter_mut().skip(1) {
        if let Some(s) = out(&mut p.bag) { return Some(s) }
        if let Some(i) = p.wear.items.iter().position(|g| g.wrought == no) { return Some(Stack::garment(p.wear.items.remove(i))) }
        if let Some(i) = p.closet.iter().position(|g| g.wrought == no) { return Some(Stack::garment(p.closet.remove(i))) }
    }
    if let Some(s) = st.soc.lots.values_mut().find_map(|f| out(&mut f.stock)) { return Some(s) }
    if let Some(s) = st.soc.fleet.all.values_mut().find_map(|v| out(&mut v.cargo)) { return Some(s) }
    if let Some(i) = st.soc.pack.iter().position(|s| s.no() == no) { return Some(st.soc.pack.remove(i)) }
    if let Some(i) = st.things.iter().position(|t| t.stack.no() == no) { return Some(st.things.remove(i).stack) }
    st.chests.values_mut().find_map(out)
}

/// A hundred times it is sold, stolen, given away, dropped, worn, sent off by the cart, shut in a box, put away with the world and taken out again; and once somebody else's life is taken up. Every time
/// she is found where it is, once, and nowhere else; and what is written about it is the same.
#[test]
fn wherever_the_thing_is_there_she_is() {
    let mut st = stage();
    let folk = grown(&st.soc, 40);
    let all: Vec<(u32, Id)> = [("lantern", Class::Nandroid), ("lodestar", Class::Fembot), ("valuer", Class::Basic), ("hindsight", Class::Labor), ("sidearm", Class::Misc), ("longeye", Class::Basic), ("latchkey", Class::Nandroid), ("stitch", Class::Fembot), ("stick", Class::Labor), ("helve", Class::Labor), ("brolly", Class::Basic), ("backbone", Class::Fembot)]
        .into_iter().enumerate().map(|(i, (k, c))| made(&mut st.soc, k, c, folk[i])).collect();
    let was: Vec<Wrought> = all.iter().map(|a| st.soc.page(a.0).expect("a page").clone()).collect();
    let lots: Vec<Place> = { let mut v: Vec<Place> = st.soc.lots.keys().copied().collect(); v.sort_unstable(); v.truncate(60); v };
    let carts: Vec<u32> = st.soc.fleet.all.values().filter(|v| v.spec().cargo > 4).map(|v| v.id).take(20).collect();
    st.chests.insert((3, 64, 3), Bag::sized(12));
    let mut r = Rng::new(77);
    let mut moved = [0; 8];
    for round in 0..90 {
        for (i, (no, _)) in all.iter().enumerate() {
            let s = taken_out(&mut st, *no).unwrap_or_else(|| panic!("round {round}: no. {no} is nowhere"));
            let k = if s.wear.is_some() { [0, 1, 3, 7][r.below(4)] } else { r.below(7) };
            moved[k] += 1;
            let to = folk[r.below(folk.len())];
            match k {
                // sold into a shop, or bought there; stolen; given
                0 => { let mut s = s; s.trade(); st.soc.lots.get_mut(&lots[r.below(lots.len())]).expect("a house").stock.slots.push(Some(s)) }
                1 => st.soc.p_mut(to).bag.slots.push(Some(Stack { owner: folk[i], ..s })),
                2 => st.soc.p_mut(to).bag.slots.push(Some(Stack { owner: 0, ..s })),
                3 => st.drop_at(s, Vec3::new(r.range(-20.0, 20.0), 64.0, r.range(-20.0, 20.0)), Vec3::ZERO),
                4 => st.soc.fleet.all.get_mut(&carts[r.below(carts.len())]).expect("a cart").cargo.slots.push(Some(s)),
                5 => st.soc.pack.push(s),
                6 => { assert!(st.chests.get_mut(&(3, 64, 3)).expect("a chest").add(s).is_none()) }
                _ => { let g = s.wear.expect("it is worn"); if let Some(old) = st.soc.p_mut(to).wear.put(g) { st.soc.p_mut(to).closet.push(old) } }
            }
        }
        if round == 45 {
            // somebody's life is taken up: everybody's number is another afterwards who was one of those two
            let id = folk[7];
            st.inhabit(id);
            assert!(st.soc.p(PLAYER).name() != "" && st.soc.people.len() as Id > id);
        }
        if round % 30 == 29 {
            // put away with the world, and taken out again, to the last digit
            let text = serde_json::to_string(&(st.soc.wrought.values().cloned().collect::<Vec<_>>(), &st.soc.people[folk[0] as usize])).expect("written");
            let (v, _): (Vec<Wrought>, Person) = serde_json::from_str(&text).expect("read");
            assert_eq!(v, st.soc.wrought.values().cloned().collect::<Vec<_>>());
        }
        st.look_everywhere_for_them();
        let there = all_found(&mut st);
        for (no, who) in &all {
            let there = &there[no];
            assert_eq!(there.len(), 1, "round {round}: no. {no} is in {there:?}");
            let w = st.soc.page(*no).expect("a page").clone();
            assert_eq!((w.who, w.missed), (*who, 0));
            if *who == 0 { continue }
            let q = st.soc.p(*who);
            let d = q.droid.as_deref().expect("made");
            assert!(q.alive() && d.into == Some(*no) && d.berth == Berth::Wrought(*no) && d.torso.is_none(), "round {round}: {:?}", d.berth);
            let (by, at) = match there[0].0 {
                Where::Has(i) | Where::Wears(i) => (i, st.soc.whereabouts(i)),
                Where::House(l) => (st.soc.lots[&l].owner, st.soc.entry(l)),
                Where::Cargo(v) => (st.soc.fleet.get(v).expect("a cart").owner, st.soc.fleet.get(v).expect("a cart").pos.into()),
                Where::Ground(p) | Where::Chest(p) => (0, p.into()),
                // (between two places she is with whoever had her last)
                Where::Pack => continue,
                Where::Keeps(i) => (i, w.last.0),
                o => panic!("{o:?}"),
            };
            assert_eq!(w.last.1, by, "round {round}: no. {no} in {:?}", there[0]);
            let near = Vec3::from(st.soc.whereabouts(*who));
            assert!((near - Vec3::from(at)).length() < 0.01 || matches!(there[0].0, Where::House(_) | Where::Cargo(_)) && by != 0, "round {round}: no. {no} is at {at:?} and she at {near}");
        }
    }
    assert!(moved.iter().sum::<i32>() == 90 * all.len() as i32 && moved.iter().take(7).all(|n| *n > 30), "{moved:?}");
    // and what is written about them is what it was
    for (a, w) in all.iter().zip(&was) {
        let now = st.soc.page(a.0).expect("still");
        assert_eq!((&now.kind, now.grade, &now.parts, &now.plate, now.notes, now.beads, now.uses), (&w.kind, w.grade, &w.parts, &w.plate, w.notes, w.beads, w.uses));
    }
    assert_eq!(st.soc.wrought.len(), all.len(), "and there are no more of them than there were");
}

/// Doors that double things and doors that lose them. In the morning nobody is in two of them, and nobody in none.
#[test]
fn nobody_is_in_two_things_or_in_none() {
    let mut st = stage();
    let folk = grown(&st.soc, 12);
    let (no, who) = made(&mut st.soc, "lantern", Class::Nandroid, folk[0]);
    st.look_everywhere_for_them();
    let near = st.soc.page(no).expect("a page").last;
    assert_eq!(near.1, folk[0]);
    // ---- somebody has two of it now, a long way off
    let twin = st.soc.p(folk[0]).bag.iter().find(|s| s.no() == no).expect("there").clone();
    let far = *folk.iter().max_by(|a, b| { let d = |i: &Id| { let (p, q) = (st.soc.whereabouts(*i), near.0); (p[0] - q[0]).hypot(p[2] - q[2]) }; d(a).total_cmp(&d(b)) }).expect("somebody");
    st.soc.p_mut(far).bag.slots.push(Some(twin));
    st.look_everywhere_for_them();
    assert_eq!(st.soc.wrought.len(), 2);
    let other = st.soc.p(far).bag.iter().find(|s| s.id == HAND_LANTERN).expect("there").no();
    assert!(other != no && st.soc.page(other).is_some_and(|w| w.who == 0 && w.beads == 0) && st.soc.page(no).is_some_and(|w| w.who == who && w.last.1 == folk[0]));
    assert!(st.soc.p(folk[0]).bag.iter().any(|s| s.no() == no), "she is in the one that lay where she was");
    assert!(st.soc.shines(other) > 0.0 && st.soc.will(other, far) <= 0.2, "the other is a lamp, and nobody");
    // ---- and it has gone, through some hole or other. One night is nothing
    st.soc.p_mut(folk[0]).bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.no() == no)).for_each(|s| *s = None);
    st.look_everywhere_for_them();
    assert!(st.soc.page(no).is_some_and(|w| w.missed == 1 && w.who == who));
    st.look_everywhere_for_them();
    assert!(st.soc.page(no).is_none(), "the page is closed");
    let q = st.soc.p(who);
    let d = q.droid.as_deref().expect("made");
    assert!(q.alive() && d.into.is_none() && d.berth == Berth::Free && d.head.soul == who && d.torso.is_none(), "she is a head again: {:?}", d.berth);
    let l = st.soc.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32).expect("in a house");
    assert!(st.soc.works_at(l).is_some(), "on the counter of a works");
    // ---- whoever was found again after one night is not missed any more
    let s = taken_out(&mut st, other).expect("there");
    st.look_everywhere_for_them();
    st.soc.pack.push(s);
    st.look_everywhere_for_them();
    st.look_everywhere_for_them();
    assert!(st.soc.page(other).is_some_and(|w| w.missed == 0));
}

/// It lies in a grave with somebody. After two days that is nowhere.
#[test]
fn nobody_stays_in_a_grave() {
    let mut st = stage();
    let folk = grown(&st.soc, 3);
    let (no, who) = made(&mut st.soc, "valuer", Class::Basic, folk[0]);
    st.look_everywhere_for_them();
    let t = st.soc.clock.t;
    {
        let q = st.soc.p_mut(folk[0]);
        (q.died, q.cause) = (Some(t - 5.0 * DAY), "a cough".into());
    }
    st.look_everywhere_for_them();
    st.look_everywhere_for_them();
    assert!(st.soc.page(no).is_none() && st.soc.p(who).droid.as_deref().is_some_and(|d| d.into.is_none() && d.berth == Berth::Free));
    assert!(found(&mut st, no).is_empty(), "and it is not in the grave any more either");
}

#[test]
fn nothing_with_a_number_is_joined_or_faded_or_melted_or_eaten_by_a_recipe() {
    let mut st = stage();
    let me = grown(&st.soc, 2)[0];
    // ---- every row of them, in one bag
    let mut all = vec![];
    for w in WARES.iter().filter(|w| !matches!(w.goes, Goes::Walks(_) | Goes::Rolls(_) | Goes::Stands(_))) {
        let c = if w.id == "backbone" { Class::Labor } else { Class::Fembot };
        all.push(made(&mut st.soc, w.id, c, me).0);
        all.push(made(&mut st.soc, w.id, c, me).0);
    }
    let goods: Vec<Stack> = st.soc.p(me).bag.iter().filter(|s| s.no() != 0).cloned().collect();
    assert!(goods.len() >= all.len());
    for (i, a) in goods.iter().enumerate() {
        for b in &goods[i + 1..] {
            assert!(!a.joins(b) && !b.joins(a), "{} and {}", a.name(), b.name());
        }
        // it is not one of its kind, for whoever counts or takes by kind
        let mut b = Bag::sized(4);
        assert!(b.add(a.clone()).is_none());
        assert_eq!((b.count(a.id), b.enough(a.id), b.take(a.id, 1), b.spend(a.id, 1), b.pull(a.id, 1).len()), (0, 0, 0, 0, 0), "{}", a.name());
        assert_eq!(b.iter().count(), 1);
        // nor does it lose anything by being sold, and nobody grows rich by that
        let mut c = a.clone();
        c.trade();
        assert_eq!(&c, a);
        let w = wares::of_item(a.id);
        if let Some(w) = w.filter(|w| w.fee > 0.0) { assert!(a.value() <= 0.6 * w.fee + 1e-3, "{}: {} for {}", a.name(), a.value(), w.fee) }
        assert!(a.no() != 0 && item::stays(a.id) && !a.locked());
        // and it says itself what it is
        assert_eq!(serde_json::from_str::<Stack>(&serde_json::to_string(a).expect("json")).expect("read"), *a);
    }
    // ---- five hundred other things on the ground, and an hour and more of weather
    for s in &goods {
        st.drop_at(s.clone(), Vec3::new(4.0, 64.0, 4.0), Vec3::ZERO);
    }
    for i in 0..500 {
        st.drop_at(Stack::new(item::STICK, 1), Vec3::new((i % 30) as f32 - 15.0, 64.0, -8.0), Vec3::ZERO);
    }
    st.things.iter_mut().for_each(|t| t.age += 9000.0);
    st.loose(0.05);
    let left: Vec<&Stack> = st.things.iter().map(|t| &t.stack).filter(|s| s.no() != 0).collect();
    assert_eq!(left.len(), goods.len(), "nothing sweeps them away");
    assert!(st.things.iter().all(|t| t.stack.no() != 0), "and the sticks are gone");
    // ---- in a works that has room for ninety things: whatever it melts, it is not these
    let l = (0..st.soc.land.towns.len() as u16).find_map(|t| st.soc.house_in(t, false).filter(|l| st.soc.works_at(*l).is_some())).expect("a works");
    assert!(st.soc.has_a_works(l));
    for i in 0..140 {
        let s = if i % 5 == 0 { goods[(i / 5) % goods.len()].clone() } else { Stack::new(item::CLOTH, 1) };
        st.soc.into_the_store(l, crate::life::mill::Cargo { it: crate::life::mill::It::Ware(crate::life::mill::Ware::Goods(vec![s])), ..Default::default() });
    }
    let store = &st.soc.works.mills.at(l).expect("a works").store;
    let numbered = store.iter().filter(|o| matches!(&o.it, crate::life::mill::It::Ware(crate::life::mill::Ware::Goods(v)) if v.iter().any(|s| s.no() != 0))).count();
    assert_eq!(numbered, 28, "every one of them");
    assert!(store.len() - numbered <= 90);
}

#[test]
fn nobody_under_eighteen_has_one_or_is_told_of_one_or_is_made_into_one() {
    let mut st = stage();
    let me = grown(&st.soc, 2)[0];
    let child = a_child(&st.soc);
    let (no, who) = made(&mut st.soc, "lantern", Class::Nandroid, me);
    let s = st.soc.p(me).bag.iter().find(|s| s.no() == no).expect("there").clone();
    // ---- it is not made for one, nor of one, nor of anybody who was born
    let id = somebody(&mut st.soc, Class::Fembot, 0);
    assert_eq!(st.soc.is_made_at_once(id, "stick", child), Err(refused::YOUNG));
    assert_eq!(st.soc.is_made_into(Making { kind: "stick", of: child, to: me, ..Making::default() }), Err(refused::BORN));
    assert_eq!(st.soc.is_made_into(Making { kind: "lantern", who: me, to: me, ..Making::default() }), Err(refused::BORN));
    // ---- it is not given to one, nor put into their bag
    st.me().bag = Bag::sized(9);
    st.me().bag.slots[0] = Some(s.clone());
    for k in item::all().filter(|k| wares::is_ware(*k)) {
        assert!(!st.may_have(child, k) && st.may_have(me, k), "{}", item::def(k).name);
    }
    assert!(st.gift(child, 0).is_none() && st.me().bag.slots[0].is_some());
    let room = st.soc.p(child).bag.slots.iter().position(|s| s.is_none()).expect("room");
    assert!(!st.shift((Box_::Me, 0), (Box_::Person(child), room), 1) && st.me().bag.slots[0].is_some());
    st.me().bag.slots[0] = None;
    // ---- and whoever has come by one all the same has it no longer in the morning: somebody grown has
    st.soc.p_mut(child).bag.slots.push(Some(s));
    let mut worn = made(&mut st.soc, "hindsight", Class::Basic, me);
    let g = st.soc.p_mut(me).bag.slots.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.no() == worn.0)).and_then(Option::take).and_then(|s| s.wear).expect("a helm");
    st.soc.p_mut(child).wear.put(g);
    st.soc.p_mut(me).bag.slots.retain(|s| s.as_ref().is_none_or(|s| s.no() == 0));
    st.look_everywhere_for_them();
    assert!(st.soc.p(child).bag.iter().all(|s| s.no() == 0) && st.soc.p(child).wear.items.iter().all(|g| g.wrought == 0));
    for (n, i) in [(no, who), (std::mem::take(&mut worn.0), worn.1)] {
        let w = st.soc.page(n).expect("still a page");
        assert!(w.who == i && w.missed == 0 && (w.last.1 == 0 || !st.soc.too_young(w.last.1)), "{:?}", w.last);
    }
    // ---- she says nothing to one, and it does nothing for one
    assert_eq!(st.soc.what_it_says(no, None, child, &[]), None);
    assert!(st.soc.what_it_says(no, None, me, &[]).is_some());
    let s = Stack { q: 3, ..made_stick(&mut st, me) };
    st.soc.p_mut(child).bag.slots.push(Some(s));
    assert!(st.soc.helped(child, Does::Lean).is_none());
}
fn made_stick(st: &mut Stage, me: Id) -> Stack {
    let no = made(&mut st.soc, "stick", Class::Fembot, me).0;
    taken_out(st, no).expect("there")
}

/// Whoever has none of them has not one letter more in their books than before; and what was written before there were any is read as it was.
#[test]
fn an_old_world_opens_and_is_the_same_and_grows_by_nothing() {
    let mut st = stage();
    let s = &st.soc;
    let word = |t: String| assert!(!t.contains("wrought") && !t.contains("\"into\""), "{}", &t[..t.len().min(300)]);
    let mut n = 0;
    for q in s.people.iter().skip(1).step_by(37) {
        word(serde_json::to_string(q).expect("json"));
        n += 1;
    }
    for f in s.lots.values().take(400) {
        word(serde_json::to_string(f).expect("json"));
    }
    for v in s.fleet.all.values().take(200) {
        word(serde_json::to_string(v).expect("json"));
    }
    assert!(n > 200);
    // ---- the whole of it, put away and opened again: the same people, bags and houses, and not a page
    let dir = std::env::temp_dir().join(format!("bloom-wrought-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    st.chests.insert((1, 2, 3), Bag::sized(4));
    let mut k = crate::save::Keeper::new(&dir);
    k.write(&crate::save::copy(&st, "Oakacre", false)).expect("written");
    let again = crate::save::Keeper::new(&dir).open(st.soc.land.clone(), Default::default()).expect("opened");
    assert!(again.soc.wrought.is_empty() && again.soc.next_wrought == 0 && again.chests == st.chests);
    for (a, b) in st.soc.people.iter().zip(&again.soc.people).skip(1) {
        assert!(a.bag == b.bag && a.wear == b.wear && a.droid == b.droid && a.closet == b.closet, "{}", a.name());
    }
    assert!(st.soc.lots.iter().all(|(l, f)| again.soc.lots.get(l).is_some_and(|g| g.stock == f.stock)));
    // ---- and with one of them in it, it is there again, and so is she
    let me = grown(&st.soc, 1)[0];
    let (no, who) = made(&mut st.soc, "lodestar", Class::Basic, me);
    st.look_everywhere_for_them();
    k.write(&crate::save::copy(&st, "Oakacre", false)).expect("written");
    let mut again = crate::save::Keeper::new(&dir).open(st.soc.land.clone(), Default::default()).expect("opened");
    assert_eq!(again.soc.page(no), st.soc.page(no));
    assert_eq!((again.soc.next_wrought, again.soc.p(who).droid.as_deref().map(|d| (d.berth, d.into))), (st.soc.next_wrought, Some((Berth::Wrought(no), Some(no)))));
    assert_eq!(found(&mut again, no), [(Where::Has(me), LODESTAR)]);
    assert_eq!(again.soc.whereabouts(who), again.soc.whereabouts(me));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn she_does_for_somebody_what_they_have_done_for_her() {
    let mut st = stage();
    let v = grown(&st.soc, 3);
    let (no, who) = made(&mut st.soc, "lantern", Class::Fembot, v[0]);
    let s = &mut st.soc;
    let tie = |s: &mut Society, who: Id, to: Id, like: f32, trust: f32, fear: f32| { let now = s.clock.t; let t = s.p_mut(who).tie_mut(to, now); (t.like, t.trust, t.fear) = (like, trust, fear); };
    tie(s, who, v[0], 0.0, 0.0, 0.0);
    if !s.p(who).wakeful() { s.wake(who, v[0]) }
    // (whoever asked her to her face has a little more of her than anybody else)
    assert!((s.will(no, v[0]) - 0.65).abs() < 1e-3 && (s.will(no, v[1]) - 0.5).abs() < 1e-3);
    tie(s, who, v[1], 0.8, 0.4, 0.0);
    tie(s, who, v[2], -0.6, -0.4, 0.8);
    assert!((s.will(no, v[1]) - 1.0).abs() < 1e-3 && s.will(no, v[2]) < 0.2);
    // ---- nobody has had a word for her for a week
    s.page_mut(no).expect("a page").spoken -= 7.25 * DAY;
    assert!((s.will(no, v[1]) - 0.5).abs() < 0.02, "{}", s.will(no, v[1]));
    s.a_word_for(no);
    assert!((s.will(no, v[1]) - 1.0).abs() < 1e-3);
    // ---- and it was a clamp that said yes for her
    s.page_mut(no).expect("a page").asked = Asked::Clamp;
    tie(s, who, v[1], 0.0, 0.0, 0.0);
    assert!((s.will(no, v[1]) - 0.3).abs() < 1e-3);
    s.switch_android(who, false, v[0]);
    assert_eq!(s.will(no, v[0]), 0.2, "dark");
    assert!(!s.is_given_a_cell(no, v[0]), "nobody has a cell for her");
    s.p_mut(v[0]).bag.slots.push(Some(Stack::new(CELL, 1)));
    assert!(s.is_given_a_cell(no, v[0]) && s.p(who).wakeful());
}

#[test]
fn it_wears_by_being_used_and_a_bench_puts_that_right() {
    let mut st = stage();
    let me = grown(&st.soc, 1)[0];
    let (no, who) = made(&mut st.soc, "lantern", Class::Fembot, me);
    let s = &mut st.soc;
    s.page_mut(no).expect("a page").grade = 4;
    s.shows_its_grade(no, me);
    let q = |s: &Society| s.p(me).bag.iter().find(|x| x.no() == no).expect("there").q;
    assert_eq!((q(s), s.page(no).map(|w| w.lit())), (2, Some(11)));
    for i in 1..=acts::WEARS {
        assert_eq!(s.is_used(no, me), i == acts::WEARS);
    }
    assert_eq!((q(s), s.page(no).map(|w| (w.grade, w.lit()))), (3, Some((3, 10))), "a grade less, and a day of hers");
    assert!(s.page(no).is_some_and(|w| w.beads >> 10 & 1 == 1), "the day on the scales goes last");
    assert!(s.is_mended_at_a_bench(no, me).is_err(), "it wants wire and oil");
    s.p_mut(me).bag.slots.extend([Some(Stack::new(WIRE, 2)), Some(Stack::new(OIL, 1))]);
    assert!(s.is_mended_at_a_bench(no, me).is_ok());
    assert_eq!((q(s), s.page(no).map(|w| (w.grade, w.mended, w.lit())), s.p(me).bag.count(WIRE), s.p(me).bag.count(OIL)), (2, Some((4, 1, 10)), 1, 0), "a day that has gone out does not come back");
    s.page_mut(no).expect("a page").oil -= 11.0 * DAY;
    assert!(s.squeaks(no));
    s.is_oiled(no);
    assert!(!s.squeaks(no));
    // ---- it is melted: and that is the end of her, that very second
    assert_eq!(s.is_melted_with_them(no, me), Some(who));
    assert!(!s.p(who).alive() && s.page(no).is_none());
}

/// At the one door, for the player and for anybody else.
#[test]
fn whoever_has_something_for_it_is_helped() {
    let mut st = stage();
    let v = grown(&st.soc, 3);
    let me = v[0];
    assert!(Does::ALL.iter().all(|d| st.soc.helped(me, *d).is_none()));
    for (k, d, much) in [("stick", Does::Lean, 0.62), ("stitch", Does::Sew, 0.8), ("stitch", Does::Close, 0.8), ("lantern", Does::Light, 9.0), ("lodestar", Does::Seek, 6.0), ("valuer", Does::Worth, 20.0), ("brolly", Does::Fall, 4.5), ("helve", Does::Dig, 6.4)] {
        let (no, _) = made(&mut st.soc, k, Class::Fembot, me);
        st.soc.page_mut(no).expect("a page").grade = 3;
        st.soc.shows_its_grade(no, me);
        let h = st.soc.helped(me, d).unwrap_or_else(|| panic!("{k} for {d:?}"));
        assert!((h.much - much).abs() < 1e-3 && h.no == no && h.grade == 3 && h.at == At::Bag, "{k}: {h:?}");
        assert!(st.soc.helped(v[1], d).is_none());
        taken_out(&mut st, no).expect("there");
    }
    // ---- a labourer's arm digs better than anybody's, and what is better does it better
    let (a, b) = (made(&mut st.soc, "helve", Class::Labor, me).0, made(&mut st.soc, "helve", Class::Fembot, me).0);
    for n in [a, b] { st.soc.page_mut(n).expect("a page").grade = 3; st.soc.shows_its_grade(n, me); }
    assert!(st.soc.helped(me, Does::Dig).is_some_and(|h| h.no == a && (h.much - 8.4).abs() < 1e-3 && h.item == HELVE_PICK));
    // ---- a key opens the doors that she had a key to, and no others
    let id = somebody(&mut st.soc, Class::Nandroid, v[2]);
    let own = st.soc.p(id).home.map(|h| (h.town, h.lot)).expect("a home");
    let no = st.soc.is_made_at_once(id, "latchkey", me).expect("made");
    let s = st.soc.goods_of(no, 0).remove(0);
    assert_eq!(s.id, LATCHKEY);
    st.soc.p_mut(me).bag.slots.push(Some(s));
    let opens: Vec<Place> = st.soc.lots.keys().copied().filter(|l| st.soc.opens_that(me, *l).is_some()).collect();
    assert_eq!(opens.len(), st.soc.page(no).expect("a page").opens.len());
    assert!(opens.contains(&own) && opens.len() <= 4);
    assert!(st.soc.helped(me, Does::Pick).is_some_and(|h| h.much > 0.45 && h.much <= 0.98));
    // ---- and a lame man with a stick is not so lame
    let q = st.soc.p_mut(v[1]);
    let mut r = Rng::new(9);
    q.hurt(crate::life::med::Part::ShinR, item::How::Crush, 60.0, 0.0, &mut r);
    let lame = q.gait();
    assert!(lame < 0.55, "{lame}");
    let s = made_stick(&mut st, me);
    st.soc.p_mut(v[1]).bag.slots.push(Some(s));
    assert!(st.soc.p(v[1]).gait() >= 0.62);
    assert!(st.soc.p(v[1]).bag.iter().any(|s| s.id == WALKING_STICK) && Verb::Pick != Verb::Open && st.soc.p(me).bag.count(STITCH) == 0);
}
