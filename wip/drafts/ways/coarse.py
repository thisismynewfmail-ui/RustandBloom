p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_many.rs'; s=open(p).read()
s=s.replace('''//! other side of the shaft, two floors up, three floors down. Whoever is near is somebody, with a doll and a face of their own that looks about. A dozen metres off one sees that it is a head, whose it is and which way it looks, and no more than that; and a hundred dolls are some hundreds
//! of things to draw. So from there on a dozen of them are one model, put together on a thread out of what each of them looked like when they were last seen by themselves, one part to
//! each, and drawn as the machines are (`mill.rs`): where each of them is, is a line on the sheet. Whoever comes nearer has a doll again in the same picture, and in the same place.
''','''//! other side of the shaft, two floors up, three floors down. Whoever is near is somebody, with a doll and a face of their own that looks about. A dozen metres off one sees that it is a
//! head, whose it is and which way it looks, and no more than that; and a hundred dolls are some hundreds of things to draw. So from there on a dozen of them are one model, put together on a
//! thread out of what each of them looked like when they were last seen by themselves, one part to each, and drawn as the machines are (`mill.rs`): where each of them is, is a line on the
//! sheet. Whoever comes nearer has a doll again in the same picture, and in the same place.
''',1)
a='''            if let Some(q) = who { let own = q.3; parts.extend(baked(*q, &own, true)); }
            Seen { parts, root: Affine3A::IDENTITY }
'''
assert a in s
s=s.replace(a,'''            if let Some(q) = who { let own = q.3; parts.extend(baked(*q, &own, true)); }
            for q in &mut parts { coarser(q, GRAIN); }
            Seen { parts, root: Affine3A::IDENTITY }
''',1)
a='''/// Some of the sides of something that the millwright has made,'''
assert a in s
s=s.replace(a,'''/// What is finer than that is left out: nobody sees it from the other side of a shaft, and it is half of all there is. (Corners that lie in one place lie in one place still.)
fn coarser(q: &mut Skin, grain: f32) {
    let at: Vec<Vec3> = q.s.pos.iter().map(|p| (Vec3::from(*p) / grain).round() * grain).collect();
    let mut had = vec![u32::MAX; at.len()];
    let (mut s, mut polish) = (Surf::default(), vec![]);
    for t in q.s.idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| at[t[i] as usize]);
        if (b - a).cross(c - a).length() < grain * grain * 0.5 { continue; }
        for i in t.iter().map(|i| *i as usize) {
            if had[i] == u32::MAX {
                had[i] = s.pos.len() as u32;
                s.pos.push(at[i].into());
                s.nrm.push(q.s.nrm[i]);
                s.uv.push(q.s.uv[i]);
                polish.extend(q.polish.get(i).copied());
            }
            s.idx.push(had[i]);
        }
    }
    (q.s, q.polish) = (s, polish);
}
'''+a,1)
a='''const NAME: &str = "many";
'''
assert a in s
s=s.replace(a,'''/// And of them nothing is drawn that is finer than that, metres.
const GRAIN: f32 = 0.025;
'''+a,1)
open(p,'w').write(s)
