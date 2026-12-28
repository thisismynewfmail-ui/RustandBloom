# puts the copyist's few lines into files that are not his; says what it has done, and does nothing twice
import sys, os
root, here = sys.argv[1], os.path.dirname(os.path.abspath(__file__))
def edit(path, pairs, more=None):
    p = root + '/' + path
    s = open(p).read(); was = s
    for mark, old, new in pairs:
        if mark in s: continue
        assert s.count(old) == 1, (path, mark, s.count(old))
        s = s.replace(old, new)
    if more:
        mark, f = more
        if mark not in s: s = s.rstrip('\n') + '\n\n' + open(here + '/' + f).read()
    if s != was: open(p, 'w').write(s); print('changed', path)
edit('src/station/mod.rs', [
 ('pub mod copyist;', 'pub mod cuber;\n', 'pub mod copyist;\npub mod copyist_score;\npub mod cuber;\n'),
 ('copyist::MAKE', '];\n/// What is said at a station.\n', '    copyist::MAKE,\n];\n/// What is said at a station.\n'),
 ('("copyist", copyist::LINES)', 'pub const SAID: &[(&str, &[Line])] = &[\n', 'pub const SAID: &[(&str, &[Line])] = &[\n    ("copyist", copyist::LINES),\n'),
])
edit('src/doll.rs', [
 ('    pub kind: u8,\n    pub figure', '    pub figure: Figure,\n}\n\nstruct Read', '    /// what make they are, by the name of the file ([`kind_of`])\n    pub kind: u8,\n    pub figure: Figure,\n}\n\nstruct Read'),
 ('kind: kind_of(', 'Some(Doll { rest,', 'Some(Doll { kind: kind_of(file.rsplit(\'/\').next().unwrap_or(file)), rest,'),
], ('a head in pieces, for the copyist', 'doll_more.rs'))
edit('examples/mill.rs', [
 ('if !nobody && st.make.sort != Sort::Head && st.make.id != "copyist"', 'if !nobody && st.make.sort != Sort::Head {', 'if !nobody && st.make.sort != Sort::Head && st.make.id != "copyist" {'),
 ('.filter(|_| st.make.sort != Sort::Head && st.make.id != "copyist")', 'for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort != Sort::Head) {', 'for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort != Sort::Head && st.make.id != "copyist") {'),
 ('bloom_mill::doll::both(', '    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };\n    let mut rigs = vec![(&st.rig, &f', '''    // the copyist: one in the cradle, and the other in as many pieces as there are of it yet
    if st.make.id == "copyist" {
        use bloom_mill::station::copyist::COATS;
        if held.is_empty() { for (i, d) in st.heads.iter().enumerate().filter(|(i, _)| st.now.heads[*i].there) { let s = st.rig.socket(&format!("neck.{i}")); dolls.push(d.rig(&d.figure.piece(bloom_mill::body::Part::Head).moved(f.bones[s.bone as usize] * Affine3A::from_translation(s.at)), None)); } }
        let coats = std::array::from_fn(|i| p.things.get(COATS + i).map_or(1.0, |r| r.grow));
        for r in bloom_mill::doll::both(&st.heads, &held, &who, &f.things, coats) { dolls.push(r); }
    }
    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let mut rigs = vec![(&st.rig, &f'''),
])
edit('src/heard.rs', [
 ('"copyist" => &[', '        "rebuild" => &[(', '        "copyist" => &[("arm.on.mill.copy.stir", [-1.05, 0.9, -0.45], 0.5, 1.0), ("arm.on.mill.copy.lungs", [0.0, 2.6, 1.9], 0.5, 1.1)],\n        "rebuild" => &[('),
])
