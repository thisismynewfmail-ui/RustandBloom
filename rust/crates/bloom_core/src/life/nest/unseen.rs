//! In creative mode the player is not there for them.
//!
//! Whoever builds, or only wants to look round, switches creative mode on (F4). From that moment on nothing that has come from somewhere else knows of them: whoever lives in a nest does not see them, does not hear them and does not feel it if they are pushed, with its own face on or with a man's, at home or
//! out in a town; no pillar passes their steps on, nothing along the walls turns its head; and the machines of the Husbandry go past. What had hold of them lets go at once, and whoever was after them has forgotten whom. With everything else they go on as they were: with one another, with those they have, and
//! with whoever else is about. On F6 the same can be said of the nests alone, without creative mode (*They take no notice of me*).
//!
//! There is one question for all of it ([`Society::unseen`]; for somebody in particular [`Stage::overlooks_you`]). As long as it is the turn of one of them, the player is taken out of what there is around it altogether ([`Stage::you_are_not_there`]): so there is nothing it could do about them, whatever anybody
//! thinks of adding to what people do. And what the player does to one of them all the same leaves nothing behind in it from one step to the next ([`Stage::has_no_idea_of_you`]).

use crate::life::beast::Urge;
use crate::life::live::{Focus, Live, React};
use crate::life::person::{Id, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Shade, Stage};
use glam::Vec3;

/// So far off that nobody has anything to do with it.
const NOWHERE: Vec3 = Vec3::splat(-1.0e7);

impl Society {
    /// Is the player nobody to them? In creative mode always, and otherwise if it has been said so on F6.
    pub fn unseen(&self) -> bool {
        self.creative || self.lets_you_be
    }
}

