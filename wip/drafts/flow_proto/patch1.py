p='src/main.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert a in s, a[:80]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
rep("Trunk { good: bool, stage: u8 }","Trunk { good: bool, stage: u8 }, Body { fate: Option<Fate>, begun: bool, since: Ms }")
rep("""    w("s-w", 'r',""","""    w("c-h", 'l', st("cart"), st("hang"), 12.0, 0.5, 3);
    w("h-up", 'l', st("hang"), st("store"), 12.0, 0.5, 2);
    w("s-w", 'r',""")
rep("""    w("4-x", 'r',""","""    w("6-d", 'r', n(6), st("hang"), 10.0, 0.35, 2);
    w("4-x", 'r',""")
rep("struct Works { g: Graph,","struct Works { cart: f64, orders_a_day: [f64; 4], keep_b: usize, g: Graph,")
rep("fn new(seed: u64, kuro: bool, keep: usize, line: usize, heads: usize, cubes: usize, supply: f64) -> Works {","fn new(seed: u64, kuro: bool, keep: usize, line: usize, heads: usize, cubes: usize, supply: f64, cart: f64, orders_a_day: [f64; 4]) -> Works {")
rep("let mut w = Works { g, f, seed, keep, frames: 40,","let mut w = Works { cart, orders_a_day, keep_b: if kuro { 8 } else { 10 }, g, f, seed, keep, frames: if kuro { 34 } else { 40 },")
rep("for i in who.iter().take(line) { at[*i].2 = true; }","""let bodies: Vec<usize> = who.iter().copied().skip(line).take(if kuro { 8 } else { 10 }).collect();
        for i in who.iter().take(line) { at[*i].2 = true; }
        let nameless: Vec<(Tr, Um)> = bodies.iter().map(|i| (at[*i].0, at[*i].1)).collect();""")
rep("rounds: (dice(seed, 3, id) * 9.0) as u16, heavy: false } } else { Cargo::Frame };","rounds: (dice(seed, 3, id) * 9.0) as u16, heavy: false } } else if nameless.contains(&(t, s)) { Cargo::Body { fate: Some(w.sort_body(id)), begun: false, since: 0 } } else { Cargo::Frame };")
rep("    fn secs(&self","    fn sort_body(&self, id: u64) -> Fate { let x = dice(self.seed, 12, id); if x < 0.62 { Fate::Pick } else if x < 0.84 { Fate::Cube } else { Fate::Break } }\n    fn secs(&self")
rep("now > when + 6_000_000","now > when + 2_400_000")
rep("* 6000.0 * 1000.0) as Ms; }","* 2400.0 * 1000.0) as Ms; }")
rep("""let to = if now % 60_000 == 0 && x < 0.0045 * n as f64 / 14.0 { let y = dice(self.seed, 44, now); if y < 0.35 { "v-g" } else if y < 0.45 { "v-c" } else if y < 0.60 { "v-b" } else { "v-up" } }""",
 """let [og, oc, ob, os] = self.orders_a_day; let all = og + oc + ob + os; let to = if n > 5 && now % 30_000 == 0 && dice(self.seed, 43, now) < all / 80.0 { let y = dice(self.seed, 44, now) * all; if y < og { "v-g" } else if y < og + oc { "v-c" } else if y < og + oc + ob { "v-b" } else { "v-up" } }""")
rep("let x = dice(self.seed, 43, now / 60_000 * 3 + 1);\n","")
rep("if now % (DAY / 4) == 0 { self.wip","""if dice(self.seed, 7, k) < self.cart / 480.0 && self.free("c-h", 1) && self.f.toks.iter().filter(|t| matches!(t.c, Cargo::Body { .. })).count() < 2 * self.keep_b { let id = self.f.add(Where::Floor, None, Cargo::Body { fate: None, begun: false, since: now }); let t = self.g.tr("c-h"); self.f.put(id, t); self.note("bodies in", 1.0); }
        if now % (DAY / 4) == 0 { self.wip""")
