p='/tmp/claude-0/s/988394540130/scratchpad/copy/locks/rust/crates/bloom_mill/src/station/rattle_plate.rs'
t=open(p).read()
def r(a,b):
    global t
    assert t.count(a)==1,(a[:90],t.count(a))
    t=t.replace(a,b)
r('''        let still = (Spot::On(b.on, at), turn);
        p.rode.push((r.0, Rests { from: still, to: still, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }, 1.0 - k));
        p.rides.push(r);
    }
    p.says.extend(q.says);
''','''        let still = (Spot::On(b.on, at), turn);
        // (a part that its habit has on something anyhow goes back to that)
        let was = p.rides.iter().find(|w| w.0 == r.0).map(|w| w.1).unwrap_or(Rests { from: still, to: still, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 });
        p.rides.retain(|w| w.0 != r.0);
        p.rode.retain(|w| w.0 != r.0);
        p.rode.push((r.0, was, 1.0 - k));
        p.rides.push(r);
    }
    for h in q.heeds { p.heeds.push(Heeds { much: h.much * k, ..h }); }
    p.says.extend(q.says);
''')
r('use crate::rig::{Reach, Rests, Spot, Way};','use crate::rig::{Heeds, Reach, Rests, Spot, Way};')
open(p,'w').write(t)
