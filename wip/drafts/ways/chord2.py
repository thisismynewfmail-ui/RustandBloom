R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
def edit(p, subs):
    s=open(R+p).read()
    for a,b in subs:
        assert s.count(a)==1, (p, s.count(a), a[:110])
        s=s.replace(a,b,1)
    open(R+p,'w').write(s)
edit('rust/crates/bloom_godot/src/works_hand.rs', [('''use bloom_core::life::mill::look::{Look, Piece};
''','''use bloom_core::life::mill::look::{Look, Piece, Seen};
''')])
edit('rust/crates/bloom_mill/src/ride.rs', [('''    /// Whoever is on a way is seen on that way at any moment between two steps, and goes along it at the pace at which it goes: a real works, for some minutes, at every picture.
''','''    /// Whatever lies on a belt is turned little by little where the belt goes round a corner, and not from one picture to the next.
    #[test]
    fn what_lies_on_a_belt_turns_with_it() {
        let toy = Toy::new(0, 5, Trade::TOWN, Rules::default());
        let (net, mut n, mut most, mut had) = (net(&toy.g), 0, 0.0f32, 0.0f32);
        for t in 0..toy.g.ways.len() as Tr {
            let w = net.way(t);
            if !matches!(w.kind, crate::flow::Kind::Belt | crate::flow::Kind::Chute) { continue; }
            let (mut was, mut old) = (net.lies(t, 0.0), w.at(0.0).1);
            for k in 1..(w.long() * 100.0) as usize {
                let s = k as f32 * 0.01;
                let (now, own) = (net.lies(t, s), w.at(s).1);
                assert!((now.length() - 1.0).abs() < 1e-3, "{}: {now}", w.id);
                // (where it goes back on itself there is no telling which way something lies)
                if w.at((s - 0.24).max(0.0)).0.distance(w.at((s + 0.24).min(w.long())).0) > 0.25 { (most, n) = (most.max(was.angle_between(now)), n + 1); }
                had = had.max(old.angle_between(own));
                (was, old) = (now, own);
            }
        }
        assert!(n > 1000 && most < 0.14, "{n}: {most} at once");
        assert!(had > most * 1.5, "that would have been no trouble: {had}");
    }
    /// Whoever is on a way is seen on that way at any moment between two steps, and goes along it at the pace at which it goes: a real works, for some minutes, at every picture.
''')])