a=s.index("        for t in &self.f.toks {\n            let Cargo::Soul { fate: Some(f), begun: true")
b=s.index("        for (id, s) in calls {")
s=s[:a]+"""        let of = |c: &Cargo| match c { Cargo::Soul { fate: Some(f), begun, since, .. } => Some((*f, *begun, *since, true)), Cargo::Body { fate: Some(f), begun, since } => Some((*f, *begun, *since, false)), _ => None };
        for t in &self.f.toks {
            let Some((f, true, _, soul)) = of(&t.c) else { continue };
            if t.to.is_none() && matches!(t.at, Where::On(_)) { if let Some(s) = self.first(f, &coming, t.id, soul) { *coming.entry(s).or_default() += 1; calls.push((t.id, s)); } }
        }
        for soul in [true, false] {
            let v: Vec<(Ms, Tok, Fate, bool)> = self.f.toks.iter().filter_map(|t| { let (f, b, since, s) = of(&t.c)?; (s == soul).then_some((since, t.id, f, b || t.to.is_some() || !matches!(t.at, Where::On(_)))) }).collect();
            let waiting = self.f.toks.iter().filter(|t| of(&t.c).is_some_and(|o| o.3 == soul && !o.1)).count();
            if waiting <= if soul { self.keep } else { self.keep_b } { continue; }
            // (whoever has been there longest, of those for whom there is room: nobody holds up anybody else)
            let mut w: Vec<_> = v.into_iter().filter(|x| !x.3).collect();
            w.sort_unstable();
            if let Some((id, s)) = w.into_iter().find_map(|(_, id, f, _)| Some((id, self.first(f, &coming, id, soul)?))) { *coming.entry(s).or_default() += 1; calls.push((id, s)); match &mut self.f.tok_mut(id).c { Cargo::Soul { begun, .. } | Cargo::Body { begun, .. } => *begun = true, _ => {} } }
        }
        let _ = line;
"""+s[b:]
a=s.index("    fn first(&self, f: Fate"); b=s.index("    fn idle(&mut self")
s=s[:a]+"""    fn first(&self, f: Fate, coming: &HashMap<St, u8>, id: Tok, soul: bool) -> Option<St> {
        let l: &[&str] = if id % 2 == 0 { &["limber1", "limber2"] } else { &["limber2", "limber1"] };
        let v: &[&str] = match (f, soul) { (Fate::Whole, _) => &["hang"], (Fate::Pick, _) => l, (Fate::Head, _) => &["header"], (Fate::Cube, true) => if id % 3 == 0 { &["drain"] } else { &["cuber"] }, (Fate::Cube, false) => &["cuber"], (Fate::Plate, _) => &["platen"], (Fate::Break, _) => &["shredder"] };
        // (of the places at a door one is kept for whoever has somebody in them)
        v.iter().map(|s| self.g.st(s)).find(|s| coming.get(s).copied().unwrap_or(0) < if soul { 2 } else { 1 })
    }

"""+s[b:]
rep("""\"hang" => { if let (Some(a), Some(b)) = (by(self, "w-h"), by(self, "6-h")) { if self.free("h-s", 1) { self.begin(s, vec![a, b], 22.0, 32.0, 1, &[("h-s", 1)]); } } }""",
"""\"hang" => { if let Some(a) = by(self, "6-d") { if self.free("h-up", 1) { self.begin(s, vec![a], 16.0, 22.0, 0, &[("h-up", 1)]); return; } }
                let who = by(self, "w-h").or(by(self, "c-h"));
                if let (Some(a), Some(b)) = (who, by(self, "6-h")) { if self.free("h-s", 1) { let soul = matches!(self.f.tok(a).c, Cargo::Soul { .. }); let (x, y) = if soul { (22.0, 32.0) } else { (12.0, 16.0) }; self.begin(s, vec![a, b], x, y, 1, &[("h-s", 1)]); } } }""")
