//! A world from before there was a great works in either capital. The first time it is opened each of them has one: on ground that was nobody's (`civ/moves.rs`), under the number of the works that stood there until now. So everybody who has
//! to do with that house has to do with it still: who works there, who owns it, who has a ticket for somebody. Where the old one stood there is grass, and out of the grass come four stumps of iron.
//!
//! It goes in two halves, because half of it has to be done before anybody is there and half of it afterwards. [`the_capitals_move`] is about the ground: the town is laid out anew where it changes, and whatever of the ground has been written
//! down is drawn over; what somebody has built or dug there themselves stays. [`Stage::who_was_in_them_moves_as_well`] is about people: whoever was in the old house is in the new one, a head in its rack or in a cup of the river, whoever
//! hung there hangs there; whoever only stood about stands before the door; and nothing that lay about or was kept is lost.
//!
//! If there is no ground for it anywhere everything stays as it was, and is looked at again the next time.

use super::great_house::named;
use super::once::{inside, pavement};
use super::{built_in, key, Cargo, Id, It, Letter, Place, Step};
use crate::civ::history::{Kind, Settlement};
use crate::civ::land::Land;
use crate::civ::moves;
use crate::civ::own::great;
use crate::civ::own::machina::unmakes;
use crate::civ::place::Placed;
use crate::civ::town::{Town, WILD};
use crate::droid::Berth;
use crate::life::person::{Deed, PLAYER};
use crate::life::society::{News, Society};
use crate::life::stage::Stage;
use crate::rng::hash;
use crate::world::berths;
use crate::world::block::{shape, st, IRON_WEEP};
use crate::world::chunk::{Column, CS, HEIGHT};
use crate::world::gen::Generator;
use crate::world::props::{p, Prop};
use bloom_mill::flow::{Runs, St, Tok, Where};
use bloom_mill::plan_great::heir;
use bloom_mill::works::{Docket, What};
use glam::Vec3;
use rustc_hash::FxHashSet;
use std::sync::Arc;

/// So many pieces of furniture there never were in a works of a town.
const MANY: i64 = 700;

/// A works that has moved: which lot that is, how it stood, and what stood there that was somebody's own.
pub struct Moved {
    pub lot: Place,
    was: Arc<Placed>,
    left: Vec<Prop>,
}

