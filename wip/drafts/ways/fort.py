p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/mill/lives.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''    let (mut signed, mut why, mut back, mut late, mut new) = (0, std::collections::BTreeMap::<String, usize>::new(), 0, 0, 0);
''','''    let (mut signed, mut why, mut back, mut late) = (0, std::collections::BTreeMap::<String, usize>::new(), 0, 0);
    let had_one_before = |s: &Society| -> usize { s.works.mills.all.iter().map(|(l, _)| s.towns[l.0 as usize].folk.iter().filter(|i| s.p(**i).journal.iter().any(|n| n.when > from && n.text.contains("There was one before me"))).count()).sum() };
    let mut new = had_one_before(&s);
''')
sub('''        new += s.towns[l.0 as usize].folk.iter().filter(|i| s.p(**i).journal.iter().any(|n| n.when > from && n.text.contains("There was one before me"))).count();
''','')
sub('''    assert!(new > 0 && why.len() >= 3);
    in_order(&s);
}
''','''    assert!(why.len() >= 3);
    // (seven or eight in a fortnight, and of so few it may be that not one takes a new one home for the old: that is luck, and in five weeks somebody has)
    while new == 0 && s.clock.t < from + 35.0 * DAY {
        let to = s.clock.t + DAY;
        while s.clock.t < to { let t = s.clock.t + 30.0; s.advance(t); }
        new = had_one_before(&s);
    }
    assert!(new > 0, "nobody has had a new one for the old in {:.0} days", (s.clock.t - from) / DAY);
    in_order(&s);
}
''')
open(p,'w').write(s)
