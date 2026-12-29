# seventh piece: tests of what becomes of a world whose works were drawn otherwise
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
p=C+'rust/crates/bloom_core/src/life/mill/once.rs'
s=open(p).read()
assert '#[cfg(test)]' not in s
s=s.rstrip('\n')+'''

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::{Class, Seat};
    use crate::life::bay::tests::{both, visit};
    use crate::life::made::tests::in_order;
    use crate::life::made::Draft;
    use crate::life::person::Role;
    use crate::world::block::STONE;

    fn at(p: &Placed, (x, y, z): (i32, i32, i32)) -> Vec3 {
        let (a, b) = p.stand.point(x as f32 + 0.5, z as f32 + 0.5);
        Vec3::new(a, (p.stand.y + y) as f32, b)
    }
    /// Somewhere in the house on the first floor down: with room for somebody, or in the middle of a wall.
    fn somewhere(p: &Placed, room: bool) -> Vec3 {
        let (w, d) = (p.stand.w, p.stand.d);
        (3..d - 3).flat_map(|z| (3..w - 3).map(move |x| (x, -6, z))).map(|c| at(p, c)).find(|v| has_room(p, *v, 2) == room && has_room(p, *v, 1) == room).expect("there is such a place")
    }
    fn a_head(st: &mut Stage, l: Place) -> Id {
        let culture = st.soc.land.towns[l.0 as usize].culture;
        let id = st.soc.make_android(&Draft::new(Class::Basic, Role::Servant, l.0, culture), [0.0, 70.0, 0.0]);
        let who = st.soc.mortals(l.0 as usize).find(|i| { let q = st.soc.p(*i); *i > PLAYER && q.adult(&st.soc.clock) && q.home.is_some() && q.role != Role::Stock }).expect("somebody with a door of their own");
        st.soc.give_android(id, who);
        for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) { st.soc.p_mut(id).droid.as_mut().expect("made").take(q); }
        st.refit(id);
        id
    }
    /// The house has been drawn otherwise since this world was put away. Whoever has room where they are stays there; whoever stands where there is a wall now stands before the door; a head stays in its rack, or is
    /// in another of the same sort if that one is gone; and whatever lay in the wall lies on the pavement.
    #[test]
    fn when_a_works_is_drawn_anew_nobody_is_in_a_wall_and_nothing_is_lost() {
        let (mut st, _, l) = visit();
        let p = st.soc.land.raise(l.0, l.1);
        let (free, wall) = (somewhere(&p, true), somewhere(&p, false));
        let two: Vec<Id> = st.soc.people.iter().skip(2).filter(|q| q.alive() && q.droid.is_none() && q.town == l.0).map(|q| q.id).take(2).collect();
        for (i, v) in [(two[0], free), (two[1], wall)] { st.soc.p_mut(i).at = v.into(); }
        // ---- two heads: one in a rack that is there, one in a rack that nobody knows any more
        let heads = [a_head(&mut st, l), a_head(&mut st, l)];
        let racks: Vec<berths::Place> = berths::in_house(&p, l.1).into_iter().filter(|k| k.kind == p::HEAD_SHELF).collect();
        let taken: FxHashSet<(u32, u8)> = st.soc.people.iter().skip(1).filter_map(|q| match q.droid.as_ref()?.berth { Berth::Set(a, b) => Some((a, b)), _ => None }).collect();
        let mine = racks.iter().find(|k| !taken.contains(&(k.prop, k.place))).map(|k| (k.prop, k.place, Vec3::from(k.at))).expect("a rack with a place in it");
        for (i, k) in [(heads[0], (mine.0, mine.1)), (heads[1], (3, 0))] {
            st.put_android(i, Berth::Set(k.0, k.1), mine.2);
            st.soc.p_mut(i).perch_mut().kind = Some(p::HEAD_SHELF);
        }
        // ---- two things: one on the floor, one in the wall
        let n = st.things.len();
        for (i, v) in [(1, free), (2, wall)] { st.things.push(Thing { id: 900_000 + i, stack: Stack::new(goods(p::CHAIR), 1), pos: v, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 }); }
        st.the_works_are_drawn_anew(vec![]);
        let before = |v: Vec3| !inside(&p, v.x, v.z) && { let (_, z) = p.stand.uncell(v.x.floor() as i32, v.z.floor() as i32); (-8..0).contains(&z) };
        assert_eq!(Vec3::from(st.soc.p(two[0]).at), free, "whoever has room stays");
        assert!(before(Vec3::from(st.soc.p(two[1]).at)), "whoever was in the wall is before the door: {:?}", st.soc.p(two[1]).at);
        assert_eq!(st.things.len(), n + 2);
        let thing = |i: u32| st.things.iter().find(|t| t.id == 900_000 + i).expect("it is there").pos;
        assert!(thing(1) == free && before(thing(2)), "{:?} {:?}", thing(1), thing(2));
        let berth = |i: Id| st.soc.p(i).droid.as_ref().unwrap().berth;
        assert_eq!(berth(heads[0]), Berth::Set(mine.0, mine.1));
        let Berth::Set(a, b) = berth(heads[1]) else { panic!("the other head is in no rack: {:?}", berth(heads[1])) };
        assert!(racks.iter().any(|k| (k.prop, k.place) == (a, b)) && (a, b) != (mine.0, mine.1), "it is in another rack of the same sort");
        in_order(&st.soc);
    }
    /// The first time: heads go into the racks from the door on, whoever was in the yard is before it, and whatever was there is there still.
    #[test]
    fn when_a_yard_becomes_a_works_everybody_is_somewhere() {
        let (mut st, _, l) = visit();
        let p = st.soc.land.raise(l.0, l.1);
        let mid = at(&p, (p.stand.w / 2, 1, p.stand.d / 2));
        let who = st.soc.people.iter().skip(2).find(|q| q.alive() && q.droid.is_none() && q.town == l.0).expect("somebody").id;
        st.soc.p_mut(who).at = mid.into();
        let head = a_head(&mut st, l);
        st.put_android(head, Berth::Set(3, 0), mid);
        let (n, folk) = (st.things.len(), st.soc.people.iter().filter(|q| q.alive()).count());
        st.things.push(Thing { id: 900_001, stack: Stack::new(goods(p::CHAIR), 1), pos: mid, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
        let bought = Prop { id: 77, kind: p::CHAIR, pos: mid.into(), yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 5 };
        st.the_yards_are_works(vec![bought]);
        assert!(!inside(&p, st.soc.p(who).at[0], st.soc.p(who).at[2]));
        assert_eq!((st.things.len(), st.soc.people.iter().filter(|q| q.alive()).count()), (n + 2, folk));
        assert!(st.things.iter().skip(n).all(|t| !inside(&p, t.pos.x, t.pos.z)));
        let racks = berths::in_house(&p, l.1);
        let Some(Berth::Set(a, b)) = st.soc.p(head).droid.as_ref().map(|d| d.berth) else { panic!("the head is in no rack") };
        assert!(racks.iter().any(|k| (k.prop, k.place, k.kind) == (a, b, p::HEAD_SHELF)));
        in_order(&st.soc);
    }
    /// The ground itself: a stone in the middle of the shaft is not there any more, the house's own furniture is that of today, and whatever somebody else had put there is handed back.
    #[test]
    fn the_ground_under_a_works_is_as_it_is_drawn_today() {
        let (s, _, l) = both();
        let p = s.land.raise(l.0, l.1);
        let g = at(&p, (p.stand.w / 2, -10, p.stand.d / 2));
        let (x, y, z) = (g.x.floor() as i32, g.y as i32, g.z.floor() as i32);
        let mut c = Column::empty(x >> 5, z >> 5);
        for (_, q) in works(&s.land).iter().filter(|q| q.1.touches(c.cx, c.cz)) { q.stamp(&mut c); }
        let (was, own) = (c.clone(), c.props.len());
        c.set(x & 31, y, z & 31, STONE);
        c.props.push(Prop { id: 77, kind: p::CHAIR, pos: [g.x, g.y, g.z], yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 5 });
        let back = Over::new(&s.land).over(&mut c);
        assert_eq!((back.len(), back[0].id, c.props.len()), (1, 77, own));
        for y in 0..crate::world::chunk::HEIGHT { for z in 0..32 { for x in 0..32 { assert_eq!(c.get(x, y, z), was.get(x, y, z), "at {x} {y} {z}"); } } }
    }
}
'''
open(p,'w').write(s)
print('applied 7')
