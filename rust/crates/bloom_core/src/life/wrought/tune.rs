//! The eight notes that are somebody's own (`sound::great::tunes::eight`), and that go on being theirs when they have been made into something. One hears the next of them wherever such a thing moves: a lid, a hinge, a reel, the
//! foot of a stick on the pavement; and whoever is awake in a thing, and has a full cell and nothing to do, hums all eight. Whoever knew her knows them, in another room.

use super::*;
use crate::life::live::Focus;
use crate::life::stage::{Event, Noise, Plea, Stage};
use crate::sound::great::tunes;
use glam::Vec3;

/// One sound for each of the heights there are, in semitones over the `do` of the house (`sound::make`).
pub const OWN: [&str; 24] = [
    "own.0", "own.1", "own.2", "own.3", "own.4", "own.5", "own.6", "own.7", "own.8", "own.9", "own.10", "own.11", "own.12", "own.13", "own.14", "own.15", "own.16", "own.17", "own.18", "own.19", "own.20", "own.21", "own.22", "own.23",
];
/// How long a beat of it is, seconds.
const BEAT: f32 = 0.62;

impl Society {
    /// Whose notes those are, when they come, in beats, and how high.
    pub fn eight_notes(&self, no: u32) -> Option<[(f32, i8); 8]> {
        self.page(no).filter(|w| w.who != 0 || w.of != 0).map(|w| tunes::eight(w.notes as u64))
    }
}
impl Stage {
    /// It has moved, and that is heard: the next of the eight, and after the last of them the first. And whatever wants oil squeaks, and is heard by everybody within eight metres.
    pub(in crate::life) fn one_of_her_notes(&mut self, no: u32, at: Vec3, loud: f32) {
        if self.soc.squeaks(no) {
            let by = self.soc.page(no).map_or(0, |w| w.last.1);
            self.events.push(Event::Sound { name: "hinge", at, loud: 0.35 });
            self.noises.push(Noise { at, loud: 8.0, by, dire: false, plea: Plea::None });
        }
        let Some(v) = self.soc.eight_notes(no) else { return };
        let k = self.unsaid.next.entry(no).or_insert(0);
        let i = *k as usize % 8;
        *k = (i as u8 + 1) % 8;
        self.events.push(Event::Sound { name: OWN[v[i].1.clamp(0, 23) as usize], at, loud });
    }
    /// All eight of them, one after the other. Whoever knew her, and is somewhere about, lifts their head.
    pub(super) fn hums_them(&mut self, no: u32, at: Vec3) {
        let Some(v) = self.soc.eight_notes(no).filter(|_| self.unsaid.hum.is_empty()) else { return };
        let now = self.time;
        self.unsaid.hum = v.iter().map(|(t, h)| (now + t * BEAT, no, *h)).collect();
        self.unsaid.next.insert(no, 0);
        let her = self.soc.page(no).map_or(0, |w| if w.who != 0 { w.who } else { w.of });
        let v: Vec<Id> = self.live.iter().flatten().filter(|a| (a.pos - at).length() < 14.0 && !a.react.urgent() && self.soc.p(a.id).tie(her).is_some_and(|t| t.known > 0.45)).map(|a| a.id).collect();
        for id in v {
            if let Some(a) = self.get_mut(id) { a.focus = Focus { at: at + Vec3::Y, who: 0, pull: 1.3, until: now + 6.0 * BEAT } }
        }
    }
    /// What is being hummed goes on, wherever it has been carried to since.
    pub(super) fn it_is_hummed(&mut self) {
        let now = self.time;
        while let Some((t, no, h)) = self.unsaid.hum.first().copied().filter(|q| q.0 <= now) {
            self.unsaid.hum.remove(0);
            // (whoever has been standing still for so long that all of it is over has not heard it)
            let Some((at, _)) = self.where_is_it(no).filter(|_| now - t < 1.0) else { continue };
            self.events.push(Event::Sound { name: OWN[h.clamp(0, 23) as usize], at: at + Vec3::Y, loud: 0.32 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// There is a sound for each of them, at the height it says; and what somebody has been made into has the notes of whoever it was, whatever becomes of it.
    #[test]
    fn everybody_goes_on_having_their_own_eight_notes() {
        for (i, n) in OWN.iter().enumerate() {
            assert_eq!(*n, format!("own.{i}"));
        }
        for seed in 0..400u64 { assert!(tunes::eight(seed).iter().all(|n| (0..24).contains(&n.1)), "{seed}") }
        let mut st = super::super::tests::stage();
        let (a, _) = super::super::tests::made(&mut st.soc, "lantern", crate::droid::Class::Nandroid, PLAYER);
        let (b, _) = super::super::tests::made(&mut st.soc, "stick", crate::droid::Class::Fembot, PLAYER);
        let of = |st: &Stage, no: u32| st.soc.eight_notes(no).expect("eight").map(|n| n.1);
        assert!(of(&st, a) != of(&st, b), "two people have not the same");
        let heard = |st: &mut Stage| -> Vec<i8> { st.events.drain(..).filter_map(|e| if let Event::Sound { name, .. } = e { name.strip_prefix("own.").and_then(|n| n.parse().ok()) } else { None }).collect() };
        st.events.clear();
        for _ in 0..8 { st.one_of_her_notes(b, Vec3::ZERO, 0.2) }
        assert_eq!(heard(&mut st), of(&st, b).to_vec());
        // ---- and hummed they come one after the other, in the time they take
        let at = st.you.pos;
        st.hums_them(a, at);
        let (from, mut all) = (st.time, vec![]);
        while st.time < from + 5.0 * BEAT {
            st.it_is_hummed();
            all.extend(heard(&mut st));
            st.time += 0.05;
        }
        assert_eq!(all, of(&st, a).to_vec());
    }
}
