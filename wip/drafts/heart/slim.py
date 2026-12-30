#!/usr/bin/env python3
# a thin copy of the crate that has only what my four stations need: it compiles while one looks at it
import os, re, shutil, filecmp
A='/tmp/claude-0/s/988394540130/scratchpad/mill/heart/'; B=A+'slim/'
KEEP={'hanger','cup','dock','robin','plain','idle','throat','drain','lamps','unwind','scullery'}
GONE={'plan','flow','works','toy','lay'}
os.makedirs(B+'src/station',exist_ok=True); os.makedirs(B+'examples',exist_ok=True)
def put(path, text):
    if not os.path.exists(path) or open(path).read()!=text: open(path,'w').write(text)
shutil.copyfile(A+'Cargo.toml',B+'Cargo.toml')
for f in os.listdir(A+'src'):
    if f.endswith('.rs') and f[:-3] not in GONE:
        t=open(A+'src/'+f).read()
        if f=='lib.rs': t='\n'.join(l for l in t.split('\n') if not re.match(r'pub mod (%s);'%'|'.join(GONE), l))
        put(B+'src/'+f,t)
for k in KEEP: put(B+'src/station/'+k+'.rs', re.sub(r'^.*=> head_\w+::.*\n','',open(A+'src/station/'+k+'.rs').read(),flags=re.M))
t=open(A+'src/station/mod.rs').read()
mods=set(re.findall(r'^pub mod (\w+);',t,re.M))
for m in mods-KEEP:
    t=re.sub(r'^pub mod %s;\n'%m,'',t,flags=re.M)
    t=re.sub(r'\b%s::MAKE, ?'%m,'',t); t=re.sub(r'\b%s::MAKE\b,?'%m,'',t)
    t=re.sub(r'^\s*\("[\w]+", %s::LINES\),\n'%m,'',t,flags=re.M)
    t=re.sub(r'^\s*"\w+" => Some\(%s::place\(s, n\)\),\n'%m,'',t,flags=re.M)
put(B+'src/station/mod.rs',t)
for e in ('mill.rs','count.rs'): put(B+'examples/'+e, open(A+'examples/'+e).read())
