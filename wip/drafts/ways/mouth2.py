p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub("if far < 1.8 && over > s + 1.2 { r.mouth","if far < 2.2 && over > s + 1.2 { r.mouth")
sub('''                let to = h.room.inverse() * bed * own;
                let at = match r.mouth {
''','''                let to = h.room.inverse() * bed * own;
                // (nobody has seen it go down: then it has)
                if r.mouth.is_some_and(|q| q.2 == 0.0 && r.s > q.1 + 0.5) { r.mouth = None; }
                let at = match r.mouth {
''')
open(p,'w').write(s)
