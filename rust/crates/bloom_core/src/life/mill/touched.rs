//! Whether it is so, for whoever reaches out in a works: that one reads on somebody what is on their zinc, that what one takes is in one's hand and nowhere else, that it goes back where it was
//! and the house goes on with it, and that whatever does not go there says why.

use super::bargain::{Brought, Way};
use super::counters::{at, comes, mill, seconds, somebody};
use super::desk::{Ticks, Why};
use super::lives::hung;
use super::touch::There;
use super::*;
use crate::droid::pressed::How;
use crate::droid::{Berth, Limb, Lump, Seat};
use crate::life::hands::{Then, Verb};
use crate::life::item::{Stack, COAL};
use crate::life::person::PLAYER;
use crate::life::stage::{Event, Stage};
use crate::life::works::Leave;
use bloom_mill::flow::{Tok, Where};
use bloom_mill::works::What;
use glam::Vec3;

/// Something lies on such a way, half way along it, and the player stands beside it.
fn lies(st: &mut Stage, l: Place, g: &Graph, way: &str, it: It) -> Tok {
    let mut d = Docket { lot: 7, begun: true, ..Docket::default() };
    st.soc.reads_the_scales(&it, &mut d);
    let t = g.tr(way);
    let f = &mut st.soc.works.mills.at_mut(l).expect("a works").works.flow;
    let tok = f.add(Where::Floor, None, Cargo { docket: d, it });
    f.put_at(tok, t, g.ways[t as usize].um / 2);
    stands_by(st, l, tok);
    tok
}
fn stands_by(st: &mut Stage, l: Place, tok: Tok) {
    let at = st.soc.where_on_the_line(key(l), tok).expect("it is somewhere").0;
    st.you.pos = at + Vec3::new(0.8, -1.0, 0.0);
    st.you.eye = st.you.pos + Vec3::Y * 1.6;
}
/// So many metres along a way, as the house has laid it.
fn along(m: &Mill, g: &Graph, way: &str, share: f32) -> There {
    let t = g.tr(way);
    There::On(t, crate::civ::own::mill::layout(m.house).ways[t as usize].track.long() * share)
}
fn an_arm(seed: u32) -> Lump {
    Lump::from(Limb::new(Class::Nandroid, 0, Seat::ArmL, seed))
}
/// Nobody and nothing is in two places, and whatever hangs there hangs where the books say.
fn in_order(st: &Stage, l: Place, g: &Graph) {
    if let Err(e) = mill(st, l).sound(g) { panic!("{e}"); }
    crate::life::made::tests::in_order(&st.soc);
}

/// Their number, their letter, how they are: that is on the zinc, and anybody can read it who stands under them. Of whoever is not in a works there is nothing to read; and of whoever waits in the
/// hall there is no number yet.
#[test]
fn what_is_on_the_zinc_is_what_one_reads() {
    let (mut st, l, g) = at(0, "strip");
    let who = somebody(&mut st.soc, l.0, Class::Nandroid);
    assert_eq!(st.on_the_plate(who), None);
    hung(&mut st.soc, l, &g, "loop14.2", &[who], 0);
    let lot = st.soc.works.mills.next_lot;
    let t = st.on_the_plate(who).expect("they hang there");
    assert!(t.starts_with(&format!("lot {lot}: no letter yet; ")), "{t}");
    let tok = mill(&st, l).token_of(who).expect("on the Line");
    st.soc.works.mills.at_mut(l).expect("a works").works.flow.tok_mut(tok).c.docket.letter = Letter::C;
    assert!(st.on_the_plate(who).is_some_and(|t| t.starts_with(&format!("lot {lot}: C, into the cube; "))), "{:?}", st.on_the_plate(who));
    // (it is somebody: one does not take them as one takes an arm)
    assert_eq!(st.of_the_works(l, tok), None);
    // ---- two in one block
    let o = somebody(&mut st.soc, l.0, Class::Fembot);
    st.soc.works.mills.at_mut(l).expect("a works").works.flow.tok_mut(tok).c.it = It::Pair(who, o);
    let name = st.soc.p(o).given.clone();
    assert!(st.on_the_plate(who).is_some_and(|t| t.ends_with(&format!("with {name} in the same block"))), "{:?}", st.on_the_plate(who));
}

