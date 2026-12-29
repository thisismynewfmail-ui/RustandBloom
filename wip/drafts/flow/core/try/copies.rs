//! Somebody is made a second time, in there: whoever has been fetched off the wall for it sits in the left cradle, and what the station does at its cues is done to the two of them by the
//! functions that have it in hand everywhere (`life::double`). When it is over there are two on the ring of cups: she goes back to where she hung, and the other one goes up to whoever has
//! paid for it; unless it said "moved" on the form.

use super::{Cargo, Id, It, Place, Step};
use crate::life::double::{Beat, Form, Ill, Kind, Run};
use crate::life::society::Society;
use bloom_mill::flow::{St, Tok};
use bloom_mill::score::{Deed, Voice};
use bloom_mill::station::Job;
use bloom_mill::works::{Docket, Errand, What};

impl Society {
    /// Which copy it is that somebody is being used for, at the station of a works.
    fn copy_of(&self, l: Place, of: Id) -> Option<u32> {
        self.works.copies.iter().rev().find(|c| c.form.of == of && c.lot == l && c.run == Run::Works).map(|c| c.no)
    }
    /// They sit in the left cradle, awake; what is on the wire is read off now.
    pub(super) fn is_in_the_cradle(&mut self, l: Place, t: Tok, option: &str, hand: Id) {
        let Some((who, order)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).and_then(|t| Some((t.c.who()?, t.c.docket.order))) else { return };
        let Some(kind) = Kind::by_id(option) else { return };
        if self.copy_of(l, who).is_some() { return; }
        let o = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).cloned().unwrap_or_default();
        let form = o.form.map_or_else(Form::default, |f| *f);
        let no = self.copying_for(l, o.by, Form { of: who, kind, ..form }, o.paid, Run::Works);
        self.double_is_seated(no, hand, false);
    }
    /// How far it is to go, whether it is to be as she was, and how each of the eleven feels: as one number, that the station can read.
    pub(super) fn numbers_for_the_copyist(&self, l: Place, who: Id, j: &mut Job) {
        let Some(c) = self.copy_of(l, who).and_then(|no| self.copying(no)) else { return };
        let (stop, was, feels) = c.for_the_station();
        let f = feels.iter().rev().fold(0u32, |n, f| n * 3 + (f.signum() + 1) as u32);
        j.much = (4 + (stop.clamp(1, 4) as u32 - 1) + 4 * was as u32 + 8 * f) as f32;
        j.kind = c.form.into.map_or(j.mind.class, |l| l.class as u8);
    }
    /// One of its cues.
    pub(super) fn at_the_copyist(&mut self, l: Place, s: St, d: Deed) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref() else { return };
        let Some((of, lot, order)) = r.toks.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| Some((t.c.who()?, t.c.docket.lot, t.c.docket.order))) else { return };
        let (t, first) = (r.t, r.toks[0]);
        let Some(no) = self.copy_of(l, of) else { return };
        // ---- what has begun since the last one: that is where something is said about it
        let at = self.copying(no).map_or(Beat::Seated, |c| c.beat);
        let go = self.works.mills.going.get(&(l, s)).cloned().unwrap_or_default();
        let b = go.says.iter().filter(|x| x.0 <= t && matches!(x.1, Voice::Victim | Voice::Head)).filter_map(|x| Beat::by_id(x.2)).max();
        if let Some(b) = b.filter(|b| *b > at) { self.double_is_at(no, b); }
        match d {
            // from here on there is somebody. It is dark there
            Deed::Begin => {
                let id = self.double_begins(no);
                if id == 0 { return; }
                let by = self.copying(no).map_or(0, |c| c.who);
                let own = self.opens_a_page(l, id, by, "was made there", 0.0);
                let mut d = Docket { lot: own, order, errand: Errand::Store, begun: true, ..Docket::default() };
                self.reads_the_scales(&It::Soul(id), &mut d);
                d.what = What::Head;
                for c in ["strip", "sorter", "headline", "exam", "quiet", "wipe"] { d.clip(c); }
                let now = self.clock.t;
                let Some(m) = self.works.mills.at_mut(l) else { return };
                (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
                let t = m.works.flow.born(s, None, Cargo { docket: d, it: It::Soul(id) });
                m.writes(lot, now, Step::Copied(id));
                self.is_there_now(l, t);
            }
            Deed::Bead(k) => self.double_is_given(no, k),
            Deed::Cut(k) => self.double_is_spared(no, k),
            Deed::Fit(k) => self.double_gets(no, k),
            Deed::Wrong(n) => if let Some(i) = Ill::of(n) { self.double_went_wrong(no, i); },
            Deed::Copy => self.double_opens_its_eyes(no),
            // (the bigger of the two words on the form: it is dark, over there)
            Deed::Quiet => { self.double_moves_out(no); }
            Deed::Serve(2) => self.double_is_turned(no),
            _ => {}
        }
        self.reads_again(l, first);
    }
    /// It is over; or somebody has had one of them out of it in the middle.
    pub(super) fn is_out_of_the_cradle(&mut self, l: Place, s: St, whole: bool) {
        let Some(m) = self.works.mills.at(l) else { return };
        let there: Vec<Id> = m.works.flow.posts[s as usize].run.as_ref().map_or(vec![], |r| r.toks.iter().filter_map(|t| m.works.flow.get(*t)?.c.who()).collect());
        let Some(no) = self.works.copies.iter().rev().find(|c| c.lot == l && c.run == Run::Works && c.beads.len() + c.seed as usize > 0 && (there.contains(&c.form.of) || there.contains(&c.copy) || there.is_empty())).map(|c| c.no) else { return };
        if whole { self.double_is_done(no); } else if let Some(x) = self.double_is_broken_off(no) { self.kept_or_not(l, x); }
    }
    /// The other one has come up: it goes to whoever has paid for it.
    pub(super) fn the_other_one_is_up(&mut self, l: Place, id: Id) {
        let Some(no) = self.works.copies.iter().rev().find(|c| c.lot == l && c.copy == id).map(|c| c.no) else { return };
        self.double_goes_home(no);
        self.works.copies.retain(|c| c.no != no);
    }
}