/// What a town knows of a spot: nothing, where nobody has touched the ground.
fn spot(t: &Town, x: i32, z: i32) -> (u8, i16, u8, bool) {
    t.ix(x, z).map(|i| (t.tile.at(i), t.h2.at(i), t.hold.at(i), t.wet.at(i))).filter(|q| q.0 != WILD || q.2 > 0).unwrap_or((WILD, 0, 0, false))
}
/// New ground, new streets, and the old lot under grass, for every capital of theirs that has only a works like any town. `yours`: ground that is the player's; `saved`: whatever of the world has been written down, column by column.
pub fn the_capitals_move(land: &Arc<Land>, yours: &dyn Fn(i32, i32) -> bool, saved: &mut [Column]) -> Vec<Moved> {
    let mut out = vec![];
    for ti in 0..land.towns.len() as u16 {
        let t = land.towns[ti as usize].clone();
        if t.kind != Kind::Capital || great::of(t.culture).is_none() { continue; }
        let mut stand = (0..t.lots.len() as u16).filter(|i| unmakes(t.lots[*i as usize].order.arch) && land.stands((ti, *i)));
        let Some(i) = stand.next().filter(|i| !great::is_great(t.lots[*i as usize].order.arch) && stand.all(|k| !great::is_great(t.lots[k as usize].order.arch))) else { continue };
        let barred = |x: i32, z: i32| yours(x, z) || land.neighbour(ti, x, z) || land.high_road(x, z) || land.map.sight_at(x, z, 4).is_some();
        let s = Settlement { kind: t.kind, wealth: t.wealth, ..land.history.places[ti as usize].clone() };
        let Some(new) = moves::finds_ground(&land.map, &s, &t, i as usize, &barred) else { eprintln!("there is no ground for a great works in {}", s.name); continue };
        // ---- which columns that touches, of those that have been written down
        let stands = [t.lots[i as usize].stand, new.lots[i as usize].stand];
        let own = |x: i32, z: i32| stands.iter().any(|s| { let (w, d) = s.span(); x >= s.x && z >= s.z && x < s.x + w && z < s.z + d });
        let mut cols = FxHashSet::default();
        for z in new.z0..new.z0 + new.n { for x in new.x0..new.x0 + new.n { if own(x, z) || spot(&t, x, z) != spot(&new, x, z) { cols.insert((x.div_euclid(CS), z.div_euclid(CS))); } } }
        let near: Vec<usize> = (0..saved.len()).filter(|k| cols.contains(&(saved[*k].cx, saved[*k].cz))).collect();
        let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let before: Vec<Column> = near.iter().map(|k| gen.column(saved[*k].cx, saved[*k].cz)).collect();
        let was = land.raise(ti, i);
        // ---- four stumps
        {
            let mut worked = land.worked.write();
            for v in worked.values_mut() { v.retain(|c| !own(c.0[0], c.0[2])); }
            let (s, (w, d)) = (stands[0], stands[0].span());
            for (k, (a, b)) in [(3, 3), (w - 4, 3), (w - 4, d - 4), (3, d - 4)].into_iter().enumerate() {
                let (x, z) = (s.x + a, s.z + b);
                for y in 1..=1 + (hash(0x57, &[x as i64, z as i64, k as i64]) % 2) as i32 { worked.entry((x.div_euclid(CS), z.div_euclid(CS))).or_default().push(([x, s.y + y, z], st(IRON_WEEP, shape::POST))); }
            }
        }
        land.moves(new, i);
        let theirs: FxHashSet<u32> = (0..MANY).map(|k| (hash(0x9A0B, &[stands[0].x as i64, stands[0].z as i64, k]) & 0x7FFF_FFFF) as u32 | 1).collect();
        let mut left = vec![];
        for (k, b) in near.into_iter().zip(before) {
            let a = gen.column(b.cx, b.cz);
            left.extend(drawn_over(&mut saved[k], &b, &a, &own, &theirs));
        }
        out.push(Moved { lot: (ti, i), was, left });
    }
    out
}
/// Ground that has been written down is as it would be drawn now, wherever nobody has changed anything on it since; and on both lots in any case. Says what furniture stood there that belonged neither to the house nor to the street.
fn drawn_over(c: &mut Column, before: &Column, after: &Column, own: &dyn Fn(i32, i32) -> bool, theirs: &FxHashSet<u32>) -> Vec<Prop> {
    let (ox, oz) = (c.cx * CS, c.cz * CS);
    for z in 0..CS { for x in 0..CS {
        let all = own(ox + x, oz + z);
        for y in 0..HEIGHT {
            let (was, is, now) = (before.get(x, y, z), c.get(x, y, z), after.get(x, y, z));
            if is != now && (all || was != now && is == was) { c.set(x, y, z, now); }
        }
    } }
    let has = |v: &[Prop], id: u32| v.iter().any(|q| q.id == id);
    let mut left = vec![];
    let there = std::mem::take(&mut c.props);
    for q in there {
        if has(&after.props, q.id) { c.props.push(q); continue; }
        if has(&before.props, q.id) { continue; }
        if !own(q.pos[0].floor() as i32, q.pos[2].floor() as i32) { c.props.push(q); } else if !theirs.contains(&q.id) { left.push(q); }
    }
    // (what has been carried off out of the street since stays away, and what is new there is there)
    let new: Vec<Prop> = after.props.iter().filter(|q| !has(&before.props, q.id) && !has(&c.props, q.id)).cloned().collect();
    c.props.extend(new);
    c.rebuild_top();
    left
}