/// An arm comes by on a belt. One reads on it whose it was; and it is in one's hand, and not on the belt any more; and one can lay it back between the others, or hang it on a peg, and from there on
/// the house goes on with it as if nothing had happened.
#[test]
fn an_arm_comes_off_a_belt_and_goes_back_on_to_it() {
    let (mut st, l, g) = at(0, "pegs");
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    st.you.slot = 2;
    let tok = lies(&mut st, l, &g, "pegs.wash", It::Part(an_arm(41)));
    let t = st.of_the_works(l, tok).expect("it lies there");
    assert!(t.verbs == [Verb::Take] && t.sub.starts_with("lot 7") && t.stack.is_some() && t.name == an_arm(41).label(), "{t:?}");
    assert_eq!(st.would_go_there(l, along(mill(&st, l), &g, "pegs.wash", 0.5)), None, "there is nothing in the hand yet");
    assert_eq!(st.takes_it_there(l, tok), Then::Nothing);
    assert_eq!((st.part_in_hand().map(|x| x.limb.seed), st.of_the_works(l, tok)), (Some(an_arm(41).limb.seed), None));
    in_order(&st, l, &g);
    // ---- and back
    let there = along(mill(&st, l), &g, "pegs.wash", 0.4);
    assert_eq!(st.would_go_there(l, there), Some(Ok("Put it on the belt")));
    st.lets_go_there(l, there).expect("there is room");
    assert!(st.part_in_hand().is_none());
    let on: Vec<Tok> = mill(&st, l).works.flow.lanes[g.tr("pegs.wash") as usize].q.iter().map(|q| q.0).collect();
    assert_eq!(on.len(), 1);
    assert!(mill(&st, l).works.docket(on[0]).is_some_and(|d| d.what == What::Limb), "{:?}", mill(&st, l).works.docket(on[0]));
    in_order(&st, l, &g);
    seconds(&mut st, l, 60.0);
    in_order(&st, l, &g);
    // ---- on a peg; and nothing goes where something hangs
    st.me().bag.slots[2] = Some(Stack::part(an_arm(42)));
    assert_eq!(st.would_go_there(l, There::Peg(5)), Some(Ok("Hang it up")));
    st.lets_go_there(l, There::Peg(5)).expect("the peg is free");
    st.me().bag.slots[2] = Some(Stack::part(an_arm(43)));
    assert!(matches!(st.would_go_there(l, There::Peg(5)), Some(Err(_))) && st.lets_go_there(l, There::Peg(5)).is_err());
    assert!(st.part_in_hand().is_some_and(|x| x.limb.seed == 43), "it is still in the hand");
    in_order(&st, l, &g);
}

/// Where there is no room there is none, and whoever stands there with an arm is told so; and a lump of coal is nobody's business.
#[test]
fn a_belt_that_is_full_is_full() {
    let (mut st, l, g) = at(0, "pegs");
    for k in 0..40u32 {
        st.me().bag.slots[0] = Some(Stack::part(an_arm(100 + k)));
        st.you.slot = 0;
        let there = along(mill(&st, l), &g, "pegs.wash", 0.5);
        match st.would_go_there(l, there) {
            Some(Ok(_)) => st.lets_go_there(l, there).expect("it said so"),
            Some(Err(e)) => { assert!(k >= 2 && e == "There is no room on it.", "{k}: {e}"); break; }
            None => panic!("{k}: there is a belt"),
        }
        assert!(k < 39, "forty arms lie on one belt");
    }
    in_order(&st, l, &g);
    st.me().bag.slots[0] = Some(Stack::new(COAL, 3));
    assert_eq!(st.would_go_there(l, along(mill(&st, l), &g, "pegs.wash", 0.5)), None);
    assert_eq!(st.would_go_there(l, There::Peg(1)), None);
}

