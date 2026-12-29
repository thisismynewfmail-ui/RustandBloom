R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''        let mut taken: FxHashMap<Tr, Vec<f32>> = FxHashMap::default();
        // ---- the empty ones between those that have somebody in them
        for r in self.all.values().filter(|r| r.beat == self.beat) { if !Carrier::on(y.net.way(r.tr)).is_empty() { taken.entry(r.tr).or_default().push(r.s); } }
''','''        let mut taken: FxHashMap<Tr, Vec<f32>> = FxHashMap::default();
        // (whoever is there, once: which way, how far along it, and where that is)
        let there: Vec<(Tr, f32, Vec3)> = self.all.values().filter(|r| r.beat == self.beat).map(|r| (r.tr, r.s, r.at.translation.into())).collect();
        // ---- the empty ones between those that have somebody in them
        for r in &there { if !Carrier::on(y.net.way(r.0)).is_empty() { taken.entry(r.0).or_default().push(r.1); } }
''')
sub('''        for (i, p) in self.parts.iter().enumerate() {
            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            if self.due.get(i) != Some(&true) || !q.up { continue; }
            let key = key_of(h, i);
            for r in &p.rows.runs {
''','''        // (what goes along, sorted by which of the models it is a part of, and as what)
        let mut sorts = std::mem::take(&mut self.sorts);
        sorts.values_mut().for_each(Vec::clear);
        for (k, g) in self.goers.iter().enumerate() { sorts.entry((g.part, g.what)).or_default().push(k as u32); }
        for (i, p) in self.parts.iter().enumerate() {
            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            if self.due.get(i) != Some(&true) || !q.up { continue; }
            let key = key_of(h, i);
            for r in &p.rows.runs {
''')
sub('''                let on = self.all.values().filter(|r| r.beat == self.beat).any(|r| r.tr == q.off && r.s < 1.3 || to.is_some() && Vec3::from(r.at.translation).distance_squared(q.at) < 1.7 && h.look.ways.get(r.tr as usize).is_some_and(|w| w.on.iter().any(|o| o.1.to == to && (o.0 * y.net.way(r.tr).k - r.s).abs() < 0.4)));
''','''                let on = there.iter().any(|r| r.0 == q.off && r.1 < 1.3 || to.is_some() && r.2.distance_squared(q.at) < 1.7 && h.look.ways.get(r.0 as usize).is_some_and(|w| w.on.iter().any(|o| o.1.to == to && (o.0 * y.net.way(r.0).k - r.1).abs() < 0.4)));
''')
sub('''                for g in self.goers.iter().filter(|g| g.part as usize == i && g.what == o.what) {
''','''                for g in sorts.get(&(i as u8, o.what)).into_iter().flatten().map(|k| &self.goers[*k as usize]) {
''')
sub('''                let was = q.used.get(k).copied().unwrap_or(o.n);
                for j in n.min(o.n)..was.min(o.n) { for b in 0..o.per { on.part(o.from + j * o.per + b, &Affine3A::from_scale(Vec3::ZERO), 0.0, 0.0); } }
                if let Some(u) = q.used.get_mut(k) { *u = n.min(o.n); }
            }
        }
    }
''','''                let was = q.used.get(k).copied().unwrap_or(o.n);
                for j in n.min(o.n)..was.min(o.n) { for b in 0..o.per { on.part(o.from + j * o.per + b, &Affine3A::from_scale(Vec3::ZERO), 0.0, 0.0); } }
                if let Some(u) = q.used.get_mut(k) { *u = n.min(o.n); }
            }
        }
        self.sorts = sorts;
    }
''')
open(p,'w').write(s)
