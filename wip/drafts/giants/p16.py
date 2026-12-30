S='/tmp/claude-0/s/988394540130/scratchpad/'
R=S+'copy/giants/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for x,y in subs:
        assert t.count(x)==1,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(R+f,"w").write(t)
edit("examples/great.rs",[('''    fig.has = n("has", 63.0) as u8;
''','''    fig.has = n("has", 63.0) as u8;
    // (somebody of another height, `tall=2.4`: right in every joint, for `through` and `high`; drawn they look like a doll that has been pulled)
    if o.contains_key("tall") { fig = Figure { has: fig.has, ..Figure::new(n("tall", 1.65)) }; }
''')])
edit("src/station/tower.rs",[('''Vec3::new(0.15, 0.15 * n, 0.36 * tall.clamp(0.8, 3.0)) }''','''Vec3::new(0.15, 0.15 * n, 0.36 * tall.clamp(0.8, 1.9)) }''')])
edit("src/station/hat.rs",[('''    let o = d.rolls(&mut s, shut + secs(0.5), secs(3.0), &GOES, [0.0, -92.0], Ease::In);
    d.is_sent_off(&mut s, o);
''','''    let o = d.rolls(&mut s, shut + secs(0.5), secs(3.0), &GOES, [0.0, -92.0], Ease::In);
    d.is_sent_off(&mut s, o);
    // (whoever is taller than it is high in there goes down on their heels before the lid comes)
    let stoops = ((j.tall - 2.0) / 0.9).clamp(0.0, 1.0);
    if stoops > 0.0 {
        s.fold(0, shut - secs(2.4), secs(1.0), 0.30 + 0.55 * stoops, Ease::Soft);
        s.seat(0, shut - secs(2.4), secs(1.0), Spot::at([0.0, LID + 0.772 * k * (1.0 - 0.62 * stoops) + 0.02, deep + 0.10 * stoops]), Quat::IDENTITY, Ease::Soft);
    }
''')])
print("tall ones")
