R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('examples/great.rs',[
('''Waits::Box(s) => format!("{} is not done{}", g.posts[s as usize].id, if f.posts[s as usize].stuck { ": something is stuck in it" } else { "" }),''','''Waits::Box(s) => format!("{} is not done{}{}", g.posts[s as usize].id, if f.posts[s as usize].stuck { ": something is stuck in it" } else { "" }, f.posts[s as usize].run.as_ref().map_or(String::new(), |r| format!(" ({}: {:.0} of {:.0} beats)", r.t_last(&r_did(&r_t, s)), r.t as f64 / 1165.0, r.long as f64 / 1165.0))),'''),
('''                println!("beat {:5}: {} cannot: {}", f.pulse.last(f.now).0, q.gangs[a].id, v.join(", "));''','''                println!("beat {:5}: {} cannot ({} beats after the last time{}): {}", f.pulse.last(f.now).0, q.gangs[a].id, f.pulse.last(f.now).0 - m.since, if m.hurry > 0 { ", and somebody is waiting for something on it" } else { "" }, v.join(", "));'''),
])
t=open(R+'examples/great.rs').read()
t=t.replace('r.t_last(&r_did(&r_t, s))','r_did(s)').replace('''        let q = g.gears.as_deref().expect("a great house");
        for (a, m) in f.gangs''','''        let q = g.gears.as_deref().expect("a great house");
        let r_did = |s: St| r.t.w.did_last(s).to_string();
        for (a, m) in f.gangs''')
open(R+'examples/great.rs','w').write(t)
edit('src/gears.rs',[
('''/// The gates shut, and the bell goes, so many beats before a stroke; so many beats into it everybody is in their box, and the gates open; and so often a wall that could not move tries again.
pub const BELL: u64 = 4;''','''/// The gates shut so many beats before a stroke, for whoever has just gone past one has to be out of the way; and so many beats before it the bell goes. So many beats into it everybody is in their box, and the gates open; and so
/// often a wall that could not move tries again.
pub const SHUT: u64 = 8;
pub const BELL: u64 = 4;'''),
('''    /// the bell has gone, and its gates are shut
    pub bell: bool,''','''    /// its gates are shut; and the bell has gone
    pub shut: bool,
    pub bell: bool,'''),
('''        if (k + BELL) % AGAIN == 0 {
            if due(m, k + BELL) { if self.is_ready(g, q, a, self.pulse.when(k + BELL)) { self.gangs[a].bell = true; } else { self.gangs[a].late += 1; } }
        } else if''','''        if (k + SHUT) % AGAIN == 0 {
            self.gangs[a].shut = due(m, k + SHUT) && self.is_ready(g, q, a, self.pulse.when(k + SHUT));
            if due(&self.gangs[a], k + SHUT) && !self.gangs[a].shut { self.gangs[a].late += 1; }
        } else if (k + BELL) % AGAIN == 0 && self.gangs[a].shut {
            self.gangs[a].bell = true;
        } else if'''),
('''            self.gangs[a].bell = false;
            if !self.is_ready''','''            (self.gangs[a].bell, self.gangs[a].shut) = (false, false);
            if !self.is_ready'''),
('q.shuts[n as usize].iter().any(|a| self.gangs[*a as usize].bell || self.gangs[*a as usize].moving)','q.shuts[n as usize].iter().any(|a| self.gangs[*a as usize].shut || self.gangs[*a as usize].moving)'),
('            (m.since, m.moving, m.next, m.gone) = (k, true, (k / every + 1) * every, m.gone + 1);','            (m.since, m.moving, m.shut, m.next, m.gone) = (k, true, false, (k / every + 1) * every, m.gone + 1);'),
])
