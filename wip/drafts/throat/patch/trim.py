# my copy only: nothing but what heads need, so that it compiles quickly beside everybody else's work
import re
p = 'src/station/mod.rs'; s = open(p).read()
keep = {'throat','head_lamp','head_signal','head_try','cup','hanger','dock','robin','plain','belt','copyist','copyist_score','vault','idle'}
mods = re.findall(r'^pub mod (\w+);', s, re.M)
gone = [m for m in mods if m not in keep]
for m in gone:
    s = re.sub(rf'^pub mod {m};\n', '', s, flags=re.M)
    s = re.sub(rf'\b{m}::MAKE,\s*', '', s)
    s = re.sub(rf'^\s*\("\w+", {m}::LINES\),\n', '', s, flags=re.M)
    s = re.sub(rf'^\s*"{m}" => Some\({m}::place\(s, n\)\),\n', '', s, flags=re.M)
open(p, 'w').write(s)
