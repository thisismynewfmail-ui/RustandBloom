import sys
root = sys.argv[1]
p = root + '/src/station/mod.rs'; s = open(p).read()
if 'pub mod idle;' not in s:
    a = 'pub mod hanger;\n'
    if a not in s: print('NOT FOUND: hanger'); sys.exit(1)
    s = s.replace(a, a + 'pub mod idle;\n', 1)
    open(p, 'w').write(s)
print('mod: in')
