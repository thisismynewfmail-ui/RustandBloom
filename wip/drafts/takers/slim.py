# only the few stations that are needed here, so that it can be built while thirty others build: my copy only, never the tree
import re
p = 'src/station/mod.rs'; s = open(p).read()
keep = {'cuber', 'cup', 'dock', 'over', 'hanger', 'idle', 'robin', 'throat', 'undoer', 'pull', 'header', 'copyist'}
s = re.sub(r'^pub mod (\w+);\n', lambda m: m.group(0) if m.group(1) in keep else '', s, flags=re.M)
a = s.index('pub const ALL: &[Make] = &['); b = s.index('];', a)
s = s[:a] + 'pub const ALL: &[Make] = &[hanger::MAKE, cup::MAKE, cuber::MAKE, undoer::MAKE, pull::MAKE, header::MAKE,\n' + s[b:]
a = s.index('pub const SAID'); b = s.index('];', a)
s = s[:a] + 'pub const SAID: &[(&str, &[Line])] = &[("undoer", undoer::LINES), ("pull", pull::LINES), ("header", header::LINES),\n' + s[b:]
s = re.sub(r'^        "\w+" => Some\(\w+::place\(s, n\)\),\n', '', s, flags=re.M).replace('pub fn place(id: &str, s: &Spec, n: u16) -> Option<glam::Affine3A> {\n    match id {', 'pub fn place(id: &str, _: &Spec, _: u16) -> Option<glam::Affine3A> {\n    match id {')
open(p, 'w').write(s)
c = open('src/station/copyist.rs').read()
def fn(name):
    i = c.index(f'pub fn {name}('); return c[i:c.index('\n}\n', i) + 3]
if 'pub const MAKE' in c:
    open('src/station/copyist.rs', 'w').write('use glam::Vec3;\npub const COATS: usize = 10;\n' + fn('eye_seat') + fn('root'))
t = open('src/station/throat.rs').read()
t = re.sub(r'^        "\w+" => head_\w+::face\(now\),\n', '', t, flags=re.M)
open('src/station/throat.rs', 'w').write(t)
s = open(p).read()
if 'pub mod vault' not in s: s = s.replace('pub mod copyist;\n', 'pub mod copyist;\npub mod vault { pub fn racks(_: &super::Spec) -> Vec<u8> { vec![0; 40] } }\n', 1)
open(p, 'w').write(s)
