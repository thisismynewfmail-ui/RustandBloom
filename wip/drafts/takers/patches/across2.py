import sys
root = sys.argv[1]; bad = 0
def edit(path, pairs):
    global bad
    p = root + '/' + path; s = open(p).read()
    for a, b in pairs:
        if a == '': continue
        if a not in s:
            if b and b in s: continue
            print('NOT FOUND in', path, ':', a[:100].replace('\n', ' | ')); bad += 1; continue
        if b in s and a in b: continue
        s = s.replace(a, b, 1)
    open(p, 'w').write(s)
edit('src/rig.rs', [
('''    pub free: bool,
    /// its hand is turned by its own left and right, and not by where it looks: for one whose shoulder sits on somebody's side, and that reaches down past them
    pub sideways: bool,
}''','''    pub free: bool,
}'''),
('''let tool = if a.sideways {''','''let tool = if self.sideways.contains(&k) {'''),
('''    pub arms: Vec<Arm>,
    pub joins: Vec<Join>,''','''    pub arms: Vec<Arm>,
    /// arms whose hand is turned by their own left and right, and not by where they look: for one whose shoulder sits on somebody's side, and that reaches down past them
    pub sideways: Vec<usize>,
    pub joins: Vec<Join>,'''),
('''bones: b.bones, arms: b.arms,''','''bones: b.bones, arms: b.arms, sideways: b.sideways,'''),
])
edit('src/arm.rs', [(''', sideways: false });''',''' });''')])
edit('src/phrases.rs', [('''    if a.sideways {
''','''    if rig.sideways.contains(&arm) {
''')])
edit('src/kit.rs', [
('''    pub arms: Vec<crate::rig::Arm>,
''','''    pub arms: Vec<crate::rig::Arm>,
    /// which of them have a shoulder that looks to the side (`Rig::sideways`)
    pub sideways: Vec<usize>,
'''),
('''joins: vec![], arms: vec![],''','''joins: vec![], arms: vec![], sideways: vec![],'''),
])
print('across2:', 'all in' if not bad else f'{bad} not found')
