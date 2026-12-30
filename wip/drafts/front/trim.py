#!/usr/bin/env python3
# my copy knows only my own stations and what they stand on: so it compiles in seconds
import re
T='/home/user/RustandBloom/rust/crates/bloom_mill/src/'
M='/tmp/claude-0/s/988394540130/scratchpad/mill/front/src/'
KEEP=['belt','cup','dock','hanger','idle','robin','plain','throat']
MINE=['weigh','tally','receive','hang']
MAKES=['hanger','cup','belt']+MINE
s=open(T+'station/mod.rs').read()
s=re.sub(r'^pub mod (\w+);\n', lambda m: m.group(0) if m.group(1) in KEEP+MINE else '', s, flags=re.M)
a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)+2
s=s[:a]+'pub const ALL: &[Make] = &['+', '.join(m+'::MAKE' for m in MAKES)+'];'+s[b:]
a=s.index('pub const SAID'); b=s.index('];',a)+2
s=s[:a]+'pub const SAID: &[(&str, &[Line])] = &['+', '.join(f'("{m}", {m}::LINES)' for m in MINE)+'];'+s[b:]
# whatever asks for a station that is not here
s=re.sub(r'^\s*"(\w+)" => Some\(\w+::place\(s, n\)\),\n','',s,flags=re.M)
# (what the doll asks of the copyist: only its pictures need the true ones)
s+='''
pub mod copyist {
    use glam::Vec3;
    pub const COATS: usize = 0;
    pub fn root(_i: usize, _size: Vec3) -> Vec3 { Vec3::ZERO }
    pub fn eye_seat<K>(_kind: K, _half: Vec3, _q: f32) -> Vec3 { Vec3::ZERO }
}
'''
o=M+'station/mod.rs'
if not __import__('os').path.exists(o) or open(o).read()!=s: open(o,'w').write(s); print('trimmed mod.rs')
l=open(T+'lib.rs').read()
for m in ['works','toy','plan']: l=l.replace(f'pub mod {m};\n','')
o=M+'lib.rs'
if open(o).read()!=l: open(o,'w').write(l); print('trimmed lib.rs')

# (the throat asks each small machine for its face: only those that are here)
t=open(T+'station/throat.rs').read()
t=re.sub(r'^\s*"\w+" => head_\w+::face\([^)]*\),\n','',t,flags=re.M)
o=M+'station/throat.rs'
if not __import__('os').path.exists(o) or open(o).read()!=t: open(o,'w').write(t); print('trimmed throat.rs')
