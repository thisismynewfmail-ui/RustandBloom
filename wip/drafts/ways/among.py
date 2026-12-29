p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1, a[:100]
    s=s.replace(a,b,n)
sub('''    dist: f32,
    tick: u32,
    owed: f32,
''','''    dist: f32,
    /// it was one of many in the last picture: whether those are to be seen is asked for all of them at once (`works_many.rs`)
    among: bool,
    tick: u32,
    owed: f32,
''')
sub("dist: 1e3, tick: seed as u32,","dist: 1e3, among: false, tick: seed as u32,")
sub('''        self.dist = mid.distance(m.eye);
        self.peek -= dt;
        if self.peek > 0.0 { return; }
        self.peek = if self.dist < 18.0 { 0.11 } else { 0.24 } + (self.seed % 7) as f32 * 0.01;
''','''        self.dist = mid.distance(m.eye);
        if self.among { (self.shown, self.blind, self.peek) = (true, 0, 0.0); return; }
        self.peek -= dt;
        if self.peek > 0.0 { return; }
        // (of what is far off and behind something it is enough to know it a moment later)
        self.peek = if self.dist < 18.0 { 0.11 } else if self.shown { 0.24 } else { 0.38 } + (self.seed % 7) as f32 * 0.01;
''')
# hangs
sub('''        if r.shown && self.is_far_across(h, m, p, who, r) {
''','''        r.among = r.shown && self.is_far_across(h, m, p, who, r);
        if r.among {
''')
# rides
sub('''            if self.is_one_of_many(h, m, of, id, r.dist, &seat) { return; }
''','''            r.among = self.is_one_of_many(h, m, of, id, r.dist, &seat);
            if r.among { return; }
''')
# keeps
sub('''            if matches!(p.what, What::Head | What::Cube) && self.is_one_of_many(h, m, of, id, r.dist, &at) { return; }
''','''            r.among = matches!(p.what, What::Head | What::Cube) && self.is_one_of_many(h, m, of, id, r.dist, &at);
            if r.among { return; }
''')
sub('''        if far && self.many.far(key, of, || look, &(at * own), m.floor) {
''','''        r.among = far && self.many.far(key, of, || look, &(at * own), m.floor);
        if r.among {
''')
open(p,'w').write(s)
