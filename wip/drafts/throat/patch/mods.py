import os, sys
root = sys.argv[1]
p = root + '/src/station/mod.rs'; s = open(p).read(); was = s
for m in ['throat', 'head_lamp', 'head_signal'] + sys.argv[2:]:
    if not os.path.exists(f'{root}/src/station/{m}.rs'): continue
    if f'pub mod {m};' not in s:
        s = s.replace("pub mod undoer;", f"pub mod {m};\npub mod undoer;", 1)
    if m != 'throat' and f'{m}::MAKE' not in s:
        a = "pub const ALL: &[Make] = &["; assert s.count(a) == 1
        s = s.replace(a, a + ("\n    " if s[s.index(a) + len(a)] == '\n' else "") + f"{m}::MAKE,")
for i, m in [('lamp', 'head_lamp'), ('signal', 'head_signal')]:
    if f'("{i}", {m}::LINES)' not in s and os.path.exists(f'{root}/src/station/{m}.rs'):
        a = "pub const SAID: &[(&str, &[Line])] = &[\n"; assert s.count(a) == 1
        s = s.replace(a, a + f'    ("{i}", {m}::LINES),\n')
if s != was: open(p, 'w').write(s); print('changed mod.rs')
