import sys
root = sys.argv[1]; bad = 0
def edit(path, pairs):
    global bad
    p = root + '/' + path; s = open(p).read(); q = s
    for a, b in pairs:
        if b in s: continue
        if a not in s: print('NOT FOUND in', path, ':', a[:110].replace('\n', ' | ')); bad += 1; continue
        s = s.replace(a, b, 1)
    if s != q and not bad: open(p, 'w').write(s)
edit('src/rig.rs', [
('''            let h = hand(w, d, front);
''','''            // (one that hangs straight down looks nowhere: it may be told to go by its own left and right)
            let h = if self.sideways.contains(&k) { sideways(w, d, foot.transform_vector3(Vec3::X), roll) } else { hand(w, d, front) };
'''),
('''    /// arms whose hand is turned by their own left and right, and not by where they look: for one whose shoulder sits on somebody's side, and that reaches down past them
''','''    /// arms whose hand is turned by their own left and right, and not by where they look: for one whose shoulder sits on somebody's side, and that reaches down past them; and for a
    /// spine that hangs straight down
'''),
])
edit('src/phrases.rs', [
('''        let l = foot.inverse().transform_point3(w);
        return crate::rig::sideways(''','''        if a.free { return crate::rig::sideways(w, d, foot.transform_vector3(Vec3::X), roll); }
        let l = foot.inverse().transform_point3(w);
        return crate::rig::sideways('''),
])
print('free:', 'all in' if not bad else f'{bad} not found')
sys.exit(1 if bad else 0)
