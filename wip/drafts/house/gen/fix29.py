R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
M='bloom_mill/src/'
edit(M+'works_great.rs',[
('''//! 12. Nobody gets a new destination while they hang in a fall. It holds from the next gate or box on.
''','''//! 12. Nobody gets a new destination while they hang in a fall. It holds from the next gate or box on. Whoever has been come for gets down there, whole or not, and the frame goes on without them; a head is lifted out of its cup as
//!     it rides past the counter.
'''),
('''        let what = t.c.slip().what;
        let (at, on) = (g.nodes[n as usize].as_str(), g.ways[w as usize].id.as_str());
''','''        let (what, back) = (t.c.slip().what, is_had_back(t.c.slip()));
        let (at, on) = (g.nodes[n as usize].as_str(), g.ways[w as usize].id.as_str());
        // (behind the counter whoever has been come for is lifted out of the river)
        if at == "weigh.a@cup" && what == What::Head && back { let s = g.st("weigh.a"); self.keep(s, id, None); self.flow.nudge(s); return; }
'''),
('''        let back = d.errand == Errand::Owner || d.errand == Errand::Store;
''','''        let back = is_had_back(d);
'''),
('''            "T7" => way("in.rebuild.a"),
            _ => {
                let Some(here)''','''            "T7" => way("in.rebuild.a"),
            // (nobody in a frame has any business among the tables: over the deck, and to the cloakroom)
            "Q.over" => way("to.over"),
            _ => {
                let Some(here)'''),
('''        match post.id {
            // ---- the frame out of which somebody has been let down goes home over the deck
''','''        match post.id {
            // ---- over the counter, to whoever has come for them
            "weigh.a" => for (_, t) in self.kept(g, "weigh.a") { let c = self.flow.gone(t); out.push(if c.slip().errand == Errand::Owner { Left::Front(c) } else { Left::Store(c) }); },
            // ---- the frame out of which somebody has been let down goes home over the deck
'''),
('''        let on = k.at(0, framed);
''','''        let on = k.at(0, framed);
        // (whoever has been come for gets down out of the wall in the next box)
        if let Some(t) = on.filter(|t| is_had_back(k.d(*t)) && g.gears.as_deref().is_some_and(|q| q.stands_in(s).is_some())) { k.lets_by(t, f0); return k.v; }
'''),
('''            "hang" => {
                let Some(t) = k.at(0, any) else { return k.v };''','''            "hang" => {
                // (over the deck as well somebody may come who has been come for; and whoever hangs there for no reason goes round again)
                if let Some(t) = k.at(1, framed) {
                    let front = k.d(t).errand == Errand::Owner;
                    if !is_had_back(k.d(t)) { k.lets_by(t, f0); } else if let Some(o) = k.add("down", 3.0, &[t], &[]) { o.kind = if front { 1 } else { 2 }; }
                    if !k.v.is_empty() { return k.v; }
                }
                let Some(t) = k.at(0, any) else { return k.v };'''),
('''                if let Some(t) = k.at(0, |d| d.what == What::Work) { k.lets_by(t, t0); return k.v; }
                let Some(t) = on else { return k.v };
''','''                if let Some(t) = k.at(0, table) { k.lets_by(t, t0); return k.v; }
                let Some(t) = on else { return k.v };
                // (somebody has come for them while they were on their way out over the fires: up with the frame, and over the deck to the counter)
                if is_had_back(k.d(t)) { k.lets_by(t, f1); return k.v; }
'''),
('''            _ if option == BY && !matches!(post.make,''','''            _ if option == BY && first.is_some_and(|t| { let d = self.flow.tok(t).c.slip(); d.framed && is_had_back(d) }) && g.gears.as_deref().is_some_and(|q| q.stands_in(s).is_some()) => if let Some(t) = first {
                self.unframes(g, s, t);
                let c = self.flow.gone(t);
                out.push(if c.slip().errand == Errand::Owner { Left::Front(c) } else { Left::Store(c) });
            },
            _ if option == BY && !matches!(post.make,'''),
('''            "hang" if post.id != "hang.b" => {''','''            "hang" if option != "down" => {'''),
('''                if self.flow.tok(t).c.slip().errand == Errand::Owner { let c = self.flow.gone(t); out.push(Left::Front(c)); } else { self.leaves_a_great_one(g, s, t, Some(2), 0); }''','''                if self.flow.tok(t).c.slip().errand == Errand::Owner { let c = self.flow.gone(t); out.push(Left::Front(c)); } else if self.leaves_a_great_one(g, s, t, Some(2), 0).is_none() { let c = self.flow.gone(t); out.push(Left::Store(c)); }'''),
('''/// Who does not go down the left wall:''','''/// Somebody has come for them, or they are to go up into the Store: nothing more is done to them.
fn is_had_back(d: &Docket) -> bool {
    matches!(d.errand, Errand::Owner | Errand::Store)
}
/// Who does not go down the left wall:'''),
])
edit(M+'toy_great.rs',[
('''let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| { let d = &t.c.0; d.framed && d.some && d.errand == Errand::None && d.has & 1 == 1 && t.to.is_none() && matches!(t.at, Where::On(w) if self.g.gears.as_deref().is_some_and(|q| q.goes_with(w).is_none())) }).map(|t| t.id).collect();''','''let v: Vec<Tok> = self.w.flow.toks.iter().filter(|t| { let d = &t.c.0; (d.framed || d.what == What::Head) && d.some && d.errand == Errand::None && matches!(t.at, Where::On(_)) }).map(|t| t.id).collect();'''),
])