impl Stage {
    /// And everybody and everything that was in the old houses goes over into the new ones.
    pub fn who_was_in_them_moves_as_well(&mut self, all: Vec<Moved>) {
        let land = self.soc.land.clone();
        for m in all {
            let l = m.lot;
            let (now, entry) = (land.raise(l.0, l.1), land.towns[l.0 as usize].lots[l.1 as usize].entry);
            let (mut n, mut moved) = (0, (0, 0, 0));
            let mut next = |n: &mut usize| { *n += 1; pavement(&now, entry, *n - 1) };
            // ---- first the clockwork: whoever is in it hangs in the new one from now on
            let rides = self.soc.goes_over_into_the_great_one(l);
            // ---- the racks of the shop, from the door on; and whoever has no place there goes on to the river, if there is a cup free
            let door = Vec3::from(entry.map(|v| v as f32));
            let far = |q: &berths::Place| (Vec3::from(q.at) - door).length();
            let mut free: Vec<berths::Place> = berths::in_house(&now, l.1).into_iter().filter(|q| q.kind == p::HEAD_SHELF).collect();
            free.sort_by(|a, b| far(b).total_cmp(&far(a)).then(b.prop.cmp(&a.prop)).then(b.place.cmp(&a.place)));
            let here: Vec<Id> = self.soc.people.iter().skip(1).filter(|q| q.alive() && [&m.was, &now].iter().any(|h| inside(h, q.at[0], q.at[2]))).map(|q| q.id).collect();
            for id in here {
                let q = self.soc.p(id);
                match q.droid.as_ref().map(|d| (d.berth, d.torso.is_none())) {
                    Some((Berth::Line(..) | Berth::Held(_) | Berth::Bagged(_) | Berth::Wrought(_), _)) => {}
                    Some((Berth::Set(..), true)) => match free.pop() {
                        Some(k) => { self.put_android(id, Berth::Set(k.prop, k.place), Vec3::from(k.at)); self.soc.p_mut(id).perch_mut().kind = Some(k.kind); moved.0 += 1; }
                        None if rides && self.soc.has_a_cup(l, id) => moved.0 += 1,
                        None => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                    },
                    Some((Berth::Set(..), false)) => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                    _ => {
                        let at = next(&mut n);
                        if id == PLAYER { self.you.pos = at; }
                        self.soc.p_mut(id).at = at.into();
                        moved.1 += 1;
                    }
                }
            }
            // ---- whoever was on their way there sets out anew, for it is somewhere else
            let going: Vec<Id> = (PLAYER + 1..self.soc.errands.len() as Id).filter(|i| self.soc.errands[*i as usize].as_ref().is_some_and(|e| e.lot == Some(l))).collect();
            for id in going { self.soc.drop_errand(id); self.soc.next(id); }
            // ---- what lay about in the old house, and on the ground of the new one; and beasts that stood there
            moved.2 += self.whatever_lay_there(l, &m.was, &now, &m.left, &mut n, false);
            moved.2 += self.whatever_lay_there(l, &now, &now, &[], &mut n, false);
            for k in 0..self.herd.len() { if [&m.was, &now].iter().any(|h| inside(h, self.herd[k].pos.x, self.herd[k].pos.z)) { self.herd[k].pos = next(&mut n); } }
            // ---- and one line in the paper
            let name = land.history.places[l.0 as usize].name.clone();
            let text = format!("the old scrap works of {name} has been pulled down, and a great one stands at the edge of the city");
            let t = self.soc.clock.t;
            self.soc.towns[l.0 as usize].news.push(News { t, town: l.0, act: Deed::Built, by: 0, to: 0, text: text.clone() });
            self.soc.notable.push(News { t, town: l.0, act: Deed::Built, by: 0, to: 0, text });
            eprintln!("the works of {name} has moved: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2);
        }
    }
}

impl Society {
    /// The clockwork of a works that is a great one now. Its books are the same books: every page, every order, what is in the tanks, who works there. Everybody who hung in the old one hangs in the new one; a head that was in it anywhere
    /// rides on the river; whoever had been pressed already lies in the Store; and whoever ran a machine runs the one that has taken its place. Whatever was only a part of somebody goes into the Store. Says whether there is such a
    /// clockwork.
    fn goes_over_into_the_great_one(&mut self, l: Place) -> bool {
        let house = great::house_of(self.drawn(l));
        let Some(k) = self.works.mills.all.iter().position(|m| m.0 == l) else { return false };
        let (_, mut old) = self.works.mills.all.remove(k);
        let mills = &mut self.works.mills;
        mills.plans.remove(&l);
        mills.racks.remove(&l);
        mills.going.retain(|k, _| k.0 != l);
        self.a_great_one_is_built(l, house);
        let Some(g) = self.plan_at(l) else { return false };
        // ---- the books, in which a station has the number that its heir has now
        let was = std::mem::take(&mut old.names[0]);
        let now_is = |s: St| was.get(s as usize).and_then(|n| named(&g, n));
        for t in &mut old.lots { for (_, x) in &mut t.steps { if let Step::Ended(s) = x { *s = now_is(*s).unwrap_or(0); } } }
        for h in &mut old.crew { h.at = None; if let Some(n) = heir(&h.post) { h.post = n.into(); } }
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let first = std::mem::take(&mut m.lots);
        m.lots = old.lots;
        m.lots.extend(first);
        m.minds.append(&mut old.minds);
        (m.gate, m.orders, m.store, m.tank, m.off, m.crew, m.hired) = (old.gate, old.orders, old.store, old.tank, old.off, old.crew, old.hired);
        (m.guests, m.asks, m.shift, m.dinner, m.dials, m.due, m.asked) = (old.guests, old.asks, old.shift, old.dinner, old.dials, old.due, old.asked);
        // ---- whoever ran a machine
        for (s, _, id) in old.built {
            let place = now_is(s).and_then(|s| {
                let Runs::Heads(n) = g.posts[s as usize].runs else { return None };
                let m = self.works.mills.at(l)?;
                (0..n).find(|k| !m.built.iter().any(|b| (b.0, b.1) == (s, *k))).map(|k| (s, k))
            });
            match place {
                Some((s, k)) => {
                    if let Some(m) = self.works.mills.at_mut(l) { m.built.push((s, k, id)); }
                    if let Some(d) = self.people[id as usize].droid.as_deref_mut() { d.berth = Berth::Line(key(l), built_in(s, k)); }
                }
                None => if !self.is_let_onto_the_river(l, &g, id, 0) { self.into_the_store(l, Cargo { docket: Docket { what: What::Head, ..Docket::default() }, it: It::Soul(id) }); },
            }
        }
        // ---- whoever hung there, or lay in something, and whatever there was of people
        for t in std::mem::take(&mut old.works.flow.toks) {
            let lot = t.c.docket.lot;
            match t.c.it {
                It::Soul(id) if t.c.docket.what == What::Cube => { self.into_the_store(l, t.c); self.lies_in_the_shop(l, id); }
                It::Soul(id) => {
                    let head = self.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none());
                    let hangs = if head { self.is_let_onto_the_river(l, &g, id, lot) } else { self.is_hung_up_again(l, id, &t.c.docket) };
                    if !hangs { self.into_the_store(l, Cargo { docket: Docket { what: if head { What::Head } else { What::Trunk }, lot, ..Docket::default() }, it: It::Soul(id) }); }
                }
                It::Pair(a, b) => { self.into_the_store(l, t.c); for id in [a, b] { self.lies_in_the_shop(l, id); } }
                It::Load(x) => if let Some(m) = self.works.mills.at_mut(l) { m.tank[x.of as usize] += x.grams as u64; },
                It::Frame => {}
                _ => self.into_the_store(l, t.c),
            }
        }
        true
    }
    /// Somebody who was in a rack for which there is no place any more rides on the river.
    fn has_a_cup(&mut self, l: Place, id: Id) -> bool {
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(0, |t| t.no);
        self.plan_at(l).is_some_and(|g| self.is_let_onto_the_river(l, &g, id, lot))
    }
    /// Into a frame of the great house in which there is only a trunk that was nobody's. False: there is none like that.
    fn is_hung_up_again(&mut self, l: Place, id: Id, had: &Docket) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        let v: Vec<Tok> = m.works.flow.toks.iter().filter(|t| t.c.docket.framed && !t.c.docket.some && t.c.docket.what == What::Trunk && t.c.docket.limbs() >= 2 && matches!(t.at, Where::On(_))).map(|t| t.id).collect();
        if v.is_empty() { return false; }
        // (not one beside the other, but all over the house)
        let t = v[(id as usize).wrapping_mul(7919) % v.len()];
        let was = m.works.flow.tok(t).c.docket.clone();
        let mut d = Docket { framed: true, once: was.once, clips: was.clips, since: was.since, looked: was.looked, lot: had.lot, order: had.order, errand: had.errand, how: had.how.clone(), ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        d.letter = if d.big() { Letter::B } else if matches!(had.letter, Letter::A | Letter::B | Letter::C | Letter::D) { had.letter } else { Letter::A };
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c = Cargo { docket: d, it: It::Soul(id) }; }
        self.is_there_now(l, t);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::made::tests::in_order;
    use crate::civ::history::{History, NOW};
    use crate::life::folk;
    use crate::save::{copy, Keeper};
    use crate::time::Clock;
    use crate::world::chunk::Store;
    use crate::world::map::Map;

