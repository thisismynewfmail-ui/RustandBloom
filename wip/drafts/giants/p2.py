D='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/rust/crates/bloom_mill/src/station/'
def edit(f,subs):
    t=open(D+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:100]); t=t.replace(x,y)
    open(D+f,"w").write(t)
edit("tower.rs",[
# the one that stops is over when they are gone
('''    it.goes(s, j, b(15.0), b(32.0), &nothing);
    it.beats(s, j, b(15.5), b(32.0), &nothing);
    let mut q = b(16.0);
    while q < b(31.0) { it.with_a_blow(s, q, 1.0); q += secs(GEAR); }
''',''),
('''    let e = d.rolls(s, up + 1.0, secs(2.4), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
    d.takes_away(s, rig, e);
    s.end((e + 0.6).max(l.t));''','''    let e = d.rolls(s, up + 1.0, secs(2.4), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
    d.takes_away(s, rig, e);
    // ---- and it goes on striking, as before
    let mut end = (e + 0.6).max(l.t).max(r.t);
    let mut q = b(16.0);
    while q < end { it.with_a_blow(s, q, 1.0); end = end.max(q + secs(2.0)); q += secs(GEAR); }
    it.goes(s, j, b(15.0), end, &nothing);
    it.beats(s, j, b(15.5), end, &nothing);
    s.end(end);'''),
# now and then it jumps
('''    let (round, late) = (s.dice.sign(), s.dice.range(-0.18, 0.18));
''','''    let (round, late) = (s.dice.sign(), s.dice.range(-0.18, 0.18));
    // (and now and then it jumps from under the die, by a hand's breadth, and has to be put straight)
    let jumps = if s.dice.chance(0.45) { s.dice.int(0, 1) } else { 9 };
    let aslant = [s.dice.sign() * s.dice.range(0.07, 0.13), s.dice.range(-0.09, 0.04), s.dice.sign() * s.dice.range(6.0, 14.0)];
'''),
('''        // ---- from both sides: a quarter, and another quarter
        let h = room.at(DONE[i]);
''','''        // ---- from both sides: a quarter, and another quarter
        let h = room.at(DONE[i]);
        if i as i32 == jumps {
            let up = BED + if bar && i == 1 { h.x } else { h.y };
            s.moves_room(0, t + secs(LIES) + 0.02, 0.16, Spot::at([aslant[0], up, aslant[1]]), Quat::from_rotation_y(aslant[2].to_radians()) * q, Ease::Out);
            s.sound(t + secs(LIES) + 0.16, "arm.mill.hop", Spot::at([0.0, BED, 0.0]), 0.6, 0.7);
            s.moves_room(0, t + secs(2.0), 0.35, Spot::at([0.0, up, 0.0]), q, Ease::Soft);
        }
'''),
])
edit("old.rs",[
# it does not always open at the first go
('''    let t = secs(1.2);
    s.go(lip, Dof::RX, t, 0.7, 84.0, Ease::Oil);''','''    let t = secs(1.2);
    if s.dice.chance(0.4) { s.go(lip, Dof::RX, t - 0.75, 0.22, 17.0, Ease::Notch(2)); s.go(lip, Dof::RX, t - 0.45, 0.16, 0.0, Ease::In); s.sound(t - 0.29, "arm.mill.lid", Spot::On(lip, Vec3::ZERO), 0.4, 1.0); }
    s.go(lip, Dof::RX, t, 0.7, 84.0, Ease::Oil);'''),
])
