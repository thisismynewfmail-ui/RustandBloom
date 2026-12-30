R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('"W.low" => way(if matches!(d.letter, Letter::C | Letter::D) ||','"W.low" => way(if goes_down(d) ||'),
('"G.dn" if empty || d.errand == Errand::Owner || matches!(d.letter, Letter::C | Letter::D) => "swap.down",','"G.dn" if empty || d.errand == Errand::Owner || goes_down(d) => "swap.down",'),
('let free = |w: &Works<C>, t: &Tok| { let t = w.flow.tok(*t); let d = t.c.slip(); t.to.is_none() && d.errand == Errand::None && matches!(d.letter, Letter::A | Letter::B | Letter::X | Letter::H | Letter::S) };','let free = |w: &Works<C>, t: &Tok| { let t = w.flow.tok(*t); let d = t.c.slip(); t.to.is_none() && d.errand == Errand::None && !goes_down(d) && matches!(d.letter, Letter::A | Letter::B | Letter::X | Letter::H | Letter::S) };'),
('''                Letter::C if down < 24 => {''','''                _ if d.letter != Letter::C && !d.big() && !matches!(d.letter, Letter::A | Letter::B | Letter::X | Letter::H | Letter::S) => {}
                _ if goes_down(&d) && down < 24 => {'''),
('''                Letter::C if age(self, &t) > 33 * 60_000 => self.flow.tok_mut(t).to = Some(g.st("hat")),''','''                _ if goes_down(&d) => if age(self, &t) > 33 * 60_000 { self.flow.tok_mut(t).to = Some(g.st("hat")); },'''),
('''/// The makes before which a table stands:''','''/// Who does not go down the left wall: whoever is to be pressed, or cast, and whoever is too large for its machines. They hang on the small wheel, and go down to the floor from there.
fn goes_down(d: &Docket) -> bool {
    matches!(d.letter, Letter::C | Letter::D) || d.big()
}
/// The makes before which a table stands:'''),
('''                    if teeth { k.add("crack", 3.0 * b(d.big()), &[t], &[(f0, 1), (a1, 1)]); }
''',''),
('if d.big() || s == "book" && !d.some { g.st("press.w") } else { g.st(s) }; }','if d.big() { g.st(if x < 0.5 { "press.w" } else { "press.e" }) } else if s == "book" && !d.some { g.st("press.w") } else { g.st(s) }; }'),
])
edit('toy_great.rs',[
('''        let all = d.grams;
        if gone > 0''','''        // (whoever is too large for the machines on the wall does not hang there)
        if d.big() { self.grams[0] -= (d.grams - 90_000) as u64; (d.grams, d.cm) = (90_000, 185); }
        let all = d.grams;
        if gone > 0'''),
])
