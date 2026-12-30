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
edit(W+'pickup.rs',[
 ("    fn is_handed_out(&mut self, l: Place, s: St, c: &Call) {\n        let _ = s;\n","    fn is_handed_out(&mut self, l: Place, c: &Call) {\n"),
 ("(Some(c), Deed::Serve(8)) => self.is_handed_out(l, s, &c),","(Some(c), Deed::Serve(8)) => self.is_handed_out(l, &c),"),
 ("""            m.counter.push(Call { by, asks: Asks::Buys, tok, order: 0, since: now });
            if let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find("pickup")) { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.nudge(s); } }
        }
        Ok(coins)""","""            m.counter.push(Call { by, asks: Asks::Buys, tok, order: 0, since: now });
        }
        let at = self.works.mills.plans.get(&l).and_then(|g| g.find("pickup"));
        if let (Some(s), Some(m)) = (at, self.works.mills.at_mut(l)) { m.works.flow.nudge(s); }
        Ok(coins)"""),
])
edit(W+'great_house.rs',[
 ("""        let v = || m.gate.iter().enumerate().filter(|(_, a)| a.lane == lane && !on_a_table(a));
        v().find(|(_, a)| a.order != 0).or_else(|| v().next()).map(|x| x.0)""","""        let v: Vec<(usize, u32)> = m.gate.iter().enumerate().filter(|(_, a)| a.lane == lane && !on_a_table(a)).map(|(k, a)| (k, a.order)).collect();
        v.iter().find(|x| x.1 != 0).or(v.first()).map(|x| x.0)"""),
 ("""            if m.works.flow.lanes[w as usize].q.iter().any(|x| x.1.abs_diff(um) < g.ways[w as usize].pitch) { let old = self.works.mills.at(l).map_or(0, |m| m.works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(x) if x == w)).count()); if old > 0 { self.into_the_store(l, Cargo { docket: d, it: It::Soul(id) }); continue; } }
            let Some(m) = self.works.mills.at_mut(l) else { return };""","""            if m.works.flow.lanes[w as usize].q.iter().any(|x| x.1.abs_diff(um) < g.ways[w as usize].pitch) { self.into_the_store(l, Cargo { docket: d, it: It::Soul(id) }); continue; }"""),
])
edit(W+'wall.rs',[
 ("""        let d = &t.c.docket;
        let mut v = vec![];
        let mut next = |id: &str, name: String, secs: f32, last: bool| if let Some(s) = g.find(id) { v.push(Next { st: s, name, floor: g.posts[s as usize].floor, secs, last }); };
        let Some(made) = Made::by_id(&d.how).filter(|_| d.letter == Letter::M && d.errand == Errand::None && d.what != What::Ware) else { return v };
        let soon = m.works.ready_in(g, t.id);
        let Some(ready) = soon.first().map(|s| s.1 as f32 / 1000.0) else { return v };""","""        let d = &t.c.docket;
        let Some(made) = Made::by_id(&d.how).filter(|_| d.letter == Letter::M && d.errand == Errand::None && d.what != What::Ware) else { return vec![] };
        let soon = m.works.ready_in(g, t.id);
        let Some(ready) = soon.first().map(|s| s.1 as f32 / 1000.0) else { return vec![] };
        let mut v = vec![];
        let mut next = |id: &str, name: String, secs: f32, last: bool| if let Some(s) = g.find(id) { v.push(Next { st: s, name, floor: g.posts[s as usize].floor, secs, last }); };"""),
 ("""skip(d.at as usize) { { next(b.station,""","""skip(d.at as usize) { next(b.station,"""),
 ("""m.name).to_string(), from(k), false); } }""","""m.name).to_string(), from(k), false); }"""),
])
edit('bloom_mill/src/works_great.rs',[
 ("    pub(crate) fn parks(&mut self, s: St, t: Tok) {","    pub fn parks(&mut self, s: St, t: Tok) {"),
])
edit('bloom_godot/src/works_pages.rs',[
 ("""                let mut d = good_dict(st, q.no);
                d.extend_dictionary(&vdict! {
                    "order" =>""","""                let mut d = good_dict(st, q.no);
                let there = if q.come == Come::Ready { where_that_is(q.door) } else { String::new() };
                d.extend_dictionary(&vdict! {
                    "order" =>"""),
 (""""where" => if q.come == Come::Ready { where_that_is(q.door) } else { String::new() }.as_str(), "no" =>""",""""where" => there.as_str(), "no" =>"""),
 ("""            let doors: VarArray = st.doors_there(l).iter().map(|q| vdict! {
                "n" => q.n as i64, "lamp" => q.lamp as i64, "what" => if q.kind.is_empty() { String::new() } else { wishes::a(&q.kind) }.as_str(), "no" => q.no as i64, "who" => if q.who != 0 { st.soc.p(q.who).given.clone() } else { String::new() }.as_str(), "coins" => q.coins,
                "yours" => q.yours, "where" => where_that_is(q.n).as_str(),
            }.to_variant()).collect();""","""            let doors: VarArray = st.doors_there(l).iter().map(|q| {
                let (what, who) = (if q.kind.is_empty() { String::new() } else { wishes::a(&q.kind) }, if q.who != 0 { st.soc.p(q.who).given.clone() } else { String::new() });
                vdict! { "n" => q.n as i64, "lamp" => q.lamp as i64, "what" => what.as_str(), "no" => q.no as i64, "who" => who.as_str(), "coins" => q.coins, "yours" => q.yours, "where" => where_that_is(q.n).as_str() }.to_variant()
            }).collect();"""),
])
print('ok')
