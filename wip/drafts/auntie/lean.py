# In my copy only: leaves out every machine I do not look at, so that it compiles in seconds. Never handed in.
import re
KEEP={'hanger','cup','belt','cuber','undoer','dock','robin','plain','idle','throat','head_lamp','strip','sorter','gills','interview'}
p='src/station/mod.rs'; s=open(p).read()
s=re.sub(r'pub mod (\w+);\n',lambda m: m.group(0) if m.group(1) in KEEP else '',s)
s=re.sub(r'(\w+)::MAKE,[ ]?',lambda m: m.group(0) if m.group(1) in KEEP else '',s)
s=re.sub(r'    \("\w+", (\w+)::LINES\),\n',lambda m: m.group(0) if m.group(1) in KEEP else '',s)
s=re.sub(r'        "\w+" => Some\((\w+)::place\(s, n\)\),\n',lambda m: m.group(0) if m.group(1) in KEEP else '',s)
s=re.sub(r'(\w+)::(\w+)\(([^()]*)\)',lambda m: m.group(0),s)
open(p,'w').write(s)
p='src/lib.rs'; s=open(p).read()
for m in ['works','toy','plan','flow','lay','heard']: s=s.replace(f'pub mod {m};\n','')
open(p,'w').write(s)
