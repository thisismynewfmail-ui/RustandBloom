# the tree's crate in two halves: what others make (a), and what I make (b). Only b is compiled again and again
import re, os, shutil
R='/home/user/RustandBloom/rust/crates/bloom_mill/'; D='/tmp/claude-0/s/988394540130/scratchpad/mill/crush2/'
tops=['arm','bale','body','check','dice','doll','draw','fly','hall','kit','line','paint','phrases','rig','score','shapes','squash','stuff','track']
stations=['belt','cup','dock','hanger','robin','plain','throat','idle']
mine=['over','jaws','shredder','cuber','mangle']
def put(p,s):
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s); print('new:',p[len(D):])
def cut(t,s):
    # (what only the building needs of a kit file is left out here)
    if t=='line': s=re.sub(r'(?:^///[^\n]*\n)*^impl From<crate::flow::Kind> for Way \{\n.*?^\}\n','',s,flags=re.M|re.S)
    return s
for t in tops: put(D+'a/src/%s.rs'%t, cut(t,open(R+'src/%s.rs'%t).read()))
l=open(R+'src/lib.rs').read()
l=re.sub(r'^pub mod (\w+);\n',lambda m:m.group(0) if m.group(1) in tops+['station'] else '',l,flags=re.M)
put(D+'a/src/lib.rs',l)
for t in stations:
    s=open(R+'src/station/%s.rs'%t).read()
    if t=='throat':
        s=re.sub(r'^\s*"\w+" => head_\w+::face\([^\n]*\),\n','',s,flags=re.M)
        i=s.rfind('#[cfg(test)]'); s=s[:i] if i>0 else s
    put(D+'a/src/station/%s.rs'%t,s)
put(D+'a/src/station/copyist.rs','use glam::Vec3;\npub const COATS: usize = 0;\npub fn root(_i: usize, _h: Vec3) -> Vec3 { Vec3::ZERO }\npub fn eye_seat<K>(_k: K, _h: Vec3, _q: f32) -> Vec3 { Vec3::ZERO }\n')
s=open(R+'src/station/mod.rs').read()
s=re.sub(r'^pub mod (\w+);\n',lambda m:m.group(0) if m.group(1) in stations+['copyist'] else '',s,flags=re.M)
i=s.index('pub const ALL: &[Make] = &['); j=s.index('];',i)
s=s[:i]+'pub const ALL: &[Make] = &[hanger::MAKE, cup::MAKE, belt::MAKE,\n'+s[j:]
i=s.index('pub const SAID'); j=s.index('];',i)
s=s[:i]+'pub const SAID: &[(&str, &[Line])] = &[\n'+s[j:]
i=s.index('pub fn place(id'); j=s.index('\n}\n',i)
s=s[:i]+'pub fn place(_id: &str, _s: &Spec, _n: u16) -> Option<glam::Affine3A> {\n    None'+s[j:]
put(D+'a/src/station/mod.rs',s)
put(D+'b/src/lib.rs','pub use bloom_a::{%s};\npub mod station;\n'%', '.join(tops))
put(D+'b/src/station/mod.rs','pub use bloom_a::station::*;\nuse crate::kit::Bench;\nuse crate::rig::{Pose, Rig};\nuse crate::score::Score;\nuse glam::Vec3;\n'+''.join('pub mod %s;\n'%m for m in mine)+'pub const ALL: &[Make] = &[hanger::MAKE, cup::MAKE, belt::MAKE, cuber::MAKE, jaws::MAKE, shredder::MAKE, mangle::MAKE];\npub fn by_id(id: &str) -> Option<&\'static Make> { ALL.iter().find(|m| m.id == id) }\n')
put(D+'b/examples/mill.rs',open(R+'examples/mill.rs').read())
