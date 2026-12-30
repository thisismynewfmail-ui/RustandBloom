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
edit(W+'look.rs',[
 ("""    Load { of: Bulk, kg: f32, hot: bool },
    Ware(Arc<Ware>),
}
""","""    Load { of: Bulk, kg: f32, hot: bool },
    Ware(Arc<Ware>),
    /// something that somebody has been made into, whole: with whose hands, whose coat and whose eyes it has
    Good(Arc<crate::droid::wrought::Drawn>),
}
"""),
 ("""        let of = |t: &Token<Cargo>| Piece { tok: t.id, what: t.c.docket.what, is: Seen::of(&t.c.it), plate: Plate::of(&t.c), to: t.to };
""","""        let of = |t: &Token<Cargo>| Piece { tok: t.id, what: t.c.docket.what, is: self.as_it_is_seen(&t.c.it), plate: Plate::of(&t.c), to: t.to };
"""),
 (""".chain(self.what_is_still_theirs(m, t, r)).collect(),
                    hands: t.hands,""",""".chain(self.what_is_still_theirs(m, t, r)).chain(self.what_is_handed_over(m, p.make, t, r.toks.first().copied())).collect(),
                    hands: t.hands,"""),
 ("""        let kept = f.toks.iter().filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
""","""        // (what the arm at the little doors has hold of does not lie in its place as well)
        let in_hand: Vec<Tok> = m.tasks.iter().filter_map(|t| t.1.call.as_ref()).map(|c| c.tok).filter(|t| *t != 0).collect();
        let kept = f.toks.iter().filter(|t| !in_hand.contains(&t.id)).filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
"""),
 ("""impl Society {
    /// All that is to be seen of a works just now.
""","""impl Society {
    /// How it is seen. (What somebody has been made into is a bare number as long as it lies there: how it looks is on its page.)
    fn as_it_is_seen(&self, it: &It) -> Seen {
        let It::Ware(Ware::Made { no, shape }) = it else { return Seen::of(it) };
        self.page(*no).map_or(Seen::Empty, |w| Seen::Good(Arc::new(crate::droid::wrought::Drawn { shape: *shape, ..w.drawn(crate::droid::wrought::WHOLE) })))
    }
    /// What the arm at the little doors has hold of: what is fetched there, or only looked at, or has just come in off its table. It is the one thing in that score.
    fn what_is_handed_over(&self, m: &Mill, make: &str, t: &Task, first: Option<Tok>) -> Option<(u8, Piece)> {
        if make != "pickup" { return None; }
        let k = m.works.flow.get(t.call.as_ref().map_or(first?, |c| c.tok))?;
        let it = match &k.c.it { It::Work(w) => w.done.as_deref()?, it => it };
        Some((0, Piece { tok: theirs(k.id, 0), what: What::Ware, is: self.as_it_is_seen(it), plate: Plate::of(&k.c), to: None }))
    }
    /// All that is to be seen of a works just now.
"""),
])
edit('bloom_mill/src/station/mod.rs',[
 ("""        "magnet" => Some(magnet::place(s, n)),
""","""        "magnet" => Some(magnet::place(s, n)),
        "pickup" => Some(pickup::place(s, n)),
"""),
])
edit('bloom_godot/src/works_goods.rs',[
 ("""                _ => { g.bit.clear(); false }
            },
            _ => { g.bit.clear(); false }
""","""                _ => { g.bit.clear(); false }
            },
            // (what somebody has been made into: as it lies in a hand, and where its own nought is)
            Seen::Good(d) => match parts::good(d) { Some((q, _)) => { g.bit.bear(on, d.key(), &q, at, 1); true } None => false },
            _ => { g.bit.clear(); false }
"""),
 ("""            Seen::Part(l) => { parts::look(l); }
""","""            Seen::Part(l) => { parts::look(l); }
            Seen::Good(d) => { parts::good(d); }
"""),
])
edit('bloom_godot/src/works_ways.rs',[
 ("""        let Some(c) = h.plan.machines.get(st as usize) else { return };
        let Some(at) = h.plan.kept(c.id, n) else { return };
        let who = h.who(p);
""","""        let Some(c) = h.plan.machines.get(st as usize) else { return };
        // (what somebody has been made into lies there as that: behind its door, on its stand, its hook, its shelf)
        if let Seen::Good(d) = &p.is {
            let Some(kind) = bloom_mill::plan_great_roads::Made::by_id(d.kind).map(|m| m.kind()).filter(|_| c.id == "pickup") else { return };
            r.at = c.at * bloom_mill::station::pickup::lies(&c.spec, kind, n);
            let to = h.room * r.at;
            r.looked_for(m, to.translation.into(), 0.3, m.dt);
            if r.shown && r.dist < 26.0 { m.lies(h, p, h.key(5) | WAY, to); r.held = Some(Held::default()); }
            return;
        }
        let Some(at) = h.plan.kept(c.id, n) else { return };
        let who = h.who(p);
"""),
])
print('ok')
