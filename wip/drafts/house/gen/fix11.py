R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''                    if post.make == "hang" && option != "down" { self.frames_them(s, t); }''','''                    if post.make == "hang" && option != "down" { self.frames_them(s, t); self.is_nobodys(t); }'''),
('''                if let Some(t) = first { self.frames_them(s, t); }
                if let Some(t) = first {
                    let x = self.dice(self.flow.tok(t).c.slip().lot as u64, 0x65);
                    let d = self.flow.tok_mut(t).c.slip_mut();
                    // (nobody's trunk need not go before Auntie: it says X on it, or C, when it is tipped out)
                    if !d.some && d.letter == Letter::None { d.letter = if x < 0.9 { Letter::X } else { Letter::C }; }
                }
''','''                if let Some(t) = first { self.frames_them(s, t); self.is_nobodys(t); }
'''),
('''    fn used_up(&mut self, s: St, k: u8)''','''    /// Nobody's trunk need not go before Auntie: it says X on it, or C, as soon as it hangs.
    fn is_nobodys(&mut self, t: Tok) {
        let x = self.dice(self.flow.tok(t).c.slip().lot as u64, 0x65);
        let d = self.flow.tok_mut(t).c.slip_mut();
        if !d.some && d.letter == Letter::None { d.letter = if x < 0.9 { Letter::X } else { Letter::C }; }
    }
    fn used_up(&mut self, s: St, k: u8)'''),
])
