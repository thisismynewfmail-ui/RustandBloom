//! Somebody brings one of their own, to have it made a second time (`life::double`).
//!
//! It is written down at the desk, and paid for. They open the collar there, and what she was on stands by the wall; she goes in over the scales as a head does that comes alone, with a K on
//! her docket, and by the cups to where it is done. Afterwards both of them come up in the hoist, one after the other, and they are handed over together: she has what she came on again, and
//! the other one goes home under somebody's arm. If it said "moved" on the form only one of them comes up.

use super::{Arrival, Cargo, Id, It, Order, Place, Step};
use crate::droid::Berth;
use crate::life::double::{Copying, Form, Left, Run};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::time::{DAY, HOUR};
use bloom_mill::flow::Where;
use bloom_mill::works::{Docket, Errand, Letter, What};

impl Society {
    /// Is there a station for it in that house?
    pub(in crate::life) fn has_a_copyist(&self, l: Place) -> bool {
        self.works.mills.at(l).is_some() && bloom_mill::station::by_id("copyist").is_some()
    }
    /// She is given in at the desk. The number of the order.
    pub(in crate::life) fn is_handed_in_for_it(&mut self, l: Place, by: Id, form: Form, coins: f32) -> u32 {
        let (of, now) = (form.of, self.clock.t);
        let no = self.is_written_down_for_it(l, by, form, coins);
        self.stands_in_the_hall(l, Arrival { who: of, by, at: now, letter: Letter::K, ..Arrival::default() });
        // (somebody has paid for this one. She goes before all those who have only been brought, and after whoever has been paid for before her)
        if let Some(m) = self.works.mills.at_mut(l) {
            if let Some(k) = m.gate.iter().position(|a| a.who == of) {
                let a = m.gate.remove(k);
                let n = m.gate.iter().take_while(|q| q.letter == Letter::K).count();
                m.gate.insert(n, a);
            }
        }
        no
    }
    /// The same at the desk of the station itself. Whoever has come all the way down with her does not send her up to the scales again: she is set on the cup that goes in there, and is in the cradle within the minute,
    /// unless somebody else is before her. The number of the order.
    pub(in crate::life) fn is_handed_in_there(&mut self, l: Place, by: Id, form: Form, coins: f32) -> u32 {
        let Some(w) = self.plan_at(l).and_then(|g| g.find_way("in.copyist")) else { return self.is_handed_in_for_it(l, by, form, coins) };
        let (of, now, how) = (form.of, self.clock.t, form.kind.id());
        let no = self.is_written_down_for_it(l, by, form, coins);
        let lot = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == no)).map_or(0, |o| o.lot);
        let mut d = Docket { lot, order: no, errand: Errand::Copy, how: how.into(), letter: Letter::K, begun: true, ..Docket::default() };
        self.reads_the_scales(&It::Soul(of), &mut d);
        d.what = What::Head;
        // (nobody has to look her over any more, or to ask her anything)
        for c in ["strip", "sorter", "headline", "exam", "quiet", "wipe"] { d.clip(c); }
        let Some(m) = self.works.mills.at_mut(l) else { return no };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(of) });
        m.works.flow.put(t, w);
        m.inside_mut(of, now);
        self.is_there_now(l, t);
        no
    }
    /// They open the collar, and what she was on stands by the wall; there is a page about her, and an order.
    fn is_written_down_for_it(&mut self, l: Place, by: Id, mut form: Form, coins: f32) -> u32 {
        let (of, now) = (form.of, self.clock.t);
        let Some(d) = self.people[of as usize].droid.as_deref_mut() else { return 0 };
        form.left = Left::off(d);
        self.people[of as usize].refitted();
        let lot = self.opens_a_page(l, of, by, "to be made a second time", 0.0);
        if let Some(p) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) {
            p.kept = now + 9.0 * DAY;
        }
        self.orders_there(l, Order { what: Errand::Copy, lot, by, paid: coins, how: form.kind.id().into(), form: Some(Box::new(form)), ..Order::default() })
    }
    /// Somebody has given one of their own in there, and she has not come up again: for some hours they stand about in the hall for it.
    pub(in crate::life) fn has_handed_her_in(&self, id: Id) -> Option<Place> {
        if id <= PLAYER { return None; }
        let now = self.clock.t;
        self.works.mills.all.iter().find(|m| m.1.orders.iter().any(|o| o.what == Errand::Copy && o.by == id && o.form.is_some() && now - o.since < 3.0 * HOUR)).map(|m| m.0)
    }
    /// She is in the cradle, and what she was on is in the book from now on (`Copying::left`), and not on the slip.
    pub(super) fn is_off_the_slip(&mut self, l: Place, order: u32) {
        if let Some(f) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order && order != 0)).and_then(|o| o.form.as_deref_mut()) {
            f.left = None;
        }
    }
    /// It has been broken off, and she is still in there: the order stands as it stood, and she will be sent for once more.
    pub(super) fn is_to_be_done_again(&mut self, l: Place, no: u32) {
        let Some(k) = self.works.copies.iter().position(|c| c.no == no && c.left.is_some()) else { return };
        let of = self.works.copies[k].form.of;
        if self.p(of).droid.as_deref().is_none_or(|d| d.berth.line().is_none()) { return; }
        let slip = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().filter(|o| o.what == Errand::Copy).filter_map(|o| o.form.as_deref_mut()).find(|f| f.of == of));
        if let Some(f) = slip { f.left = self.works.copies[k].left.take(); }
    }
    /// Nothing has come of it: whatever she was on is hers again, wherever she is.
    pub(super) fn is_not_copied_after_all(&mut self, l: Place, o: &Order) {
        let Some(mut f) = o.form.as_deref().cloned() else { return };
        if let Some(left) = f.left.take() {
            self.has_her_things_again(&Copying { lot: l, left: Some(left), who: o.by, form: f, ..Copying::default() });
        }
    }
    /// Is it one of their own, and not one of those on the wall?
    fn is_one_of_theirs(&self, c: &Copying) -> bool {
        c.left.is_some() || c.who != 0 && (c.who == c.form.of || self.p(c.form.of).droid.as_deref().is_some_and(|d| d.owner == c.who) || c.out)
    }
    /// It is done, down there. Whoever has brought one of their own has her back, and the other one with her: both go up, unless it was she who was to stay. True, if somebody waits for them.
    pub(super) fn goes_up_again(&mut self, l: Place, no: u32) -> bool {
        let Some(c) = self.copying(no).filter(|c| self.is_one_of_theirs(c)).cloned() else { return false };
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        for id in [c.form.of, c.copy] {
            let Some(t) = m.token_of(id).filter(|_| id != 0) else { continue };
            let d = &mut m.works.flow.tok_mut(t).c.docket;
            if id == c.form.of && c.out { d.letter = Letter::H } else { (d.errand, d.letter) = (Errand::Store, Letter::K) }
        }
        true
    }
    /// One of the two has come up in the hoist, and somebody waits for both. True, if it was that.
    pub(super) fn is_up_again(&mut self, l: Place, id: Id, d: &Docket) -> bool {
        let theirs = |c: &&Copying| c.lot == l && c.run == Run::Over && c.station && (c.copy == id || c.form.of == id && !c.out) && self.is_one_of_theirs(c);
        let Some(c) = self.works.copies.iter().find(theirs).cloned() else { return false };
        let (now, at) = (self.clock.t, self.entry(l));
        self.is_put_at(id, Berth::Free, at);
        if let Some(m) = self.works.mills.at_mut(l) {
            m.orders.retain(|o| o.no != d.order || d.order == 0);
            m.writes(d.lot, now, Step::Fetched(c.who));
        }
        let below = |i: Id| i != 0 && self.p(i).alive() && self.p(i).droid.as_deref().is_some_and(|d| d.berth.line().is_some());
        if !(!c.out && below(c.form.of) || below(c.copy)) {
            self.they_have_come_up(c.no);
        }
        true
    }
    /// What of somebody's is on its way there, and has not been begun with: what is written on the form, what has been paid for it, and where she is just now.
    pub fn copies_on_the_way(&self, l: Place, who: Id) -> Vec<(Form, f32, String)> {
        self.all_on_the_way(l).into_iter().filter(|x| x.0 == who).map(|x| (x.1, x.2, x.3)).collect()
    }
    /// The same of everybody, and who it is that has given them in.
    pub fn all_on_the_way(&self, l: Place) -> Vec<(Id, Form, f32, String)> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let on = |o: &&Order| o.what == Errand::Copy && o.lot != 0;
        m.orders.iter().filter(on).filter_map(|o| Some((o.by, o.form.as_deref()?.clone(), o.paid))).filter(|x| x.1.of != 0 && self.being_copied(x.1.of).is_none() && !self.works.copies.iter().any(|c| c.lot == l && c.form.of == x.1.of)).map(|(by, f, n)| { let at = self.asks_after(l, f.of).and_then(|x| x.state.rsplit("; ").next().map(str::to_string)).unwrap_or_default(); (by, f, n, at) }).collect()
    }
}
