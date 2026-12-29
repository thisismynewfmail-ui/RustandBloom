R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'rust/crates/bloom_core/src/life/mill/routes.rs'; s=open(p).read()
a='''            let mut d = Docket { letter: a.letter, clips: a.clips, ..Docket::default() };
            self.reads_the_scales(&it, &mut d);
            // (a cube is not hung up again: it goes on the floor of the shop, with a ticket)
'''
assert a in s
s=s.replace(a,'''            // (whoever has been pressed has no trunk any more that anybody could see. They are not a head because of that)
            let flat = match &it { It::Soul(id) => self.p(*id).droid.as_deref().is_some_and(super::victims::is_flat), It::Part(x) => x.pressed.is_some(), _ => false };
            let mut d = Docket { letter: a.letter, clips: a.clips, what: if flat { What::Cube } else { What::default() }, ..Docket::default() };
            self.reads_the_scales(&it, &mut d);
            // (a cube is not hung up again: it goes on the floor of the shop, with a ticket)
''',1)
open(p,'w').write(s)

p=R+'rust/crates/bloom_core/src/life/mill/touched.rs'; s=open(p).read()
s=s.replace('''use super::counters::{at, comes, mill, seconds, somebody};
''','''use super::bargain::{Brought, Way};
use super::counters::{at, comes, mill, seconds, somebody};
use super::desk::{Ticks, Why};
''',1)
s=s.replace('''use crate::droid::{Berth, Limb, Lump, Seat};
''','''use crate::droid::pressed::How;
use crate::droid::{Berth, Limb, Lump, Seat};
''',1)
s=s.replace('''use crate::life::stage::{Event, Stage};
''','''use crate::life::stage::{Event, Stage};
use crate::life::works::Leave;
''',1)
s=s.rstrip()+'''

/// Somebody has been pressed, and the player has them under one arm and the papers in the other hand. They go over the scales as what they are, and not up to the ring with the heads: they stand in the
/// Store with a ticket on them, awake; whoever pays what is on it has them under their arm again; and when they have been cut open there are their arms, and they are who they were.
#[test]
fn whoever_is_a_block_is_sold_as_one_and_is_who_they_were() {
    let (mut st, l, g) = at(0, "weigh");
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    st.you.slot = 0;
    let who = somebody(&mut st.soc, l.0, Class::Nandroid);
    st.soc.give_android(who, PLAYER);
    let name = st.soc.p(who).given.clone();
    assert!(st.soc.is_pressed(who, PLAYER, Leave::Papers, How::Cube, Vec3::ZERO, 0.0, 7, None));
    let by = st.you.pos + Vec3::X * 0.8;
    st.put_android(who, Berth::Free, by);
    st.put_here(who, by);
    st.lift(PLAYER, who).expect("up");
    let (_, slot) = st.mind_the_hand(0, None);
    st.you.slot = slot;
    // ---- over the scales
    let h = st.brings_there(l).into_iter().find(|h| h.who == who).expect("one has them with one");
    assert!(h.why.is_none() && h.pays > 0.0, "{h:?}");
    let left = st.gives_there(l, Brought::Who(who), Way::Sell, Ticks::default(), Why::None).expect("they take cubes");
    assert!(left.coins > 0.0 && left.lot > 0 && st.part_in_hand().is_none(), "{left:?}");
    for _ in 0..40 {
        if st.store_there(l).iter().any(|s| s.stall.who == who) { break; }
        seconds(&mut st, l, 5.0);
    }
    let s = st.store_there(l).into_iter().find(|s| s.stall.who == who).unwrap_or_else(|| panic!("they are not in the Store: {:?}", st.soc.where_it_hangs(who)));
    assert!(s.stall.board == "cubes" && s.stall.name == name && s.stall.lot == left.lot && s.on, "{s:?}");
    in_order(&st, l, &g);
    // ---- and back
    st.me().coins = 500.0;
    st.buys_there(l, s.stall.what).expect("they can be had");
    let d = st.soc.p(who).droid.as_deref().expect("made");
    assert!(d.owner == PLAYER && d.block().is_some() && st.soc.p(who).wakeful());
    assert!(st.store_there(l).iter().all(|s| s.stall.who != who));
    in_order(&st, l, &g);
    // ---- and light, down one side
    assert!(st.soc.is_opened(who, PLAYER).contains(&Seat::Torso));
    let q = st.soc.p(who);
    assert!(q.alive() && q.given == name && q.droid.as_deref().is_some_and(|d| d.block().is_none() && d.torso.is_some()));
    crate::life::made::tests::in_order(&st.soc);
}
'''
open(p,'w').write(s)
