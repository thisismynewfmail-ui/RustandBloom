p='src/main.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
rep("""*self.souls_out.entry("taken down, whole".into()).or_default() += 1; go(self, id, "h-up", None) }""","""*self.souls_out.entry("taken down, whole".into()).or_default() += 1; go(self, id, "h-up", None); let h = self.g.st("hang"); let up = self.g.tr("6-h"); let fr = self.f.add(Where::Floor, Some(h), Cargo::Frame); self.f.tok_mut(fr).by = up; self.f.put(fr, up); }""")
rep("""w("6-h", 'r', n(6), st("hang"), 10.0, 0.35, 5);""","""w("6-h", 'r', n(6), st("hang"), 14.0, 0.35, 6);""")
rep("fn line(&self) -> usize {","fn frames_there(&self) -> usize { self.f.toks.iter().filter(|t| match t.c { Cargo::Frame => true, Cargo::Soul { .. } | Cargo::Body { .. } => match t.at { Where::On(l) => self.g.tracks[l as usize].circuit == 0 && !matches!(self.g.tracks[l as usize].id, \"s-w\" | \"w-h\"), Where::In(s) => !matches!(self.g.posts[s as usize], \"intake\" | \"strip\" | \"wash\" | \"cart\" | \"store\") && !(self.g.posts[s as usize] == \"hang\" && self.f.posts[s as usize].run.as_ref().is_some_and(|r| r.toks.len() > 1)), _ => false }, _ => false }).count() }\n    fn line(&self) -> usize {")
rep("""w.f.sound(&w.g).unwrap_or_else(|e| panic!("day {}: {e}", d / 4));""","""w.f.sound(&w.g).unwrap_or_else(|e| panic!("day {}: {e}", d / 4)); let n = w.frames_there(); assert!(n as u32 == w.frames, "day {}: {n} frames of {}", d / 4, w.frames);""")
rep("""if x.line() <= keep + 3 && x.f.toks.iter().filter(|t| matches!(t.c, Cargo::Body { .. })).count() <= x.keep_b + 3 { break; }""","""if x.line() <= keep + 2 && x.orders == 0 { break; }""")
open(p,'w').write(s)