/// A head goes by over the gallery in its cup, and somebody has it out of there; and puts it, or somebody else's, into one that goes by empty. It has a page, and a letter, and the house looks after it.
#[test]
fn a_head_goes_into_a_cup_that_goes_by_empty() {
    let (mut st, l, g) = at(0, "vault");
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    st.you.slot = 0;
    let who = somebody(&mut st.soc, l.0, Class::Fembot);
    let at = st.you.pos + Vec3::X * 0.8;
    st.put_android(who, Berth::Free, at);
    st.put_here(who, at);
    st.strip_part(PLAYER, who, Seat::Torso, Some(5)).expect("off");
    st.lift(PLAYER, who).expect("up");
    let (_, slot) = st.mind_the_hand(0, None);
    st.you.slot = slot;
    assert_eq!(st.part_in_hand().map(|x| x.limb.soul), Some(who));
    // (not on a belt for arms, and not on a peg)
    assert_eq!((st.would_go_there(l, along(mill(&st, l), &g, "pegs.wash", 0.5)), st.would_go_there(l, There::Peg(3))), (None, None));
    let there = along(mill(&st, l), &g, "ring21.2", 0.5);
    assert_eq!(st.would_go_there(l, there), Some(Ok("Put them in the cup")));
    st.lets_go_there(l, there).expect("there is a cup");
    let m = mill(&st, l);
    let tok = m.token_of(who).expect("they go round");
    assert!(st.part_in_hand().is_none() && m.page_of(who).is_some() && m.works.docket(tok).is_some_and(|d| d.what == What::Head && d.letter == Letter::H));
    assert_eq!(st.soc.p(who).droid.as_deref().map(|d| d.berth), Some(Berth::Line(key(l), tok)));
    in_order(&st, l, &g);
    // ---- on they go, and end up where heads end up
    seconds(&mut st, l, 400.0);
    in_order(&st, l, &g);
    let m = mill(&st, l);
    assert!(m.token_of(who).is_some_and(|t| m.works.flow.tok(t).at != Where::On(g.tr("ring21.2"))), "they still go round");
    // ---- and out again
    let tok = mill(&st, l).token_of(who).expect("still there");
    if matches!(mill(&st, l).works.flow.tok(tok).at, Where::On(_)) {
        stands_by(&mut st, l, tok);
        let at = st.soc.where_on_the_line(key(l), tok).expect("somewhere").0;
        st.put_here(who, at);
        if st.lift(PLAYER, who).is_ok() { assert!(mill(&st, l).token_of(who).is_none()); in_order(&st, l, &g); }
    }
}

/// Whoever has nothing to stand on can be hung in a frame that goes by empty. Whoever is half a metre each way cannot: there is nothing about them that a hook could go under.
#[test]
fn whoever_has_no_legs_is_hung_in_an_empty_frame() {
    let (mut st, l, g) = at(0, "hang");
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    st.you.slot = 0;
    let who = somebody(&mut st.soc, l.0, Class::Nandroid);
    let at = st.you.pos + Vec3::X * 0.8;
    st.put_android(who, Berth::Free, at);
    st.put_here(who, at);
    for (i, s) in [Seat::LegL, Seat::LegR, Seat::ArmL, Seat::ArmR].into_iter().enumerate() { st.strip_part(PLAYER, who, s, Some(5 + i)).expect("off"); }
    let frame = { let f = &mut st.soc.works.mills.at_mut(l).expect("a works").works.flow; let t = f.add(Where::Floor, None, Cargo { docket: Docket { what: What::Frame, framed: true, ..Docket::default() }, it: It::Frame }); f.put_at(t, g.tr("loop7.2"), 4_000_000); t };
    assert!(st.of_the_works(l, frame).is_some_and(|t| t.verbs == [Verb::Cling] && t.name == "empty frame"));
    st.lift(PLAYER, who).expect("up");
    let (_, slot) = st.mind_the_hand(0, None);
    st.you.slot = slot;
    assert_eq!(st.would_go_there(l, There::Frame(frame)), Some(Ok("Hang them in it")));
    st.lets_go_there(l, There::Frame(frame)).expect("the hooks stand open");
    assert_eq!(mill(&st, l).token_of(who), Some(frame));
    assert!(st.of_the_works(l, frame).is_none() && st.on_the_plate(who).is_some());
    in_order(&st, l, &g);
    seconds(&mut st, l, 120.0);
    in_order(&st, l, &g);
}

