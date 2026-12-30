# only in my own working copy: nobody else's stations, so that it compiles in a tenth of the time
import re, sys
p = sys.argv[1] + '/src/station/mod.rs'
s = open(p).read()
keep = {'head_signal', 'head_lamp', 'belt', 'cup', 'hanger', 'dock', 'robin', 'throat', 'copyist', 'copyist_score', 'plain', 'idle'}
mods = re.findall(r'^pub mod (\w+);$', s, re.M)
gone = [m for m in mods if m not in keep and m != 'takes']
for m in gone:
    s = re.sub(r'^pub mod %s;\n' % m, '', s, flags=re.M)
    s = re.sub(r'\b%s::MAKE, ?' % m, '', s)
    s = re.sub(r'^ *\("\w+", %s::LINES\),\n' % m, '', s, flags=re.M)
    s = re.sub(r'^ *"\w+" => Some\(%s::place\(s, n\)\),\n' % m, '', s, flags=re.M)
open(p, 'w').write(s)
left = [m for m in gone if re.search(r'\b%s::' % m, s)]
if left: print('still named:', left)
