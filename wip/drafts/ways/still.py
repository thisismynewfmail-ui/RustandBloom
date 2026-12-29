p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
a=s.index("    fn hand_goes("); b=s.index("    // ------------------------------------------------------------- one of many (`works_many.rs`)")
t=s[a:b]
def sub(x,y):
    global t
    assert x in t, x[:80]
    t=t.replace(x,y,1)
sub('''        let (b, dt, beat) = (&mut self.hand, m.dt.min(0.1), self.beat);
        let Some((mid, lo, hi)) = b.bay else { return };
''','''        let (b, beat) = (&mut self.hand, self.beat);
        let Some((mid, lo, hi)) = b.bay else { return };
        // (somebody has stopped it, or its floor stands still, or there is no current: then it hangs there with whatever it has. And when the world stands still so does it)
        let off = h.look.stations.iter().any(|s| s.id == "pegs" && (s.halt || s.dark || s.still));
        let dt = if off { 0.0 } else { m.dt.min(0.1) * h.pace.clamp(0.0, 1.5) };
        b.clock += dt;
''')
sub("        b.seen += dt;\n","        b.seen += m.dt;\n")
t=t.replace("stir(m.clock *","stir(b.clock *")
sub('''                if m.clock > b.until || b.until > m.clock + 30.0 {
                    let mut d = Dice::new(h.no ^ (m.clock * 9.0) as u64);
                    b.until = m.clock + d.range(4.0, 11.0);
''','''                if b.clock > b.until {
                    let mut d = Dice::new(h.no ^ (b.clock * 9.0) as u64);
                    b.until = b.clock + d.range(4.0, 11.0);
''')
sub("open: b.open, clock: m.clock, idle }","open: b.open, clock: b.clock, idle }")
s=s[:a]+t+s[b:]
x='''    /// what it feels after when there is nothing to do, and until when
    after: Vec3,
    until: f32,
'''
assert x in s
s=s.replace(x,'''    /// what it feels after when there is nothing to do, and until when; by a clock of its own, that stands still when it does
    after: Vec3,
    until: f32,
    clock: f32,
''',1)
open(p,'w').write(s)
