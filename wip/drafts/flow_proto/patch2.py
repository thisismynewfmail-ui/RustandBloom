p='src/main.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
# only those who are somebody, or were, are counted as coming: an empty frame takes up nobody's place
rep("for t in &self.f.toks { if let (Some(s), Where::On(_)) = (t.to, t.at) { *coming.entry(s).or_default() += 1; } }","for t in self.f.toks.iter().filter(|t| !matches!(t.c, Cargo::Frame)) { if let (Some(s), Where::On(_)) = (t.to, t.at) { *coming.entry(s).or_default() += 1; } }")
rep("< 0.011).then","< 0.005).then")
# one head in eighty seconds is had out to be looked at
rep("now > when + 2_400_000","now > when + 2_400_000 && now >= self.look_next")
rep("struct Works { cart: f64,","struct Works { look_next: Ms, whole: u32, cart: f64,")
rep("let mut w = Works { cart,","let mut w = Works { look_next: 0, whole: 0, cart,")
rep("""if self.free(to, 1) { let want = match to {""","""if self.free(to, 1) { if to == "v-r" { self.look_next = now + 80_000; } let want = match to {""")
# what is nobody's is melted first, and after two days
rep("""if v.len() > 56 && self.free("k-f", 1) { self.begin(s, vec![v[0]], 14.0, 20.0, 0, &[("k-f", 1)]); }""","""let nameless = self.kept(s).find(|t| matches!(t.c, Cargo::Block { soul: false, .. })).map(|t| t.id);
                if v.len() > 40 && nameless.is_some() && self.free("k-f", 1) { self.begin(s, vec![nameless.unwrap()], 14.0, 20.0, 0, &[("k-f", 1)]); }
                else if v.len() > 58 && self.free("k-f", 1) { self.begin(s, vec![v[0]], 14.0, 20.0, 0, &[("k-f", 1)]); }""")
rep("""self.f.gone(id); *self.souls_out.entry("melted".into()).or_default() += 1; } }""","""let c = self.f.gone(id); if matches!(c, Cargo::Block { soul: true, .. }) { *self.souls_out.entry("melted".into()).or_default() += 1; } } }""")
rep("""        println!("from the Intake to""","""        let mut c = w.cycle.clone(); c.sort_by(f64::total_cmp); if c.len() > 9 { println!("days on the line: one in ten under {:.1}, half under {:.1}, one in ten over {:.1}", c[c.len() / 10], c[c.len() / 2], c[c.len() * 9 / 10]); }
        println!("from the Intake to""")
rep("""*self.souls_out.entry("taken down, whole".into()).or_default() += 1;""","""if let Cargo::Soul { since, .. } = self.f.tok(id).c { self.cycle.push((now - since) as f64 / 2.4e6); } *self.souls_out.entry("taken down, whole".into()).or_default() += 1;""")
# trials: a station that stands for a day, the ring that stands for two hours
rep("""        // ---- the same days, once in steps""","""        for (what, tr, st, from, long) in [("the head cutter stands still for a day", "", "header", 3 * DAY, DAY), ("the ring stands still for two hours", "r3", "", 3 * DAY, DAY / 12), ("nobody works the foundry's magnet for two days", "", "magnet", 3 * DAY, 2 * DAY)] {
            let mut x = Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders);
            x.run(from);
            if !tr.is_empty() { let t = x.g.tr(tr); x.f.lanes[t as usize].halt = true; }
            let mut t = from; let mut most = 0;
            while t < from + long { t += 60_000; if !st.is_empty() { let s = x.g.st(st); x.f.posts[s as usize].halt = true; x.f.posts[s as usize].not_before = 1; } x.run(t); most = most.max(x.line()); }
            if !tr.is_empty() { let t = x.g.tr(tr); x.f.lanes[t as usize].halt = false; }
            if !st.is_empty() { let s = x.g.st(st); x.f.posts[s as usize].halt = false; x.f.posts[s as usize].not_before = 0; }
            let mut back = 0; while back < 40 { back += 1; x.run(t + back * DAY / 4); if x.line() <= keep + 3 && x.f.toks.iter().filter(|t| matches!(t.c, Cargo::Body { .. })).count() <= x.keep_b + 3 { break; } }
            x.f.sound(&x.g).unwrap();
            println!("  {what}: {most} on the line at the most, {} still waiting at the gate; as before {:.1} days later", x.orders, back as f64 / 4.0);
        }
        // ---- the same days, once in steps""")
open(p,'w').write(s)
