import re
L='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/lite/src/'
mods=dict(re.findall(r'#\[path = "([^"]+)"\]\npub mod (\w+);',open(L+'lib.rs').read()))
st=dict(re.findall(r'#\[path = "([^"]+)"\]\npub mod (\w+);',open(L+'station/mod.rs').read()))
have=set(mods.values())|{'station','with_shared'}; hs=set(st.values())|{'takes'}
for p,m in list(mods.items())+list(st.items())+[(L+'tool.rs','tool')]:
    t=open(p).read()
    if '#[cfg(test)]' in t: t=t[:t.rindex('#[cfg(test)]')]
    t=re.sub(r'//.*','',t)
    for x in set(re.findall(r'\bcrate::([a-z_]+)(?=::|;| as)',t)):
        if x not in have: print(m,'wants crate::'+x)
    for x in set(re.findall(r'\bstation::([a-z_]+)::',t)):
        if x not in hs: print(m,'wants station::'+x)
    if p in st:
        for x in set(re.findall(r'\bsuper::([a-z_]+)(?=::|;)',t)):
            if x not in hs: print(m,'wants super::'+x)
s=re.sub(r'//.*','',open(L+'station/mod.rs').read())
for x in set(re.findall(r'(?<![:\w])([a-z_]+)::[A-Za-z]',s)):
    if x not in hs and x not in have and x not in('std','glam','crate','super','self','kit','rig','score','body','paint','serde','track','stuff'): print('mod.rs uses',x)
