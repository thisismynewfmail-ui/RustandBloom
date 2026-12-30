R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''        let list: Vec<Tr> = run.owes.iter().copied().filter(|t| { let w = &g.ways[*t as usize]; if c == Car::Any { w.car == Car::Any } else { w.car.takes(c) && w.car != Car::Any } }).collect();
''','''        let list: Vec<Tr> = run.owes.iter().copied().filter(|t| { let w = &g.ways[*t as usize]; if c == Car::Any { w.car == Car::Any } else { w.car.takes(c) && w.car != Car::Any } }).collect();
        // (a head that has got a thing round it, or is empty, lies on a belt like anything else)
        if c == Car::Cup && matches!(g.posts[s as usize].make, "graft" | "copyist") {
            let belt = run.owes.iter().copied().find(|t| g.ways[*t as usize].car == Car::Any && n.is_none_or(|n| g.mouth(*t, s).0 >> n & 1 == 1));
            if let Some(t) = belt.filter(|_| list.is_empty() || n == Some(1)) { return Some(t); }
        }
'''),
('''            Deed::Crush(x) | Deed::Shred(x) | Deed::Melt(x) if x >= 0.999 => who.map_or(Did::Nothing, Did::Through),
''','''            Deed::Crush(x) | Deed::Shred(x) | Deed::Melt(x) if x >= 0.999 => who.map_or(Did::Nothing, Did::Through),
            // (where one jaw has come down on the other, the lid is shut or the slot has let go: from that moment on it is iron)
            Deed::Serve(_) if matches!((post.make, option), ("tower", "brick" | "bar") | ("hat", "lid") | ("old", "slot")) => who.map_or(Did::Nothing, Did::Through),
'''),
('''            "old" if option == "slot" => if let Some(t) = first { self.through_a_great_one(g, s, t); self.keep(s, t, None); },''','''            // (if they are not through with whoever was in there they are now: somebody has cut it short, and nobody comes out of there again)
            "old" if option == "slot" => if let Some(t) = first { if self.flow.tok(t).c.slip().what == What::Load { self.keep(s, t, None); } else { let c = self.flow.gone(t); out.push(Left::Used(c)); } },'''),
('''                self.unframes(g, s, t);
                self.through_a_great_one(g, s, t);
                let old = g.st("old");
                self.keep(old, t, None);''','''                self.unframes(g, s, t);
                let old = g.st("old");
                if self.flow.tok(t).c.slip().what == What::Load { self.keep(old, t, None); } else { let c = self.flow.gone(t); out.push(Left::Used(c)); }'''),
('''            "tower" => if let Some(t) = first {
                self.unframes(g, s, t);
                self.through_a_great_one(g, s, t);
                self.leaves_a_great_one(g, s, t, Some(1), 0);
            },''','''            "tower" => if let Some(t) = first {
                self.unframes(g, s, t);
                if self.flow.tok(t).c.slip().what != What::Cube { self.through_a_great_one(g, s, t); }
                self.leaves_a_great_one(g, s, t, Some(1), 0);
            },'''),
('''if back || !(to == Some(here) || d.rounds > 1) || !fits ||''','''if back || !(to.is_none() || to == Some(here) || d.rounds > 1) || !fits || d.clipped(post.make) ||'''),
])
