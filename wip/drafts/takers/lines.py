# lines from a list into a station: who, about what, how they are, what they say
import sys, re, shlex
src, rs = sys.argv[1:3]
out = []
topics = {}
for l in open(src):
    l = l.strip()
    if not l: continue
    m = re.match(r'(\w) ("[^"]+"|\S+) (\w+) "(.*)"$', l)
    if not m: print('cannot read', l); continue
    who, about, temper, text = m.groups()
    about = about.strip('"')
    if len(text) > 119: print('too long', len(text), text)
    if 'machine' in text.lower(): print('says it:', text)
    who = {'S': 'Staff', 'V': 'Victim', 'H': 'Head', 'W': 'Watcher'}[who]
    topics.setdefault((who, about), 0); topics[(who, about)] += 1
    out.append(f'    line({who}, "{about}", {temper}, "{text}"),')
block = 'pub const LINES: &[Line] = {\n    use crate::score::Voice::*;\n    use Temper::*;\n    const fn line(who: Voice, about: &\'static str, temper: Temper, text: &\'static str) -> Line { Line { who, about, temper, text } }\n    &[\n' + '\n'.join('    ' + o for o in out) + '\n    ]\n};\n'
s = open(rs).read()
a = s.index('pub const LINES: &[Line] = ')
b = s.index(';\n', a) + 2
if s[a:].startswith('pub const LINES: &[Line] = {'): b = s.index('\n};\n', a) + 4
s = s[:a] + block + s[b:]
open(rs, 'w').write(s)
said = set(re.findall(r'Voice::(\w+), (?:if [^"]*)?((?:"[^"]+"[^"\n]{0,60}?)+)\)', s))
used = set()
for m in re.finditer(r'Voice::(\w+), ([^;]*?)\);', s):
    for t in re.findall(r'"([^"]+)"', m.group(2)): used.add((m.group(1), t))
used = {('Victim' if a == 'Second' else a, b) for a, b in used}
print(len(out), 'lines;', 'nobody has words for:', sorted(used - set(topics)), 'nobody asks for:', sorted(set(topics) - used))