/// Somebody hangs on the Line with a coat on, by their own doing. Whoever hangs beside them has something to say to that; and nobody says it who is not awake.
#[test]
fn whoever_hangs_beside_one_has_something_to_say() {
    let (mut st, l, g) = at(0, "strip");
    let v = [somebody(&mut st.soc, l.0, Class::Nandroid), somebody(&mut st.soc, l.0, Class::Fembot)];
    hung(&mut st.soc, l, &g, "loop7.3", &v, 0);
    let tok = mill(&st, l).token_of(v[0]).expect("on the Line");
    stands_by(&mut st, l, tok);
    st.muster();
    st.events.clear();
    st.hangs_there_oneself(l);
    let said: Vec<_> = st.events.iter().filter_map(|e| match e { Event::Say { who, to, text, .. } => Some((*who, *to, text.clone())), _ => None }).collect();
    assert!(said.iter().any(|s| v.contains(&s.0) && s.1 == PLAYER && !s.2.is_empty()), "{said:?}");
}

/// Whatever a machine has hold of is not to be had; and a block of nobody in particular is more than anybody carries.
#[test]
fn what_is_in_a_machine_stays_there_until_it_stands() {
    let (mut st, l, g) = at(0, "scullery");
    let s = g.st("scullery");
    let tok = comes(&mut st, l, &g, s, It::Part(an_arm(9)), |_| {});
    seconds(&mut st, l, 20.0);
    if mill(&st, l).works.flow.get(tok).is_some_and(|t| t.at == Where::In(s)) && mill(&st, l).works.flow.runs(&g, s as usize) {
        stands_by(&mut st, l, tok);
        assert!(st.of_the_works(l, tok).is_some_and(|t| t.verbs.is_empty()));
        assert!(matches!(st.takes_it_there(l, tok), Then::Say(t) if t.contains("stopped first")));
    }
    assert!(mill(&st, l).works.flow.get(tok).is_some(), "it has been washed, and hangs somewhere");
    let block = lies(&mut st, l, &g, "cuber.stacker", It::Block(vec![an_arm(1), an_arm(2)]));
    assert!(st.of_the_works(l, block).is_some_and(|t| t.verbs.is_empty() && t.name == "cube" && t.sub.contains("2 pieces")));
    assert!(matches!(st.takes_it_there(l, block), Then::Say(_)) && mill(&st, l).works.flow.get(block).is_some());
}

/// Somebody has been pressed, and the player has them under one arm and the papers in the other hand. They go over the scales as what they are, and not up to the ring with the heads: they stand in the
/// Store with a ticket on them, awake; whoever pays what is on it has them under their arm again; and when they have been cut open there are their arms, and they are who they were.
#[test]
fn whoever_is_a_block_is_sold_as_one_and_is_who_they_were() {
    let (mut st, l, g) = at(0, "weigh");
    // (nobody has gone there on foot: they stand there)
    st.creative = true;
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
    // (on the floor of the shop, and not at the bottom of a well)
    let q = st.soc.the_house_there(l).expect("a house").inverse().transform_point3(st.soc.p(who).at.into());
    let (x0, z0, x1, z1) = crate::civ::own::mill::numbers::house(mill(&st, l).house).store;
    assert!(q.x > x0 as f32 && q.x < x1 as f32 + 1.0 && q.z > z0 as f32 && q.z < z1 as f32 + 1.0 && (q.y - 1.0).abs() < 0.5, "they stand at {q}, and the shop is {:?}", (x0, z0, x1, z1));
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
