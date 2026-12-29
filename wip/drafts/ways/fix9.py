R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/'
p=R+'mill/lives.rs'; s=open(p).read()
a='''    if let Some(h) = st.soc.works.mills.at_mut(y).and_then(|m| m.crew.iter_mut().find(|h| h.id == hand.id)) { (h.ways.bent, h.relish) = (Bent::Keen, 0.7); }
'''
assert a in s
s=s.replace(a,'''    // (and it is the hour that says at which lever they stand: at this one)
    if let Some(h) = st.soc.works.mills.at_mut(y).and_then(|m| m.crew.iter_mut().find(|h| h.id == hand.id)) { (h.ways.bent, h.relish, h.at) = (Bent::Keen, 0.7, Some(g.st("strip"))); }
''',1)
a='''    (st.you.pos, st.you.eye) = (q, q + Vec3::Y * 1.62);
    st.muster();
    assert!(st.get(v[0]).is_some_and(|a| a.put) && st.could_be_let_down(v[0]), "they hang there, in sight");
'''
assert a in s
s=s.replace(a,'''    (st.you.pos, st.you.eye) = (q, q + Vec3::Y * 1.62);
    st.put_here(hand.id, lever);
    st.muster();
    assert!(st.get(v[0]).is_some_and(|a| a.put) && st.could_be_let_down(v[0]), "they hang there, in sight");
''',1)
a='''    eprintln!("after {t:.1} s {} has hold of them", st.soc.p(held(&st)).given);
'''
assert a in s
s=s.replace(a,'''    eprintln!("after {t:.1} s {} has hold of them; whoever strips is at {:?}, they are at {:?}", st.soc.p(held(&st)).given, st.get(hand.id).map(|a| a.pos), st.get(v[0]).map(|a| a.pos));
''',1)
open(p,'w').write(s)
p=R+'scrap.rs'; s=open(p).read()
a='''q.droid.as_ref().is_some_and(|d| d.owner == 0 && d.torso.is_none() && d.firm.is_none_or(|f| f == l)'''
assert a in s
s=s.replace(a,'''q.droid.as_ref().is_some_and(|d| d.owner == 0 && d.torso.is_none() && d.pressed.is_none() && d.firm.is_none_or(|f| f == l)''',1)
a='''            // (those who hang on the wall down there are not for sale up here)
'''
assert a in s
s=s.replace(a,'''            // (those who hang on the wall down there are not for sale up here; and whoever is a block has a ticket of their own, among the blocks)
''',1)
open(p,'w').write(s)
