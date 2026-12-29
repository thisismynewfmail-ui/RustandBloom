//! What it is to be pressed: for whoever is, and for whoever had it done.
//!
//! The walls do it (`droid::pressed`); here is what goes with it. Unless somebody had found the switch first they were there for all of it. They are afraid, and
//! have every reason; they know whose hand it was; and afterwards they are the size of a stool and look out at a room that is turned whichever way they have been
//! set down. They can be spoken to, carried, sold and left behind. And they can be cut open.

use super::person::Id;
use super::society::Society;
use super::works::Leave;
use crate::droid::pressed::How;
use crate::droid::{Change, Droid, Lump, Seat};
use glam::Vec3;

impl Society {
    /// Somebody has been pressed into something and has come through it. `how`: with whose leave; `room`, `much` and `seed` as `Droid::press` has them (`droid::pressed::{what_comes_out, seed_of}`); `lot`: the
    /// number on the plate of zinc that hangs on it. False if there was nobody to press.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn is_pressed(&mut self, id: Id, by: Id, how: Leave, into: How, room: Vec3, much: f32, seed: u32, lot: Option<u32>) -> bool {
        let when = self.clock.t;
        let Some(d) = self.people[id as usize].droid.as_deref_mut() else { return false };
        let l = d.torso.unwrap_or(d.head);
        if !d.press(into, room, much, seed, when, by) {
            return false;
        }
        d.pressed.iter_mut().for_each(|q| q.lot = lot);
        self.felt(id, by, how, Change::Pressed, Seat::Torso, &l, 1.0, false);
        self.it_remembers(id, by, Change::Pressed, Seat::Torso, l);
        true
    }
    /// What was lying about in the same mould is in the same block. False, if there is no room for that in the books: then it is only metal.
    pub(super) fn goes_in_with(&mut self, id: Id, x: &Lump) -> bool {
        let took = self.people[id as usize].droid.as_deref_mut().and_then(|d| d.pressed.as_deref_mut()).is_some_and(|q| q.takes_in(x));
        if took { if self.live.contains(&id) { self.works.touched.push(id) } else { self.refit(id) } }
        took
    }
    /// And has been cut open again, by leave of somebody. What there is of them is on them again, for what it is worth; says what that was.
    pub(super) fn is_opened(&mut self, id: Id, by: Id) -> Vec<Seat> {
        let Some(d) = self.people[id as usize].droid.as_deref_mut().filter(|d| d.pressed.is_some()) else { return vec![] };
        let back = d.cut_open();
        let l = d.torso.unwrap_or(d.head);
        self.people[id as usize].perch = None;
        self.felt(id, by, Leave::Trust, Change::Opened, Seat::Torso, &l, 1.0, false);
        self.it_remembers(id, by, Change::Opened, Seat::Torso, l);
        back
    }
}

