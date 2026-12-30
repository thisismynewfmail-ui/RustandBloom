R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''            "S.up" if to == Some("regulator") || (0..4).any(row) => "swap.up",''','''            "S.up" if matches!(to, Some("regulator" | "points")) || (0..4).any(row) => "swap.up",'''),
('''                    // (they are called to a row as soon as they hang on the great one: until then to the first of them)
                    self.flow.tok_mut(t).to = Some(row(2));''','''                    // (over to the great one, where he has them before his eyes: to which row he calls them is another matter)
                    self.flow.tok_mut(t).to = g.find("points");'''),
('self.flow.tok(**t).to.is_some_and(|s| (0..4).any(|k| s == row(k)))).count();','self.flow.tok(**t).to.is_some_and(|s| g.posts[s as usize].id == "points" || (0..4).any(|k| s == row(k)))).count();'),
('''        let what = t.c.slip().what;
        let (at, on) = (g.nodes[n as usize].as_str(), g.ways[w as usize].id.as_str());
''','''        let what = t.c.slip().what;
        let (at, on) = (g.nodes[n as usize].as_str(), g.ways[w as usize].id.as_str());
        // (they hang on the great wheel now, where he wanted them)
        if at == "G.up" && t.to.is_some_and(|s| g.posts[s as usize].id == "points") { self.flow.tok_mut(id).to = None; }
'''),
])
