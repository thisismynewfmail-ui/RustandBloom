# my copy only: leave out every machine that is not mine or needed by mine, so that it compiles soon
import re,os,glob
keep=['belt','cup','hanger','dock','robin','plain','throat','headline','exam','wipe','quiet']
# (and whatever the kept ones ask for)
for _ in range(4):
    for f in list(keep):
        for n in re.findall(r'\b(?:super::)?(head_\w+)::',open(f'src/station/{f}.rs').read()):
            if n not in keep and os.path.exists(f'src/station/{n}.rs'): keep.append(n)
make=['belt','cup','headline','exam','wipe','quiet']
s=open('src/station/mod.rs').read()
s=re.sub(r'^((?:#\[[^\n]*\]\n)*)pub mod (\w+);\n',lambda m: m.group(0) if m.group(2) in keep else '',s,flags=re.M)
a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)+2
s=s[:a]+'pub const ALL: &[Make] = &['+', '.join(f'{m}::MAKE' for m in make)+'];'+s[b:]
a=s.index('pub const SAID'); b=s.index('];',a)+2
s=s[:a]+'pub const SAID: &[(&str, &[Line])] = &['+', '.join(f'("{m}", {m}::LINES)' for m in make[2:])+'];'+s[b:]
s=re.sub(r'^\s*"(\w+)" => Some\((\w+)::place\(s, n\)\),\n',lambda m: m.group(0) if m.group(2) in keep else '',s,flags=re.M)
open('src/station/mod.rs','w').write(s)
l=open('src/lib.rs').read()
for m in ['flow','heard','lay','plan','toy','works']: l=re.sub(rf'^((?:#\[[^\n]*\]\n)*)pub mod {m};\n','',l,flags=re.M)
open('src/lib.rs','w').write(l)
for f in glob.glob('examples/*.rs'):
    if not f.endswith('mill.rs'): os.remove(f)
print(re.findall(r'^pub mod (\w+);',s,re.M))
