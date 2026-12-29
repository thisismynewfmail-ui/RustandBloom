import sys
base=sys.argv[1]
def edit(p, reps):
    p=base+'/'+p
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a)
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('rust/crates/bloom_core/src/life/mill/own_hands.rs',[
('''        ("vault", _) => vec![],
''','''        ("vault", _) => so(8, Head, "kept", none),
'''),
('''        ("hopper", "pick") => one(Arm, "kept", none),
''','''        ("hopper", "pick") => one(Arm, "kept", none),
        ("hopper", "cough") => so(6, Iron, "kept", none),
        ("hopper", "hold") => one(Whole, "kept", (E::Hopper, L::X)),
'''),
('''        ("magnet", "grab") => so(2, Iron, "kept", none),
''','''        ("magnet", _) => so(2, Iron, "kept", none),
'''),
])
edit('rust/crates/bloom_core/src/life/mill/counters.rs',[
('''    // (what the house does by itself, when it has the time)
    let own = |t: &str| ["vault call", "vault part", "vault wall", "vault dark", "hopper cough", "hopper hold", "magnet sweep", "magnet shake", "furnace bank"].iter().any(|o| t.contains(o));
    assert!(never.iter().all(|t| own(t)), "levers that nobody could ever pull: {:?}", never.iter().filter(|t| !own(t)).collect::<Vec<_>>());
''','''    assert!(never.is_empty(), "levers that nobody could ever pull: {never:?}");
'''),
])