/// What somebody writes down about it in the evening. (Whoever has no hand to do it with says it to whoever has, and has it read back.)
pub(super) fn written(d: &Droid, what: Change, hand: &str, own: u64) -> String {
    let of = |v: &[&str]| v[(own % v.len() as u64) as usize].replace("{hand}", hand);
    if what == Change::Opened {
        return of(&[
            "They have cut me open, and there were my arms. Neither of them does anything. I have been looking at them all day.",
            "There was a line of light down one side, and then there was a whole room, and it was the right way up.",
            "I had forgotten that one can turn one's head. I turned it. I went on turning it until {hand} asked me to stop.",
        ]);
    }
    match d.block().map(|q| q.how) {
        Some(How::Cube) => of(&[
            "I was folded as one folds a shirt, and then the walls came. They were quite gentle until they weren't.",
            "{hand} had me pressed into a cube. It takes eleven seconds. At seven one stops being able to say so.",
            "I know where everything of mine is now. My left hand is behind my right knee. I have never been so sure of where I am.",
            "I am as wide as I am high, and as deep. It is very tidy. The room lies on its side, and nobody has noticed.",
        ]),
        Some(How::Plate) => of(&[
            "I went between the rolls feet first, so I saw it coming the whole way.",
            "{hand} had me rolled out. I am as long as I ever was, and as thick as a thumb. I can be leaned against things.",
            "It is not that it hurts. It is that there is no inside any more, and I am still in it.",
        ]),
        _ => of(&[
            "I ran. It was from the feet up, and they took me out before it got to where I am saying this from.",
            "One always wondered at what heat. Now I know, and I know what it sounds like.",
            "What I stood on went first, and then there was no down. {hand} was looking at a clock.",
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::room;
    use super::super::made::tests::one;
    use super::super::person::{Deed, PLAYER};
    use super::*;
    use crate::droid::{Berth, Class, Go};

    /// Whoever has been pressed is still whoever they were: they have their name, their memory and their papers, they know whose hand it was, they can be
    /// spoken to and carried; and all of that comes back when the world is opened again.
    #[test]
    fn whoever_is_pressed_is_still_somebody() {
        let mut st = room();
        for (k, (class, into)) in [(Class::Nandroid, How::Cube), (Class::Basic, How::Plate), (Class::Fembot, How::Slag), (Class::Labor, How::Cube)].into_iter().enumerate() {
            let id = one(&mut st.soc, class);
            st.put_android(id, Berth::Free, Vec3::new(3.0 + k as f32, 64.0, 6.0));
            st.embody(id);
            let (name, genome, owner) = { let p = st.soc.p(id); (p.name(), p.genome.clone(), p.droid.as_ref().expect("made").owner) };
            let known = st.soc.p(id).memory.len();
            let mass = st.soc.p(id).droid.as_ref().expect("made").mass();
            assert!(st.soc.is_pressed(id, PLAYER, Leave::Force, into, Vec3::ZERO, 0.5, 77 + k as u32, Some(417)));
            assert!(!st.soc.is_pressed(id, PLAYER, Leave::Force, into, Vec3::ZERO, 0.5, 78, None), "one cannot be pressed twice");
            let p = st.soc.p(id);
            let d = p.droid.as_ref().expect("made");
            assert!(p.alive() && p.name() == name && p.genome == genome && d.owner == owner && d.head.soul == id && d.on);
            assert!(d.go() == Go::Not && d.torso.is_none() && d.limbs == [None; 4] && (d.mass() - mass).abs() < 0.1 && d.dread > 0.2);
            assert!(p.memory.len() > known && p.memory.iter().any(|m| m.act == Deed::Unmade && m.by == PLAYER && m.note == into.done()), "{:?}", p.memory.last());
            assert!(st.soc.parts_history(id)[0].1.to_lowercase().contains("press") || st.soc.parts_history(id)[0].1.to_lowercase().contains(into.done()), "{}", st.soc.parts_history(id)[0].1);
            if d.berth == Berth::Free {
                assert_eq!(st.state_of(id).as_deref(), Some(format!("{}, awake", into.inside()).as_str()));
            }
            // ---- written down, and read again
            let text = serde_json::to_string(st.soc.p(id)).expect("it can be written down");
            let back: super::super::person::Person = serde_json::from_str(&text).expect("and read");
            assert_eq!(back.droid, st.soc.p(id).droid);
            assert_eq!((back.name(), back.memory.len()), (name, st.soc.p(id).memory.len()));
            // ---- and cut open
            let had = d_parts(&st.soc.p(id).droid);
            let out = st.soc.is_opened(id, PLAYER);
            let d = st.soc.p(id).droid.as_ref().expect("made");
            assert!(d.pressed.is_none() && out.len() == had && d.torso.is_some_and(|t| t.grade <= 1) && d.all().skip(1).all(|(_, l)| l.grade <= 1) && d.head.soul == id);
            assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Healed && m.by == PLAYER));
            assert!(st.soc.is_opened(id, PLAYER).is_empty());
        }
    }
    fn d_parts(d: &Option<Box<Droid>>) -> usize {
        d.as_ref().and_then(|d| d.block()).map_or(0, |q| q.parts().count())
    }
}
