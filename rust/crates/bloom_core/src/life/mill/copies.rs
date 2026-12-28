//! Somebody is made a second time, in there: whoever has been fetched off the wall for it sits in the left cradle, and what the station does at its cues is done to the two of them by the
//! functions that have it in hand everywhere (`life::double`). When it is over there are two on the ring of cups: she goes back to where she hung, and the other one goes up to whoever has
//! paid for it; unless it said "moved" on the form.

use super::{Cargo, Id, It, Place, Step};
use crate::life::double::{Form, Kind, Run};
use crate::life::society::Society;
use bloom_mill::flow::{St, Tok};
use bloom_mill::score::Deed;
use bloom_mill::station::Job;
use bloom_mill::works::{Docket, Errand, What};

impl Society {
    /// Which copy it is that somebody is being used for, at the station of a works.
    pub(super) fn copy_of(&self, l: Place, of: Id) -> Option<u32> {
        self.works.copies.iter().rev().find(|c| c.lot == l && c.run == Run::Works && (c.form.of == of || c.copy == of && of != 0)).map(|c| c.no)
    }
    /// They sit in the left cradle, awake; what is on the wire is read off now. Says what is to be played, which is not always what is written on the form.
    pub(super) fn is_in_the_cradle(&mut self, l: Place, t: Tok, option: &str, hand: Id) -> Option<&'static str> {
        let (who, order) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).and_then(|t| Some((t.c.who()?, t.c.docket.order)))?;
        let kind = Kind::by_id(option)?;
        if self.copy_of(l, who).is_some() { return None; }
        let o = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).cloned().unwrap_or_default();
        let form = o.form.map_or_else(Form::default, |f| *f);
        self.is_off_the_slip(l, order);
        let no = self.copying_for(l, o.by, Form { of: who, kind, ..form }, o.paid, Run::Works);
        Some(self.a_station_has_her(no, hand))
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
        let (first, t, long) = (r.toks[0], r.t as f32 / 1000.0, r.long as f32 / 1000.0);
        let Some(no) = self.copy_of(l, of) else { return };
        // ---- how far it has got, for whoever looks on from the desk; and whether somebody there has the lever up
        if self.a_station_gets_on(no, t, long) { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.posts[s as usize].halt = true; } }
        self.double_does(no, &d);
        // ---- from there on there is somebody. It is dark there
        let id = self.copying(no).map_or(0, |c| c.copy);
        if d == Deed::Begin && id != 0 {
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
        self.reads_again(l, first);
    }
    /// It is over; or somebody has had one of them out of it in the middle.
    pub(super) fn is_out_of_the_cradle(&mut self, l: Place, s: St, whole: bool) {
        let Some(m) = self.works.mills.at(l) else { return };
        let there: Vec<Id> = m.works.flow.posts[s as usize].run.as_ref().map_or(vec![], |r| r.toks.iter().filter_map(|t| m.works.flow.get(*t)?.c.who()).collect());
        // (the last thing that is done there says that it is over: from then on it is, and still nobody has told the two of them where to)
        let theirs = |c: &&crate::life::double::Copying| c.lot == l && c.station && matches!(c.run, Run::Works | Run::Over);
        let v = &self.works.copies;
        let sits = |c: &&crate::life::double::Copying| there.contains(&c.form.of) || c.copy != 0 && there.contains(&c.copy);
        let Some((no, over)) = v.iter().rev().filter(theirs).find(sits).or_else(|| v.iter().rev().filter(theirs).find(|c| c.run == Run::Works || there.is_empty())).map(|c| (c.no, c.run == Run::Over)) else { return };
        if !whole && !over { self.is_to_be_done_again(l, no); if let Some(x) = self.double_is_broken_off(no) { self.kept_or_not(l, x); } return; }
        if !over { self.double_is_done(no); }
        // (whoever has brought one of their own has both of them: `brought`)
        if self.goes_up_again(l, no) { return; }
        self.is_all_that_was_wanted(l, s, no);
    }
    /// Of some there is nobody who would come up: it was a voice in a box. That order has been carried out.
    fn is_all_that_was_wanted(&mut self, l: Place, s: St, no: u32) {
        if self.copying(no).is_none_or(|c| c.copy != 0) { return; }
        self.works.copies.retain(|c| c.no != no);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let order = m.task(s).map_or(0, |t| t.order);
        m.orders.retain(|o| o.no != order || order == 0);
    }
    /// The house has had one of its own made a second time: the other one is for sale, with a ticket on it that says so.
    pub(super) fn the_house_has_two(&mut self, l: Place, id: Id) {
        self.works.copies.retain(|c| !(c.lot == l && c.copy == id));
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(0, |t| t.no);
        let mut d = Docket { lot, ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        self.into_the_store(l, Cargo { docket: d, it: It::Soul(id) });
    }
    /// The other one has come up: it goes to whoever has paid for it. (False, if it was broken off, and nobody knows of it any more: then it is handed over the counter like anybody else.)
    pub(super) fn the_other_one_is_up(&mut self, l: Place, id: Id) -> bool {
        let Some(no) = self.works.copies.iter().rev().find(|c| c.lot == l && c.copy == id).map(|c| c.no) else { return false };
        self.double_goes_home(no);
        self.works.copies.retain(|c| c.no != no);
        true
    }
}
