# my copy knows only the stations I need: everything else would only have to be compiled
import re
B='/home/user/RustandBloom/rust/crates/bloom_mill/src/'
keep=['belt','cup','dock','hanger','robin','plain','throat','jaws','shredder','cuber','mangle','over','idle']
s=open(B+'station/mod.rs').read()
if 'pub mod over;' not in s: s=s.replace('pub mod dock;','pub mod dock;\npub mod over;')
s=re.sub(r'^pub mod (\w+);\n',lambda m:m.group(0) if m.group(1) in keep else '',s,flags=re.M)
i=s.index('pub const ALL: &[Make] = &['); j=s.index('];',i)
s=s[:i]+'pub const ALL: &[Make] = &[\n    hanger::MAKE, cup::MAKE, belt::MAKE, cuber::MAKE, jaws::MAKE, shredder::MAKE, mangle::MAKE,\n'+s[j:]
i=s.index('pub const SAID'); j=s.index('];',i)
said=s[i:j]
said=''.join(l for l in said.splitlines(True) if not re.match(r'\s*\("(\w+)"',l) or re.match(r'\s*\("(\w+)"',l).group(1) in keep)
if '("cuber"' not in said: said+='    ("cuber", cuber::LINES),\n'
s=s[:i]+said+s[j:]
i=s.index('pub fn place(id'); j=s.index('\n}\n',i)
s=s[:i]+'pub fn place(_id: &str, _s: &Spec, _n: u16) -> Option<glam::Affine3A> {\n    None'+s[j:]
old=open('src/station/mod.rs').read()
if old!=s: open('src/station/mod.rs','w').write(s)
l=open(B+'lib.rs').read()
tops=['arm','bale','body','check','dice','doll','draw','fly','hall','kit','line','paint','phrases','rig','score','shapes','squash','station','stuff','track']
l=re.sub(r'^pub mod (\w+);\n',lambda m:m.group(0) if m.group(1) in tops else '',l,flags=re.M)
if open('src/lib.rs').read()!=l: open('src/lib.rs','w').write(l)

t=open(B+'station/throat.rs').read()
t=re.sub(r'^\s*"\w+" => head_\w+::face\([^\n]*\),\n','',t,flags=re.M)
i=t.rfind('#[cfg(test)]')
if i>0: t=t[:i]
if open('src/station/throat.rs').read()!=t: open('src/station/throat.rs','w').write(t)