    /// A world as it was on its first morning before there were any great works.
    fn before(seed: u64) -> Society {
        let m = Arc::new(Map::generate(seed));
        let mut h = History::write(&m);
        for i in 0..h.places.len() { h.places[i].great = false; }
        let clock = Clock::new(NOW, 4);
        let land = Land::settle(m, h, &|_, _| {});
        let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
        Society::new(Arc::new(land), clock, people, lots, seed)
    }

    /// A world that was put away before there was a great works in a capital is opened. There is one in each now, under the number of the old one; nobody has died of it, and nobody is in two places or in none; whoever hung there hangs there, a
    /// head rides on the river or stands in a rack that is there, whoever worked there works there; whatever lay about lies about; and it goes on. And when it is put away and opened once more it is what it was.
    #[test]
    fn when_a_capital_gets_a_great_works_everybody_goes_along() {
        let dir = std::env::temp_dir().join(format!("bloom-capitals-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = before(5);
        s.advance(s.clock.t + 300.0);
        let map = s.land.map.clone();
        let old: Vec<Place> = s.works.mills.all.iter().map(|m| m.0).filter(|l| s.land.towns[l.0 as usize].kind == Kind::Capital && !great::is_great(s.drawn(*l))).collect();
        assert!(!old.is_empty(), "there is a capital with a works like any town");
        let st = Stage::new(s, Arc::new(Store::default()));
        // ---- who is in there, and who has to do with it
        let souls = |st: &Stage, l: Place| -> Vec<Id> { let m = st.soc.works.mills.at(l).expect("a works"); let mut v: Vec<Id> = m.souls().map(|s| s.1).chain(m.built.iter().map(|b| b.2)).collect(); v.sort_unstable(); v };
        let alive = |st: &Stage| -> Vec<Id> { st.soc.people.iter().skip(1).filter(|q| q.alive()).map(|q| q.id).collect() };
        let posts = |st: &Stage, l: Place| st.soc.people.iter().filter(|q| q.alive() && q.post.is_some_and(|p| (p.town, p.lot) == l)).count();
        let (had, folk, work) = (old.iter().map(|l| souls(&st, *l)).collect::<Vec<_>>(), alive(&st), old.iter().map(|l| posts(&st, *l)).collect::<Vec<_>>());
        Keeper::new(&dir).write(&copy(&st, "Oakacre", false)).expect("written");
        drop(st);
        let open = |great: bool| {
            let mut k = Keeper::new(&dir);
            let land = Arc::new(k.land(map.clone(), &|_, _| {}).expect("its land"));
            k.open_with(land, Arc::<Store>::default(), great).expect("it opens")
        };
        let mut st = open(true);
        assert_eq!(alive(&st), folk, "nobody has died of it, and nobody has come of it");
        for (k, l) in old.iter().enumerate() {
            assert!(great::is_great(st.soc.drawn(*l)), "{l:?} has a great one");
            let g = st.soc.plan_at(*l).expect("its plan");
            let m = st.soc.works.mills.at(*l).expect("its clockwork");
            assert_eq!(m.house, great::house_of(st.soc.drawn(*l)));
            m.sound(&g).unwrap_or_else(|e| panic!("{l:?}: {e}"));
            // ---- everybody who was in it is in it, or upstairs, and nowhere else
            let now: FxHashSet<Id> = souls(&st, *l).into_iter().collect();
            let house = st.soc.land.raise(l.0, l.1);
            for id in &had[k] {
                let q = st.soc.p(*id);
                assert!(now.contains(id) || inside(&house, q.at[0], q.at[2]), "{} was in the old works and is at {:?}", q.name(), q.at);
            }
            let rides = had[k].iter().filter(|i| now.contains(i)).count();
            assert!(rides * 10 >= had[k].len() * 7, "of {} who were in it only {rides} are", had[k].len());
            assert_eq!(posts(&st, *l), work[k], "whoever worked there works there");
        }
        in_order(&st.soc);
        // ---- it goes on, and it can be put away and opened again
        let t = st.soc.clock.t;
        st.soc.advance(t + 60.0);
        for l in &old { let g = st.soc.plan_at(*l).expect("its plan"); st.soc.works.mills.at(*l).expect("there").sound(&g).unwrap_or_else(|e| panic!("an hour later: {l:?}: {e}")); }
        let folk = alive(&st);
        Keeper::new(&dir).write(&copy(&st, "Oakacre", false)).expect("written");
        let was: Vec<Vec<Id>> = old.iter().map(|l| souls(&st, *l)).collect();
        drop(st);
        let st = open(true);
        assert_eq!(alive(&st), folk);
        for (k, l) in old.iter().enumerate() { assert_eq!(souls(&st, *l), was[k], "{l:?}: whoever was in it is in it"); }
        in_order(&st.soc);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
