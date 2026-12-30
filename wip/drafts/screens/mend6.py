import sys
base=sys.argv[1]
def edit(p, reps):
    p=base+'/'+p
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a)
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('rust/crates/bloom_core/src/life/mill/counters.rs',[
('''/// There is somebody for every lever: with them at the gate it goes down, runs for as long as the desk says, and is over; whoever was in it is in one place afterwards, and what the books say about
/// them has changed. (`TOLD=1` prints a line for each: what was there before, and what has become of it.)
''','''/// There is somebody for every lever: with them at the gate it goes down. The first of each station runs for as long as the desk says, and is over; whoever was in it is in one place afterwards, and
/// what the books say about them has changed. (`TOLD=1` has that done with all of them, and prints a line for each: what was there before, and what has become of it.)
'''),
('''        st.creative = true;
        st.soc.works.mills.watched = Some(l);
        st.soc.works.mills.at_mut(l).expect("a works").works.rules.full = true;
        for post in g.posts.clone() {
''','''        st.creative = true;
        for post in g.posts.clone() {
            let mut one = false;
'''),
('''                        assert_eq!((d.stands, d.option), (Stands::Works, Some(c.id)), "{what}");
                        let mut t = 0.0;
                        while mill(&st, l).works.flow.posts[s as usize].run.is_some() && t < d.long + 40.0 {
''','''                        assert_eq!((d.stands, d.option), (Stands::Works, Some(c.id)), "{what}");
                        went += 1;
                        let mut t = 0.0;
                        while (told || !one) && mill(&st, l).works.flow.posts[s as usize].run.is_some() && t < d.long + 40.0 {
'''),
('''                        let after = how(&st, who);
                        went += 1;
''','''                        one = true;
                        let after = how(&st, who);
'''),
('''                        if who != 0 && before == after { same.push(what.clone()); }
''','''                        if t > 0.0 && who != 0 && before == after { same.push(what.clone()); }
'''),
('''        assert!(mill(&st, y).gate.iter().all(|a| a.who != id) && st.tickets_with_one().is_empty(), "the half is on the nail");
''','''        assert!(mill(&st, y).gate.iter().all(|a| a.who != id), "they are not called up any more");
        assert!(st.tickets_with_one().is_empty(), "the half has been handed in");
'''),
])
edit('rust/crates/bloom_core/src/life/mill/wall.rs',[
('''            self.soc.orders_there(l, Order { what: Errand::Rebuild, lot, by: PLAYER, paid: costs, ..Order::default() });
''','''            self.soc.orders_there(l, Order { what: Errand::Rebuild, lot, by: PLAYER, paid: costs, ..Order::default() });
            self.hands_in_the_half(lot);
'''),
('''        self.soc.fetches_back(PLAYER, l, who).map_err(|f| format!("{}: {}.", f.name, f.state))?;
''','''        self.soc.fetches_back(PLAYER, l, who).map_err(|f| format!("{}: {}.", f.name, f.state))?;
        self.hands_in_the_half(lot);
'''),
('''    /// Form nine. True: it is stopped, for three days. The third copy is in one's bag; and what whoever it is about had to say to it stands on it.
''','''    /// Whoever has paid for somebody has no more use for their half of the ticket: it is kept there, on a nail, with the other one.
    fn hands_in_the_half(&mut self, lot: u32) {
        for s in &mut self.soc.p_mut(PLAYER).bag.slots {
            if s.as_ref().is_some_and(|s| s.id == crate::life::item::goods(crate::world::props::p::WORKS_TICKET) && slips::lot_on(s) == Some(lot)) { *s = None; }
        }
    }
    /// Form nine. True: it is stopped, for three days. The third copy is in one's bag; and what whoever it is about had to say to it stands on it.
'''),
])
