R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''        if h.news { self.hears(h, net); }
        self.runs.step(''','''        if h.news { fine("ways: the word", || self.hears(h, net)); }
        self.runs.step(''')
sub('''        let mut all = std::mem::take(&mut self.all);
        for w in &h.look.ways {
            for (metres, p) in &w.on {
                let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
                r.beat = self.beat;
                self.goes(h, m, &yard, w.tr, *metres, p, r, dt);
            }
        }
        for (st, n, p) in &h.look.kept {
            let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
            r.beat = self.beat;
            self.keeps(h, m, *st, *n, p, r);
        }
        self.hand_goes(h, m);
''','''        let mut all = std::mem::take(&mut self.all);
        fine("ways: under way", || for w in &h.look.ways {
            for (metres, p) in &w.on {
                let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
                r.beat = self.beat;
                self.goes(h, m, &yard, w.tr, *metres, p, r, dt);
            }
        });
        fine("ways: kept", || for (st, n, p) in &h.look.kept {
            let r = all.entry(p.tok).or_insert_with(|| Rider::new(p.tok));
            r.beat = self.beat;
            self.keeps(h, m, *st, *n, p, r);
        });
        fine("ways: the hand", || self.hand_goes(h, m));
''')
sub('''        self.sets_up(h, m);
        self.lays_out(h, m, &yard);
        self.sounds(h, m, &yard);
''','''        fine("ways: set up", || self.sets_up(h, m));
        fine("ways: laid out", || self.lays_out(h, m, &yard));
        self.sounds(h, m, &yard);
''')
sub('''        self.many.ends(WAY | h.no << 32, h.house, &h.room, eye, m.dt, &shows, &mut |p| round_it(r, p), m.floor, m.on);
''','''        fine("ways: far off", || self.many.ends(WAY | h.no << 32, h.house, &h.room, eye, m.dt, &shows, &mut |p| round_it(r, p), m.floor, m.on));
''')
open(p,'w').write(s)