rep("""\"hang" => { self.f.gone(run.toks[1]); go(self, id, "h-s", None) }""","""\"hang" => if run.toks.len() > 1 { self.f.gone(run.toks[1]); go(self, id, "h-s", None) } else { *self.souls_out.entry("taken down, whole".into()).or_default() += 1; go(self, id, "h-up", None) }""")
rep("if let Cargo::Soul { fate: f, rounds, .. } = &mut self.f.tok_mut(id).c { *rounds += 1; if f.is_none() { *f = Some(fate); } }","let fb = self.sort_body(id as u64); match &mut self.f.tok_mut(id).c { Cargo::Soul { fate: f, rounds, .. } => { *rounds += 1; if f.is_none() { *f = Some(fate); } } Cargo::Body { fate: f, .. } => if f.is_none() { *f = Some(fb); }, _ => {} }")
rep("""\"header" => if let Some(id) = any { if self.free("h-1", 1)""","""\"header" => if let Some(id) = any { if matches!(self.f.tok(id).c, Cargo::Body { .. }) { if self.free("h-d", 1) && self.free("h-1", 1) { self.begin(s, vec![id], 6.0, 8.0, 0, &[("h-d", 1), ("h-1", 1)]); } return; } if self.free("h-1", 1)""")
rep("""            "header" => {
                if let Cargo::Soul { since""","""            "header" if matches!(self.f.tok(id).c, Cargo::Body { .. }) => { self.f.tok_mut(id).c = Cargo::Trunk { good: dice(self.seed, 32, id as u64) < 0.25, stage: 0 }; go(self, id, "h-d", None); let h = self.g.st("hang"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); let t = self.g.tr("h-1"); self.f.emit(fr, t); }
            "header" => {
                if let Cargo::Soul { since""")
rep("""if id % 3 == 0 { "o-c" } else { "o-x" } }""","""if id % 3 == 0 { "o-c" } else if id % 3 == 1 { "o-x" } else { "o-j" } }""")
rep("""*self.souls_out.entry("shredded".into()).or_default() += 1; }""","""if matches!(self.f.tok(id).c, Cargo::Soul { .. }) { *self.souls_out.entry("shredded".into()).or_default() += 1; } }""")
a=s.index("for (name, kuro, keep, line, heads"); b=s.index("{\n        let t0")
s=s[:a]+"""for (name, kuro, keep, line, heads, cubes, supply, cart, orders) in [("METRO capital, player there", false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), ("METRO town, nobody there", false, 10, 14, 11, 5, 1.4, 22.0, [0.3, 0.05, 0.2, 0.3]), ("KURO town, player there", true, 9, 13, 11, 7, 5.0, 22.0, [0.8, 0.3, 0.6, 0.8])] """+s[b:]
rep("Works::new(5, kuro, keep, line, heads, cubes, supply)","Works::new(5, kuro, keep, line, heads, cubes, supply, cart, orders)",0)
rep("for (id, s) in calls { self.f.tok_mut(id).to = Some(s); }","let (hang, down) = (self.g.st(\"hang\"), self.g.tr(\"6-d\"));\n        for (id, s) in calls { let t = self.f.tok_mut(id); t.to = Some(s); if s == hang { t.by = down; } }")
rep("Cargo::Frame if m < 4 => { t.to = Some(h); m += 1; }","Cargo::Frame if m < 4 => { (t.to, t.by) = (Some(h), up); m += 1; }")
rep("let q: Vec<Tok> = self.f.lanes[r6 as usize]","let up = self.g.tr(\"6-h\");\n        let q: Vec<Tok> = self.f.lanes[r6 as usize]")
rep("let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame);","let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = self.g.tr(\"6-h\");",0)
open(p,'w').write(s)
f=open('src/flow.rs').read()
f=f.replace("pub struct Token<C> { pub id: Tok, pub at: Where, pub to: Option<St>, pub c: C }","pub struct Token<C> { pub id: Tok, pub at: Where, pub to: Option<St>, /** by which way, where there are two to one door */ pub by: Tr, pub c: C }")
f=f.replace("self.toks.push(Token { id, at, to, c })","self.toks.push(Token { id, at, to, by: 255, c })")
f=f.replace("let side = self.tok(id).to.map_or(255, |s| g.way[n as usize][s as usize]);","let tk = self.tok(id);\n                let side = if tk.by != 255 && g.tracks[tk.by as usize].from == t.to { tk.by } else { tk.to.map_or(255, |s| g.way[n as usize][s as usize]) };")
open('src/flow.rs','w').write(f)
