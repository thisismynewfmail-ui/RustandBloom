import sys
L='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/bloom_core/src/life/'
def edit(name, pairs):
    p=L+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('owners.rs',[
 ("""    /// have somebody back from there
    Fetch,
}""","""    /// have somebody back from there
    Fetch,
    /// call for what they have had made of somebody: it lies behind a little door (`mill::pickup`)
    Call,
}"""),
 ("""        let with = if w.whom != id && w.aim != Aim::Fetch { w.whom } else { 0 };""","""        let with = if w.whom != id && !matches!(w.aim, Aim::Fetch | Aim::Call) { w.whom } else { 0 };"""),
 ("""            Aim::Trade | Aim::Fetch => self.house_in(town, false),""","""            Aim::Trade | Aim::Fetch | Aim::Call => self.house_in(town, false),"""),
 ("""        let there = w.whom == id || matches!(w.aim, Aim::Buy | Aim::Hawk | Aim::Fetch) || self.is_brought(w.whom, l);""","""        let there = w.whom == id || matches!(w.aim, Aim::Buy | Aim::Hawk | Aim::Fetch | Aim::Call) || self.is_brought(w.whom, l);"""),
 ("""            Aim::Fetch => self.comes_for_somebody(id, w, l),
            Aim::Lift => None,
        };
        match &mut out {""","""            Aim::Fetch => self.comes_for_somebody(id, w, l),
            Aim::Call => self.calls_for_theirs(id, l),
            Aim::Lift => None,
        };
        match &mut out {"""),
 ("""            let ticks = self.what_they_tick(id, whom, why, &mut daily(self, 0x71C5, whom as i64));
            let n = self.gives_up(whom, id, l, ticks, why)?;""","""            let ticks = self.what_they_tick(id, whom, why, &mut daily(self, 0x71C5, whom as i64));
            // (in a great town they can have something made of them, and some have the money for it: `mill::wishes`)
            if self.makes_things(l) { if let Some(d) = self.has_something_made_of_them(id, whom, l, why) { return Some(d); } }
            let n = self.gives_up(whom, id, l, ticks, why)?;"""),
])
edit('mill/crew.rs',[
 ("""            s.a_day_in_the_store(l);""","""            s.a_day_in_the_store(l);
            s.a_day_at_the_window(l);"""),
])
edit('stage.rs',[
 ("""        self.on_the_way_there();""","""        self.on_the_way_there();
        self.hands_out_what_is_theirs();"""),
])
edit('mill/wishes.rs',[
 ("""    // ------------------------------------------------------------- what the people of the town have made
""","""    // ------------------------------------------------------------- what the people of the town have made

    /// Somebody of the town stands at the counter with one of theirs, and has them made into something: they pay, and nothing is given for them. None: they have not got the money, or do not care for it.
    pub(in crate::life) fn has_something_made_of_them(&mut self, by: Id, whom: Id, l: Place, why: Why) -> Option<crate::life::owners::Dealt> {
        let mut r = crate::life::works::daily(self, 0x0A5E, whom as i64);
        let (w, b) = self.what_they_order(l, by, whom, why, &mut r)?;
        let s = Stuff::of_somebody(whom, self.p(whom).droid.as_deref()?);
        let (name, doors) = (self.p(whom).given.clone(), self.doors_of(whom));
        let before = self.p(by).coins;
        let n = self.gives_up(whom, by, l, super::desk::Ticks::default(), why)?;
        // (whatever was given for them goes back into the till)
        let paid = (self.p(by).coins - before).max(0.0);
        self.p_mut(by).coins -= paid;
        self.into_the_till(l, paid);
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(whom)).map_or(0, |t| t.no);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { t.paid = 0.0; if let Some(s) = t.steps.first_mut() { s.1 = super::Step::In(0.0); } }
        // (out by the gate before anybody had turned round: then there is nothing to be ordered)
        if self.works.mills.at(l).is_none_or(|m| !m.gate.iter().any(|a| a.who == whom)) { return Some(crate::life::owners::Dealt { what: format!("something for {name}"), looks: n.turned, ..Default::default() }); }
        self.is_ordered(l, by, &s, None, &w, &b, doors);
        // (their half of the ticket has said something else)
        let order = self.works.mills.at(l).and_then(|m| m.page(lot)).map_or(0, |t| t.order);
        self.is_printed_anew(l, order);
        let (what, now) = (a(&w.kind), self.clock.t);
        self.p_mut(by).note(now, format!("I have ordered {what}. It is to be made of {name}. It costs less than one would think."), 0.5, vec![whom]);
        Some(crate::life::owners::Dealt { what, bill: b.all(), looks: n.turned, ..Default::default() })
    }
    /// Somebody of the town has come for what they have ordered: they lay their half on the counter, and the arm fetches it. None: nothing of theirs lies there.
    pub(in crate::life) fn calls_for_theirs(&mut self, by: Id, l: Place) -> Option<crate::life::owners::Dealt> {
        let g = self.plan_at(l)?;
        let s = g.find("pickup")?;
        let now = self.clock.t;
        let m = self.works.mills.at(l)?;
        let v: Vec<(u32, String, bloom_mill::flow::Tok)> = m.orders.iter().filter(|o| o.what == Errand::Made && o.by == by).flat_map(|o| o.things.iter().filter(|t| t.come == Come::Ready).map(move |t| (o.no, t.kind.clone(), t.door)))
            .filter_map(|(no, kind, door)| Some((no, kind, m.works.flow.kept(s).find(|k| k.1.c.docket.order == no && k.0 == door)?.1.id))).collect();
        let first = v.first()?.1.clone();
        let m = self.works.mills.at_mut(l)?;
        for (order, _, tok) in v { if !m.counter.iter().any(|c| c.tok == tok) { m.counter.push(super::pickup::Call { by, asks: super::pickup::Asks::Fetch, tok, order, since: now }); } }
        m.works.flow.nudge(s);
        Some(crate::life::owners::Dealt { what: a(&first), ..Default::default() })
    }
"""),
])
edit('mill/pickup.rs',[
 ("""        let mut all = true;
        for s in self.soc.goods_of(no, shape) {""","""        let mut all = true;
        // ---- somebody of the town: they speak of it for a week, and use it from that evening on; and what frightens them they hang in the shed, and there it gets no word for months
        let shed = to != PLAYER && who != 0 && {
            let (_, eerie) = crate::life::clockwork::regard(&self.soc, to, Some(who));
            eerie > 0.62
        };
        if to != PLAYER {
            let (now, what) = (self.soc.clock.t, a(&self.soc.page(no).map_or(String::new(), |w| w.kind.clone())));
            let name = if who != 0 { self.soc.p(who).given.clone() } else { String::new() };
            let text = if shed { format!("I have {what} now. It is in the shed. It said good evening to me, and I shut the door.") } else if who != 0 { format!("I have {what} now, and it is {name}. We talked a little on the way home.") } else { format!("I have {what} now. There is nobody in it. One forgets that.") };
            self.soc.p_mut(to).note(now, text, 0.7, if who != 0 { vec![who] } else { vec![] });
            if !shed { self.soc.a_word_for(no); }
        }
        for s in self.soc.goods_of(no, shape) {
            if shed { if let Some(h) = self.soc.p(to).home.map(|h| (h.town, h.lot)) { self.soc.shelve(h, s); continue; } }"""),
])
print('ok')
