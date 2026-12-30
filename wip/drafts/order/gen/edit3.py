import sys
D='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/bloom_core/src/life/mill/'
def edit(name, pairs):
    p=D+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('pickup.rs',[
 ("""            if let Some(m) = self.works.mills.at_mut(l) { m.counter.remove(0); }
            // (somebody else has it, or it has gone round)
            if place.is_none() && matches!(c.asks, Asks::Fetch | Asks::Look | Asks::Lost | Asks::Buys) { continue; }
""","""            // (somebody else has it, or it has gone round)
            if place.is_none() && matches!(c.asks, Asks::Fetch | Asks::Look | Asks::Lost | Asks::Buys) { if let Some(m) = self.works.mills.at_mut(l) { m.counter.remove(0); } continue; }
"""),
 ("""            // (what is to be seen of them is drawn out of the job; and whose it is stands beside it)
            if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.tasks.iter_mut().find(|t| t.0 == s)) { t.1.call = Some(c); }
            return true;""","""            // (whoever is being seen to does not stand in the row any more: whose job it is stands beside it)
            let Some(m) = self.works.mills.at_mut(l) else { return false };
            m.counter.remove(0);
            let begun = m.works.flow.posts[s as usize].run.is_some();
            if let Some(t) = m.tasks.iter_mut().find(|t| t.0 == s).filter(|_| begun) { t.1.call = Some(c); }
            return begun;"""),
])
edit('roads.rs',[
 ("""        let Some(m) = self.works.mills.at(l) else { return };
        if let Some(c) = m.task(s).and_then(|t| t.call.as_ref()).or(m.counter.first().filter(|_| d.what == What::Frame)) { self.numbers_for_the_counter(l, c, j); }""","""        let Some(m) = self.works.mills.at(l) else { return };
        // (nobody sits before the little doors: somebody stands there)
        let name = m.names[0].get(s as usize).map_or("", String::as_str);
        if let Some(c) = m.counter.first().filter(|_| name == "pickup" && d.what == What::Frame) { self.numbers_for_the_counter(l, c, j); }"""),
 ("plan_roads::stop_of(m.names[0].get(s as usize).map_or(\"\", String::as_str)).is_some_and(","plan_roads::stop_of(name).is_some_and("),
])
edit('deeds.rs',[
 ("""        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (what is put down on a belt behind somebody's back goes on from where it has been put down: `run::Going`)""","""        // (on the right wall of a great house, and at its little doors, there are two of them at a table: `roads.rs`)
        if self.at_a_table(l, g, s, &option, d, hand, first) { return; }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (what is put down on a belt behind somebody's back goes on from where it has been put down: `run::Going`)"""),
 ("""                self.is_now(l, from, It::Part(x));
                self.is_now(l, is, It::Soul(id));
                self.is_there_now(l, is);
            }""","""                self.is_now(l, from, It::Part(x));
                self.is_now(l, is, It::Soul(id));
                self.is_there_now(l, is);
                // (in a great house it rides on the river from now on, and something may be wanted of it)
                if self.works.mills.at(l).is_some_and(|m| !m.works.flow.gangs.is_empty()) { self.is_wanted_for_something(l, is); }
            }"""),
 ("""            "cuber" | "mangle" => self.are_pressed(l, g, s, hand),""","""            "cuber" | "mangle" | "tower" => self.are_pressed(l, g, s, hand),"""),
 ("""            let usual = if make == "cuber" { (How::Cube,""","""            let usual = if make != "mangle" { (How::Cube,"""),
 ("""            self.is_written(l, first, if make == "cuber" { Step::Pressed } else { Step::Flat });""","""            self.is_written(l, first, if make != "mangle" { Step::Pressed } else { Step::Flat });"""),
 ("""            ("hang", Deed::Pass(0)) if matches!(option, "upright" | "narrow" | "basket") => self.is_written(l, t, Step::Hung),""","""            ("hang", Deed::Pass(0)) if matches!(option, "upright" | "narrow" | "basket") => { self.is_written(l, t, Step::Hung); self.has_come_as_far_as(l, k.order, &k.how, super::wishes::Come::Hung); }"""),
 ("""        if whole && left && matches!(make, "jaws" | "shredder" | "cuber" | "mangle" | "furnace") && !spares(&option) { self.goes_through(l, g, s, &option, hand); }""","""        let through = matches!(make, "jaws" | "shredder" | "cuber" | "mangle" | "furnace") && !spares(&option) || matches!((make, option.as_str()), ("tower", "brick" | "bar") | ("hat", "lid") | ("old", "slot"));
        if whole && left && through { self.goes_through(l, g, s, &option, hand); }"""),
 ("""                ("vault", "put", Where::Kept(_, n)) => Step::Racked(n),""","""                ("vault", "put", Where::Kept(_, n)) => Step::Racked(n),
                ("hang.a" | "hang.c", "upright" | "narrow" | "basket", _) => { let d = self.works.mills.at(l).and_then(|m| m.works.docket(*t)).cloned().unwrap_or_default(); self.has_come_as_far_as(l, d.order, &d.how, super::wishes::Come::Hung); continue }"""),
 ("""        Ware::Grafted { .. } => 9000,
    }""","""        Ware::Grafted { .. } => 9000,
        Ware::Made { .. } => 4000,
        Ware::Weighed(l) => l.grams,
    }"""),
])
print('ok')
