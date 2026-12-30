R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('flow.rs',[
('''    #[serde(skip_serializing_if = "is_not")]
    pub(crate) gave: bool,
}''','''    #[serde(skip_serializing_if = "is_not")]
    pub(crate) gave: bool,
    /// and whoever hangs at its beginning when the wall begins to move goes with it, this once: whoever comes on to it while it moves hangs there until the next stroke
    #[serde(skip_serializing_if = "is_not")]
    pub(crate) rides: bool,
}'''),
('(self.turn, self.goes, self.gave, self.rang) = (None, false, false, 0);','(self.turn, self.goes, self.gave, self.rides, self.rang) = (None, false, false, false, 0);'),
('''        l.gave = false;
        if let (Some(to), true) = (to, went)''','''        (l.gave, l.rides) = (false, false);
        if let (Some(to), true) = (to, went)'''),
('                    (l.turn, l.goes) = (None, false);','                    (l.turn, l.goes, l.rides) = (None, false, false);'),
])
edit('gears.rs',[
('''            self.gangs[a].moving = false;
''','''            self.gangs[a].moving = false;
            for t in &q.gangs[a].ways { self.lanes[*t as usize].rides = false; }
'''),
('''            for t in &q.gangs[a].ways {
                let (i, w) = (*t as usize, &g.ways[*t as usize]);
                let End::Node(n) = w.to else { continue };''','''            for t in &q.gangs[a].ways {
                let (i, w) = (*t as usize, &g.ways[*t as usize]);
                self.lanes[i].rides = !self.lanes[i].q.is_empty();
                let End::Node(n) = w.to else { continue };'''),
('''                if let Some(x) = self.lanes[*t as usize].q.first_mut() { x.1 =''','''                if !self.lanes[*t as usize].rides { continue; }
                if let Some(x) = self.lanes[*t as usize].q.first_mut() { x.1 ='''),
])
