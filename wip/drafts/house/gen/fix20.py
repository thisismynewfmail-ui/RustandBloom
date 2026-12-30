R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('plan_great.rs',[
('''        let clear = if matches!(w.from, End::Node(n) if many[n as usize]) && w.car != Car::Cup { um(WAITS) } else { 0 };''','''        let clear = if matches!(w.from, End::Node(n) if gate.contains(&n)) { CLEAR } else if matches!(w.from, End::Node(n) if many[n as usize]) && w.car != Car::Cup { um(WAITS) } else { 0 };'''),
('''        if !main { w.cap = cap.min(places); }''','''        // (on a ring nobody waits but behind somebody else; only where something comes up through it the places behind that are not to be taken, or it could not come up)
        if !main || clear == CLEAR { w.cap = cap.min(places); }'''),
('use crate::gears::{Gang, Gears, Ring, Wheel};','use crate::gears::{Gang, Gears, Ring, Wheel, CLEAR};'),
])
edit('works_great.rs',[
('''            // (whoever has come over the gallery for a table that has gone by meanwhile rides on after ten minutes)
            if let Some(h) = k.at(0, |d| d.what == What::Head && d.looked + 600_000 < self.flow.now) { k.lets_by(h, c0); }''','''            // (whoever has come over the gallery for a table that has gone by meanwhile rides on after ten minutes)
            if let Some(h) = k.at(0, |d| d.what == What::Head && d.looked + 600_000 < self.flow.now).filter(|_| self.until_the_stroke(k.g, k.s).is_some_and(|n| n > 12.0)) { k.lets_by(h, c0); }'''),
('''            ("cup@old", What::Head) if on != "slot" => d.rounds = d.rounds.saturating_add(1),''','''            ("cup@old", What::Head) if on != "slot" => d.rounds = d.rounds.saturating_add(1),
            // (from now on they wait before somebody's door)
            (_, What::Head) if on.starts_with("in.") => d.looked = now,'''),
('''        let d = self.flow.tok_mut(id).c.slip_mut();
        match (at, what) {''','''        let now = self.flow.now;
        let d = self.flow.tok_mut(id).c.slip_mut();
        match (at, what) {'''),
])
edit('toy_great.rs',[
('if matches!(d.what, What::Frame | What::Table | What::Load | What::Ware | What::Cube | What::Limb) || matches!(t.at, Where::Kept(..)) {','if matches!(d.what, What::Frame | What::Table | What::Load | What::Ware | What::Cube | What::Limb) || matches!(t.at, Where::Kept(..)) || matches!(t.at, Where::In(s) if g.posts[s as usize].id == "regulator") {'),
])
