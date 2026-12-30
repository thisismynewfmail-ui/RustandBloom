R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''        let m = Made::by_id(&d.how)?;
        let k = (d.at as usize).checked_sub(m.stops.len())?;
''','''        let m = Made::by_id(&d.how)?;
        let k = (d.at as usize).checked_sub(m.stops.len())?;
        // (whoever has only given a hand for it, and has had to be asked to the end, gets off where the others are told back: that is all that was needed of her)
        if d.some && !m.awake() { return Some(("crossing", BY)); }
'''),
('''            // (what has nobody in it and nobody has ordered is through when it has been tried: out to the lorry)
''','''            if o == BY { k.add(BY, 1.0, &[t], &[(t0, 1), (c2, 1)]); return; }
            // (what has nobody in it and nobody has ordered is through when it has been tried: out to the lorry)
'''),
('''            None if option == "home" => {''','''            None if option == BY => if owes(self, 2, Car::Cup) { self.is_thanked(g, s, t, 2); },
            None if option == "home" => {'''),
])
