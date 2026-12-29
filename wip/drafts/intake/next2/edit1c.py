R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
G='bloom_godot/src/works_ways.rs'
sub(G,'''    /// a place in the house's room: their own cuffs, the light over them, where they are being taken
    At(Vec3),
}
''','''    /// a place in the house's room: their own cuffs, the light over them, where they are being taken
    At(Vec3),
    /// what was theirs until a minute ago, and goes along the belt behind them
    Thing(Tok),
}
/// What has been taken off whoever that is, as far as it lies on the belt behind the row still: it has their number on it.
fn was_theirs<'a>(h: &'a Here, p: &'a Piece) -> impl Iterator<Item = &'a Piece> + 'a {
    h.look.ways.iter().filter(|w| &*w.id == bloom_mill::works::TRAY).flat_map(|w| &w.on).map(|o| &o.1).filter(move |o| o.plate.lot == p.plate.lot && p.plate.lot != 0)
}
''')
sub(G,'''            if d.chance(0.12) { if let Some(o) = m.cast.near(face, 3.4)''','''            // (and after what was theirs)
            if !talks && d.chance(0.4) { if let Some(o) = was_theirs(h, p).find(|o| m.lay(h, o).is_some_and(|a| Vec3::from(a.translation).distance(face) < 7.0)) { r.eyes = Eyes::Thing(o.tok); } }
            if d.chance(0.12) { if let Some(o) = m.cast.near(face, 3.4)''')
sub(G,'''            Eyes::Who(id) => m.cast.face(id),
''','''            Eyes::Who(id) => m.cast.face(id),
            Eyes::Thing(t) => was_theirs(h, p).find(|o| o.tok == t).and_then(|o| m.lay(h, o)).map(|a| a.translation.into()),
''')
