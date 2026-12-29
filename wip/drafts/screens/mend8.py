import sys
base=sys.argv[1]
def edit(p, reps):
    p=base+'/'+p
    s=open(p).read()
    for a,b,n in reps:
        assert s.count(a)==n,(p,s.count(a),a)
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('rust/crates/bloom_core/src/life/mill/own_hands.rs',[
('''notches: self.notches(l, g, s, make.options),
''','''notches: self.notches(l, g, s, make.options).into_iter().filter(|n| has_a_lever(make.id, n.id)).collect(),
''',1),
('''// ------------------------------------------------------------------------------------------ for whoever goes from desk to desk with a list, and tries every lever there is
''','''/// Is there a lever for it? (What is taken off anybody in the careful bay is gone by the belt at once: there is nothing there to put them together out of. That is done at the bench, two floors down.)
pub(super) fn has_a_lever(make: &str, option: &str) -> bool {
    !(make == "undoer" && option == "remake")
}

// ------------------------------------------------------------------------------------------ for whoever goes from desk to desk with a list, and tries every lever there is
''',1),
])
edit('rust/crates/bloom_core/src/life/mill/own_hands.rs',[
('''        if m.works.flow.posts[s as usize].run.is_some() { m.works.flow.cut_short(s); return Err("It is at something, and lets go of it.".into()); }
''','''        if m.works.flow.posts[s as usize].run.is_some() { m.works.flow.posts[s as usize].stuck = false; m.works.flow.cut_short(s); return Err("It is at something, and lets go of it.".into()); }
''',1),
])
edit('rust/crates/bloom_core/src/life/mill/counters.rs',[
('''                for c in make.options {
''','''                for c in make.options.iter().filter(|c| has_a_lever(make.id, c.id)) {
''',1),
('''            for c in make.options {
''','''            for c in make.options.iter().filter(|c| has_a_lever(make.id, c.id)) {
''',1),
('''use super::own_hands::{Counter, Desk, Stands, JAM};
''','''use super::own_hands::{has_a_lever, Counter, Desk, Stands, JAM};
''',1),
])
