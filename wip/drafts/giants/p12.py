import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
R=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/'
def edit(f,subs):
    t=open(R+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(R+f,"w").write(t)
edit("tower.rs",[
('''    let edge = |ceiling: f32| ceiling - DEEP - UP;
''','''    // (the die has a hollow in it: what touches their hair is its rim, and what presses them is what is up in the hollow)
    let (rim, edge) = (|y: f32| y - UP, |ceiling: f32| ceiling - DEEP - UP);
'''),
('''edge(up + 0.01), Ease::Oil);''','''rim(up + 0.01), Ease::Oil);'''),
('''edge(down + 0.01), Ease::Notch(3));''','''rim(down + 0.01), Ease::Notch(3));'''),
('''    let stop = reaches(j.tall, 1.0) + s.dice.range(0.10, 0.16) - DEEP - UP;''','''    let stop = reaches(j.tall, 1.0) + s.dice.range(0.05, 0.11) - UP;'''),
# from outside, and not over their head
('''        s.point(h, Way::Dir(Vec3::new(-o * 0.7, -0.7, 0.1)), 0.4);
        s.open(h, 0.8, 0.2, Ease::Out);
        s.over(h, at.off([o * 0.03, 0.0, 0.0]), 0.55, Ease::Soft, [o * 0.15, 0.10, 0.0]);''','''        s.point(h, Way::Dir(Vec3::new(-o * 0.94, -0.28, 0.12)), 0.4);
        s.open(h, 0.8, 0.2, Ease::Out);
        s.over(h, at.off([o * 0.03, 0.0, 0.0]), 0.60, Ease::Soft, [o * 0.34, 0.02, 0.0]);'''),
('''        s.over(h, shoulder(o).off([o * 0.03, 0.05, 0.02]), 0.7, Ease::Soft, [o * 0.16, 0.12, 0.0]);''','''        s.over(h, shoulder(o).off([o * 0.03, 0.05, 0.02]), 0.7, Ease::Soft, [o * 0.34, 0.06, 0.0]);'''),
])
edit("old.rs",[
('''    if s.dice.chance(0.4) { s.go(lip, Dof::RX, t - 0.75, 0.22, 17.0, Ease::Notch(2)); s.go(lip, Dof::RX, t - 0.45, 0.16, 0.0, Ease::In);''','''    if s.dice.chance(0.4) { s.go(lip, Dof::Y, t - 0.75, 0.22, 0.17, Ease::Notch(2)); s.go(lip, Dof::Y, t - 0.45, 0.16, 0.0, Ease::In);'''),
('''    s.go(lip, Dof::RX, t, 0.7, 84.0, Ease::Oil);''','''    // (straight up, as a blade goes up in its guides; and it comes down behind them)
    s.go(lip, Dof::Y, t, 0.7, 1.00, Ease::Oil);'''),
('''    s.go(lip, Dof::RX, e - 0.16, 0.16, 0.0, Ease::In);''','''    s.go(lip, Dof::Y, e - 0.16, 0.16, 0.0, Ease::In);'''),
])
print("laid in",R)
