import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='bloom_core/src/life/mill/'
edit(W+'roads.rs',[
 ("""        let l = if s == Seat::Torso { Some(&mut c.limb) } else { s.hook().and_then(|i| c.on[i].as_mut()) };
        if let Some(l) = l { l.grade""","""        let l = match s.hook() { Some(i) => c.on[i].as_mut(), None => Some(&mut c.limb) };
        if let Some(l) = l { l.grade"""),
 ("""        // (whoever has been made into something before is known by it)
        let times = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(0, |d| d.rounds.saturating_sub(1).min(9) as u8);
""","""        // (whoever has been made into something before is known by it)
        let times = self.times_made(id);
"""),
 ("""        let times = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(1, |d| d.rounds.saturating_sub(1).min(9) as u8);
        self.is_now(l, t, It::Work(Box::new(Table { who: id, of: 0, seed, times, ..Table::default() })));""","""        self.is_now(l, t, It::Work(Box::new(Table { who: id, of: 0, seed, times: self.times_made(id), ..Table::default() })));"""),
 ("""        if w.waits == 0 { w.waits = now; }
        now < w.waits + WAITS""","""        if w.waits == 0 { w.waits = now; }
        if now >= w.waits + WAITS { return false; }
        // (in two seconds somebody looks round again)
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.posts[s as usize].not_before = now + 2000; m.works.flow.nudge(s); }
        true"""),
 ("""        let made = made_of(&d);
        let shape =""","""        let shape ="""),
 ("""        let _ = made;
        if let Some(w) = self.table_mut(l, t) {
            // (whoever is in it""","""        if let Some(w) = self.table_mut(l, t) {
            // (whoever is in it"""),
 ("""                    "coat" => It::Ware(Ware::Goods(self.a_coat_out_of_the_store(l, t).into_iter().collect())),""","""                    "coat" => It::Ware(Ware::Goods(self.a_coat_out_of_the_store(l).into_iter().collect())),"""),
 ("""    fn a_coat_out_of_the_store(&mut self, l: Place, t: Tok) -> Option<Stack> {""","""    fn a_coat_out_of_the_store(&mut self, l: Place) -> Option<Stack> {"""),
 ("""        let _ = t;
        let k = m.store""","""        let k = m.store"""),
])
edit(W+'ledger.rs',[
 ("""                let head = self.people.get(w.who as usize).filter(|q| w.who != 0 && q.alive()).and_then(|q| q.droid.as_deref()).map(|b| b.head);
                (d.some, d.on, d.walks) = (head.is_some(), w.who != 0 && self.p(w.who).wakeful(), false);""","""                // (whoever looks on; or, where it is finished and has not been lifted off yet, whoever is in it)
                let who = if w.who != 0 { w.who } else { w.done.as_deref().map_or(0, |it| self.whoever_is_in_it(it)) };
                let head = self.people.get(who as usize).filter(|q| who != 0 && q.alive()).and_then(|q| q.droid.as_deref()).map(|b| b.head);
                (d.some, d.on, d.walks) = (head.is_some(), who != 0 && self.p(who).wakeful(), false);"""),
])
edit(W+'pickup.rs',[
 ("""        let (who, no) = (self.whoever_is_in_it(&c.it), self.number_on(&c.it));
        let Some(w) = self.page(no).cloned() else { return };""","""        let (who, no) = (self.whoever_is_in_it(&c.it), self.number_on(&c.it));
        // (there is no page about it any more: then it is only a table, and whoever stood there sits at it)
        let Some(w) = self.page(no).cloned() else {
            if who == 0 { return; }
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.it = It::Work(Box::new(Table { who, step: 8, times: self.times_made(who), ..Table::default() })); }
            self.is_there_now(l, t);
            return;
        };"""),
])
print('ok')
