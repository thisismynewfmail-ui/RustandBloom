p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/mill/touched.rs'; s=open(p).read()
s=s.replace('''    let at = st.you.pos + Vec3::X * 0.8;
    st.put_android(who, Berth::Free, at);
    st.on_stage(who);
''','''    let at = st.you.pos + Vec3::X * 0.8;
    st.put_here(who, at);
''')
s=s.replace('''d.what == What::Limb && d.lot == 7), "it knows whose it was: {:?}"''','''d.what == What::Limb), "{:?}"''')
s=s.replace('''    seconds(&mut st, l, 20.0);
    if mill(&st, l).works.flow.get(tok).is_some_and(|t| t.at == Where::In(s)) && mill(&st, l).works.flow.runs(&g, s as usize) {
''','''    seconds(&mut st, l, 20.0);
    if mill(&st, l).works.flow.get(tok).is_some_and(|t| t.at == Where::In(s)) && mill(&st, l).works.flow.runs(&g, s as usize) {
        stands_by(&mut st, l, tok);
''')
s=s.replace('''    let block = lies(&mut st, l, &g, "cuber.stacker"''','''    assert!(mill(&st, l).works.flow.get(tok).is_some(), "it has been washed, and hangs somewhere");
    let block = lies(&mut st, l, &g, "cuber.stacker"''')
s=s.replace('''    for (i, s) in [Seat::LegL, Seat::LegR, Seat::ArmL, Seat::ArmR].into_iter().enumerate() { let _ = st.strip_part(PLAYER, who, s, Some(5 + i)); }
''','''    for (i, s) in [Seat::LegL, Seat::LegR, Seat::ArmL, Seat::ArmR].into_iter().enumerate() { st.strip_part(PLAYER, who, s, Some(5 + i)).expect("off"); }
''')
open(p,'w').write(s)
p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/mill/victims.rs'; s=open(p).read()
a='''        let Some(k) = m.minds.iter().position(|i| i.who == id) else { return };
        let i = m.minds.remove(k);
'''
assert a in s
s=s.replace(a,'''        // (whoever has only just been hung there has seen the inside of it all the same)
        let i = match m.minds.iter().position(|i| i.who == id) { Some(k) => m.minds.remove(k), None => Inside { who: id, since: now, ..Default::default() } };
''',1)
open(p,'w').write(s)
