#!/usr/bin/env python3
# my copy: everything of the crate, but the great stations only as they stood in at first (they do their deeds, and that is all). So it compiles in seconds
import re,subprocess,os,glob
R='/home/user/RustandBloom'; T=R+'/rust/crates/bloom_mill/'; M='/tmp/claude-0/s/988394540130/scratchpad/mill/ways/'
MINE={'src/ride.rs','src/ways.rs','src/lib.rs','src/station/mod.rs','src/rig.rs'}
KEEP=['belt','cup','dock','hanger','idle','robin','plain','cuber','undoer']
def put(p,s):
    os.makedirs(os.path.dirname(M+p),exist_ok=True)
    if not os.path.exists(M+p) or open(M+p).read()!=s: open(M+p,'w').write(s); print('took',p)
old=subprocess.run(['git','-C',R,'show','09be777:rust/crates/bloom_mill/src/station/mod.rs'],capture_output=True,text=True).stdout
STAND=[m for m in re.findall(r'^pub mod (\w+);',old,flags=re.M) if m not in KEEP]
for m in STAND:
    put(f'src/station/{m}.rs',subprocess.run(['git','-C',R,'show',f'09be777:rust/crates/bloom_mill/src/station/{m}.rs'],capture_output=True,text=True).stdout)
for m in KEEP: put(f'src/station/{m}.rs',open(T+f'src/station/{m}.rs').read())
for f in glob.glob(M+'src/station/*.rs'):
    n=os.path.basename(f)[:-3]
    if n not in KEEP+STAND+['mod']: os.remove(f); print('dropped',n)
s=open(T+'src/station/mod.rs').read()
ALL=KEEP+STAND
s=re.sub(r'^pub mod (\w+);\n',lambda m: m.group(0) if m.group(1) in ALL else '',s,flags=re.M)
a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)+2
makes=[m for m in ALL if m not in('dock','robin','idle','plain')]
s=s[:a]+'pub const ALL: &[Make] = &['+', '.join(m+'::MAKE' for m in makes)+'];'+s[b:]
a=s.index('pub const SAID'); b=s.index('];',a)+2
s=s[:a]+'pub const SAID: &[(&str, &[Line])] = &[];'+s[b:]
s=re.sub(r'^\s*"(\w+)" => Some\((\w+)::place\(.*\n',lambda m: m.group(0) if m.group(2) in ('headline','hopper','stacker') else '',s,flags=re.M)
s+='''
/// (nobody runs anything in this copy)
pub mod throat { pub fn places(_: &crate::rig::Rig) -> usize { 0 } }
'''
put('src/station/mod.rs',s)
for f in glob.glob(T+'src/*.rs'):
    n='src/'+os.path.basename(f)
    if n in MINE: continue
    put(n,open(f).read())
l=open(T+'src/lib.rs').read()
if 'pub mod ride;' not in l: l=l.replace('pub mod rig;','pub mod ride;\npub mod rig;')
if 'pub mod ways;' not in l and os.path.exists(M+'src/ways.rs'): l=l.replace('pub mod track;','pub mod track;\npub mod ways;')
put('src/lib.rs',l)
