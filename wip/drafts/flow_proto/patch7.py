p='src/main.rs'
s=open(p).read()
s=s.replace("fn mean(v: &[f64]) -> f64 {","""impl Works {
    fn dump(&self) {
        let c = |c: &Cargo| match c { Cargo::Soul { fate, begun, .. } => format!("soul:{fate:?}{}", if *begun { "!" } else { "" }), Cargo::Body { fate, begun, .. } => format!("body:{fate:?}{}", if *begun { "!" } else { "" }), Cargo::Frame => "frame".into(), Cargo::Head { want, .. } => format!("head{want}"), Cargo::Trunk { good, .. } => format!("trunk:{good}"), Cargo::Part { .. } => "part".into(), Cargo::Load { .. } => "load".into(), x => format!("{x:?}") };
        println!("-- at {:.2} days", self.f.now as f64 / 2.4e6);
        for (i, l) in self.f.lanes.iter().enumerate() { if l.q.is_empty() && l.owed == 0 { continue; } let t = &self.g.tracks[i];
            println!("  {:7} owed {} of {:2}: {}", t.id, l.owed, t.cap, l.q.iter().map(|q| { let k = self.f.tok(q.0); format!("{}@{:.1}{}{}", c(&k.c), q.1 as f64 / 1e6, if q.1 == t.um { "|" } else { "" }, k.to.map_or(String::new(), |s| format!(">{}", self.g.posts[s as usize]))) }).collect::<Vec<_>>().join("  ")); }
        for (i, p) in self.f.posts.iter().enumerate() { if let Some(r) = &p.run { println!("  [{}] {:.0}/{:.0} s{}{} {:?}", self.g.posts[i], r.t as f64 / 1e3, r.long as f64 / 1e3, if p.halt { " HALT" } else { "" }, if r.over { " over" } else { "" }, r.toks.iter().map(|t| c(&self.f.tok(*t).c)).collect::<Vec<_>>()); } }
    }
}
fn mean(v: &[f64]) -> f64 {""",1)
s=s.replace("fn main() {","fn main() {\n    if std::env::var(\"DUMP\").is_ok() { let mut w = Works::new(5, false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]); for d in std::env::var(\"DUMP\").unwrap().split(',') { let d: f64 = d.parse().unwrap(); w.run((d * 2.4e6) as Ms); w.dump(); } return; }",1)
open(p,'w').write(s)
