#!/usr/bin/env python3
"""From the desk to the station and back (to be put in when the station itself is in the tree)."""
import sys
L='/home/user/RustandBloom/rust/crates/bloom_core/src/life/'
def edit(name, pairs):
    p=L+name; s=open(p).read(); was=s
    for a,b in pairs:
        if b in s: continue
        n=s.count(a)
        if n!=1: print('NOT', name, n, repr(a[:100])); sys.exit(1)
        s=s.replace(a,b)
    return p,s,was
out=[]
out.append(edit('double.rs',[
('''    pub(super) fn where_they_copy(&self, town: u16) -> Option<Place> {
        self.house_in(town, true)
    }''','''    pub(super) fn where_they_copy(&self, town: u16) -> Option<Place> {
        self.house_in(town, false).filter(|l| self.has_a_copyist(*l)).or_else(|| self.house_in(town, true))
    }'''),
('''        let mut form = form;
        let left = form.left.take();''','''        if run == Run::Waits && self.has_a_copyist(l) {
            return self.is_handed_in_for_it(l, who, form, coins);
        }
        let mut form = form;
        let left = form.left.take();'''),
]))
out.append(edit('mill/copies.rs',[
('''use super::{Cargo, Id, It, Place, Step};
use crate::life::double::{Beat, Form, Ill, Kind, Run};''','''use super::{Arrival, Cargo, Id, It, Order, Place, Step};
use crate::life::double::{Beat, Copying, Form, Ill, Kind, Left, Run};'''),
('''use bloom_mill::works::{Docket, Errand, What};
''','''use bloom_mill::works::{Docket, Errand, Letter, What};
'''),
('''impl Society {
    /// Which copy it is that somebody is being used for, at the station of a works.''','''impl Society {
    /// Is there a station for it in that house?
    pub(in crate::life) fn has_a_copyist(&self, l: Place) -> bool {
        self.works.mills.at(l).is_some() && bloom_mill::station::by_id("copyist").is_some()
    }
    /// Somebody has it done with one of their own. They open the collar at the desk, and what she was on stands by the wall until she is up again; she goes in over the scales, with a K on
    /// her docket, and by the cups to where it is done, like any head.
    pub(in crate::life) fn is_handed_in_for_it(&mut self, l: Place, by: Id, mut form: Form, coins: f32) -> u32 {
        let (of, at) = (form.of, self.clock.t);
        let Some(d) = self.people[of as usize].droid.as_deref_mut() else { return 0 };
        form.left = Left::off(d);
        self.people[of as usize].refitted();
        let lot = self.opens_a_page(l, of, by, "to be made a second time", 0.0);
        self.stands_in_the_hall(l, Arrival { who: of, by, at, letter: Letter::K, ..Arrival::default() });
        self.orders_there(l, Order { what: Errand::Copy, lot, by, paid: coins, how: form.kind.id().into(), form: Some(Box::new(form)), ..Order::default() })
    }
    /// Nothing has come of it, and she has what she came on again.
    pub(super) fn is_not_copied_after_all(&mut self, l: Place, o: &Order) {
        let Some(f) = o.form.as_deref().filter(|f| f.left.is_some()) else { return };
        let c = Copying { lot: l, left: f.left, who: o.by, form: Form { left: None, ..f.clone() }, ..Copying::default() };
        self.has_her_things_again(&c);
    }
    /// Which copy it is that somebody is being used for, at the station of a works.'''),
('''        if whole { self.double_is_done(no); } else if let Some(x) = self.double_is_broken_off(no) { self.kept_or_not(l, x); }
    }''','''        if !whole { if let Some(x) = self.double_is_broken_off(no) { self.kept_or_not(l, x); } return; }
        self.double_is_done(no);
        // ---- whoever has brought one of their own has her back: she goes up as well, unless it was she who was to stay
        let Some(c) = self.copying(no).filter(|c| self.is_one_of_theirs(c) && !c.out) else { return };
        let of = c.form.of;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some(t) = m.token_of(of) else { return };
        m.works.flow.tok_mut(t).c.docket.errand = Errand::Store;
    }
    /// Is it one of their own that they are having copied, and not one of those on the wall?
    fn is_one_of_theirs(&self, c: &Copying) -> bool {
        c.who == c.form.of || c.who != 0 && self.p(c.form.of).droid.as_deref().is_some_and(|d| d.owner == c.who) || c.left.is_some()
    }
    /// Whoever comes up in the hoist, and is not for sale: there are two of them, and somebody has asked for it.
    pub(super) fn is_one_of_the_two(&self, l: Place, id: Id) -> bool {
        self.works.copies.iter().any(|c| c.lot == l && c.run == Run::Over && (c.copy == id && id != 0 || c.form.of == id && !c.out && self.is_one_of_theirs(c)))
    }'''),
('''        let Some(no) = self.works.copies.iter().rev().find(|c| c.lot == l && c.copy == id).map(|c| c.no) else { return };
        self.double_goes_home(no);''','''        let Some(c) = self.works.copies.iter().rev().find(|c| c.lot == l && (c.copy == id || c.form.of == id)).cloned() else { return };
        let (at, no) = (self.entry(l), c.no);
        self.is_put_at(id, crate::droid::Berth::Free, at);
        // (whoever has brought one of their own has both of them, and not before both are there)
        let below = |s: &Society, i: Id| i != 0 && s.p(i).alive() && s.p(i).droid.as_deref().is_some_and(|d| d.berth.line().is_some());
        if self.is_one_of_theirs(&c) && (!c.out && below(self, c.form.of) || below(self, c.copy)) { return; }
        self.double_goes_home(no);'''),
]))
out.append(edit('mill/routes.rs',[
('''    fn is_put_at(&mut self, id: Id, b: Berth, at: [f32; 3]) {''','''    pub(super) fn is_put_at(&mut self, id: Id, b: Berth, at: [f32; 3]) {'''),
('''        let (order, lot) = (c.docket.order, c.docket.lot);
        let o = self.works.mills.at(l)''','''        let (order, lot) = (c.docket.order, c.docket.lot);
        if let It::Soul(id) = c.it {
            // (one of two, and somebody waits for both)
            if self.is_one_of_the_two(l, id) {
                self.the_other_one_is_up(l, id);
                let by = self.p(id).droid.as_deref().map_or(0, |d| d.owner);
                let now = self.clock.t;
                if let Some(m) = self.works.mills.at_mut(l) { m.orders.retain(|x| x.no != order || order == 0); m.writes(lot, now, Step::Fetched(by)); }
                return;
            }
        }
        let o = self.works.mills.at(l)'''),
('''        let n = self.from_the_till(l, o.paid);
        if o.by != 0''','''        self.is_not_copied_after_all(l, o);
        let n = self.from_the_till(l, o.paid);
        if o.by != 0'''),
]))
for p,s,was in out:
    if s!=was: open(p,'w').write(s); print('changed',p)