impl Stage {
    /// Once a step, before anything else: whoever has hold of the player, or is after them, is not any more.
    pub fn they_overlook_you(&mut self) {
        self.soc.creative = self.creative;
        if !self.soc.unseen() { return }
        if self.gripped.is_some() || self.soc.nests.iter().any(|n| n.yours.is_some() || n.sought.contains_key(&PLAYER)) { self.they_let_go_of_you(); }
        // ---- and the machines, which come at night. (What has been said on F6 is only for the nests)
        if !self.creative { return }
        for b in &mut self.herd {
            if b.kind().machine && (b.grab == PLAYER || b.urge == Urge::Hunt(PLAYER)) { (b.grab, b.urge, b.goal, b.t) = (0, Urge::Scan, None, 0.0); }
        }
    }
    pub(super) fn they_let_go_of_you(&mut self) {
        self.gripped = None;
        for n in &mut self.soc.nests {
            n.sought.remove(&PLAYER);
            (n.yours, n.catch) = (None, 0.0);
            if n.sought.is_empty() { n.alarm = 0.0; }
        }
    }
    /// Is there nobody there, for that one?
    pub fn overlooks_you(&self, id: Id) -> bool {
        self.soc.unseen() && self.soc.p(id).hatched()
    }
    /// Whatever there is of the player in one of them is gone again: what it saw, what it felt, whom it looked at, and what it was about to do about that.
    pub(in crate::life) fn has_no_idea_of_you(&mut self, a: &mut Live) {
        a.seen.retain(|s| s.id != PLAYER);
        a.felt.retain(|f| f.by != PLAYER);
        if a.focus.who == PLAYER { a.focus = Focus::default(); }
        if a.chat.as_ref().is_some_and(|c| c.with == PLAYER) { a.chat = None; }
        a.busy_with_you = false;
        let about = match a.react {
            React::Gawk { who, .. } | React::Arrest { who, .. } | React::Help { who, .. } | React::Follow { who } => who == PLAYER,
            React::Yield { to, .. } => to == PLAYER,
            React::Fight { foe, .. } => foe == PLAYER,
            React::Held { by } => by == PLAYER,
            React::Shield { who, from, .. } => who == PLAYER || from == PLAYER,
            _ => false,
        };
        if about { a.react = React::None; }
    }
    /// As long as it is the turn of one of them the player is nowhere. What is to be given back after that.
    pub(in crate::life) fn you_are_not_there(&mut self) -> Option<(usize, Shade)> {
        let k = self.shades.iter().position(|s| s.id == PLAYER)?;
        let was = self.shades[k];
        (self.shades[k].id, self.shades[k].pos, self.shades[k].eye) = (0, NOWHERE, NOWHERE);
        Some((k, was))
    }
    pub(in crate::life) fn you_are_there_again(&mut self, was: Option<(usize, Shade)>) {
        if let Some((k, s)) = was { if let Some(q) = self.shades.get_mut(k) { *q = s; } }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::with_a_nest;
    use super::super::Caste;
    use super::*;
    use crate::life::live::yaw_of;
    use crate::life::ropes::tests::floor;
    use crate::life::stage::{Event, Msg, Noise, Plea, You};
    use crate::life::talk::Topic;
    use crate::rng::Rng;

    /// One of them with its own face on and one with a man's, on a level floor; and the player right before them, who shouts, pokes them, and has them stared at. How often each of the two had any idea of that.
    fn face_to_face(creative: bool, f6: bool) -> ([usize; 2], Stage, u16) {
        let (mut s, n, _) = with_a_nest(5);
        let mut r = Rng::new(3);
        let (a, b, you) = (Vec3::new(5.0, 64.0, 8.0), Vec3::new(9.0, 64.0, 8.0), Vec3::new(7.0, 64.0, 5.0));
        s.clock.t = (s.clock.t / crate::time::DAY).floor() * crate::time::DAY + 12.0 * crate::time::HOUR;
        let bare = s.hatch(Caste::Warder, n, a.to_array(), &mut r);
        let masked = s.hatch(Caste::Caller, n, b.to_array(), &mut r);
        let of = s.face_for(n).expect("a face");
        assert!(s.puts_on(masked, of));
        let mut st = Stage::new(s, floor());
        st.creative = creative;
        st.let_you_be(f6);
        st.me().died = None;
        st.you = You { pos: you, eye: you + Vec3::Y * 1.6, look: Vec3::Z, tall: 1.7, lit: 1.0, here: true, ..Default::default() };
        st.put_here(bare, a);
        st.put_here(masked, b);
        let mut knew = [0; 2];
        for i in 0..20 * 6 {
            for (id, at) in [(bare, a), (masked, b)] { if let Some(q) = st.get_mut(id) { (q.pos, q.yaw) = (at, yaw_of(you - at)); } }
            st.you.vel = Vec3::X * 0.8;
            if i % 30 == 10 {
                st.noises.push(Noise { at: you, loud: 30.0, by: PLAYER, dire: true, plea: Plea::None });
                for id in [bare, masked] {
                    st.mail.push((id, Msg::Say { from: PLAYER, topic: Topic::Stare, secs: 0.0 }));
                    if let Some(q) = st.get_mut(id) { q.react = React::Fight { foe: PLAYER, t: 0.0 }; }
                }
            }
            st.tick(0.05);
            for (k, id) in [bare, masked].into_iter().enumerate() {
                let q = st.get(id).expect("there");
                knew[k] += (q.seen.iter().any(|s| s.id == PLAYER) || q.focus.who == PLAYER || q.react == React::Fight { foe: PLAYER, t: 0.0 } || q.react == React::Held { by: PLAYER }) as usize;
            }
            for e in st.events.drain(..) { if let Event::Say { who, to: PLAYER, .. } = e { if who == bare { knew[0] += 1; } else if who == masked { knew[1] += 1; } } }
        }
        // (and everybody else still sees the player: they are only gone for as long as it is the turn of one of them)
        assert!(st.shade(PLAYER).is_some_and(|s| s.pos == you), "the player has got lost");
        (knew, st, n)
    }
    /// In creative mode the player is nobody to them: not seen, not heard, not felt, not spoken to, whatever one does before their eyes, and whichever face they have on. Otherwise they know very well who is there.
    #[test]
    fn nobody_is_there_in_creative_mode() {
        let (knew, ..) = face_to_face(false, false);
        assert!(knew.iter().all(|k| *k > 10), "they have hardly noticed anybody who was right before them: {knew:?}");
        assert_eq!(face_to_face(true, false).0, [0; 2], "in creative mode");
        assert_eq!(face_to_face(false, true).0, [0; 2], "if it has been said on F6");
    }
    /// The house does not know it either: no step is passed on and no lever is missed. Whoever has the player lets go as soon as creative mode is switched on; and when it is off again they are there again.
    #[test]
    fn the_house_lets_go() {
        let (_, mut st, n) = face_to_face(false, false);
        st.soc.nest_seen = Some(n);
        let at = Vec3::new(48.0, -37.0, 40.0);
        st.it_has_a_sign(n, PLAYER, at, 0.9);
        assert!(st.soc.nest(n).expect("n").sought.contains_key(&PLAYER) && st.soc.is_a_stranger_to(n, PLAYER));
        st.soc.nest_mut(n).expect("n").yours = Some(3);
        st.creative = true;
        st.tick(0.05);
        let q = st.soc.nest(n).expect("n");
        assert!(q.yours.is_none() && q.sought.is_empty() && st.gripped.is_none(), "{:?} {:?}", q.yours, q.sought);
        st.it_has_a_sign(n, PLAYER, at, 0.9);
        assert!(st.soc.nest(n).expect("n").sought.is_empty() && !st.soc.is_a_stranger_to(n, PLAYER));
        st.creative = false;
        st.tick(0.05);
        assert!(st.soc.is_a_stranger_to(n, PLAYER));
        st.it_has_a_sign(n, PLAYER, at, 0.9);
        assert!(st.soc.nest(n).expect("n").sought.contains_key(&PLAYER));
    }
    /// The machines go past as well: one that had the player sets them down, one that was after them is not any more, and none of them begins.
    #[test]
    fn the_machines_go_past() {
        use crate::life::beast::SHEPHERD;
        let after = |creative: bool| {
            let (_, mut st, _) = face_to_face(false, false);
            st.god = true;
            let you = st.you.pos;
            let (a, b) = (st.spawn(SHEPHERD, you + Vec3::Z * 9.0, 11), st.spawn(SHEPHERD, you - Vec3::Z * 9.0, 12));
            st.beast_mut(a).expect("a").urge = Urge::Hunt(PLAYER);
            { let c = st.beast_mut(b).expect("b"); (c.home, c.grab, c.urge) = (Vec3::new(-3000.0, 64.0, 0.0), PLAYER, Urge::Haul); }
            st.creative = creative;
            (0..40).map(|_| { st.tick(0.05); [a, b].iter().filter(|m| st.beast(**m).is_some_and(|c| c.grab == PLAYER || c.urge == Urge::Hunt(PLAYER))).count() }).sum::<usize>()
        };
        assert!(after(false) > 20, "{}", after(false));
        assert_eq!(after(true), 0);
    }
}
