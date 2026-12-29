#!/usr/bin/env python3
"""Wraps the prose of a page at a width: paragraphs and list items, not tables, headings, fences. What stands in backticks or is the text of a link is never torn apart."""
import re, sys
W = int(sys.argv[2]) if len(sys.argv) > 2 else 172
def glue(s):
    s = re.sub(r'`[^`]*`', lambda m: m.group(0).replace(' ', '\x00'), s)
    return re.sub(r'\[[^\]]*\]\([^)]*\)', lambda m: m.group(0).replace(' ', '\x00'), s)
def fold(text, first, rest):
    out, line = [], first
    empty = True
    for w in glue(text).split():
        if not empty and len(line) + 1 + len(w) > W:
            out.append(line); line = rest + w
        else:
            line += w if empty else ' ' + w
        empty = False
    out.append(line)
    return [l.replace('\x00', ' ') for l in out]
def wrap(src):
    out, par, fence = [], [], False
    def flush():
        nonlocal par
        if not par: return
        m = re.match(r'^(\s*)([*-]|\d+\.)(\s+)', par[0])
        if m:
            first = m.group(0); rest = ' ' * len(first)
            out.extend(fold(' '.join([par[0][len(first):]] + [p.strip() for p in par[1:]]), first, rest))
        else:
            ind = re.match(r'^\s*', par[0]).group(0)
            out.extend(fold(' '.join(p.strip() for p in par), ind, ind))
        par = []
    for l in src.split('\n'):
        if l.startswith('```'):
            flush(); fence = not fence; out.append(l); continue
        if fence or l.startswith('|') or l.startswith('#') or l.startswith('![') or not l.strip():
            flush(); out.append(l); continue
        if re.match(r'^\s*([*-]|\d+\.)\s+', l) or l.startswith('**Code:**') or l.startswith('**Seen') or l.startswith('**Drawn') or l.startswith('**For') or l.startswith('**Every key'):
            flush(); par = [l]; continue
        par.append(l)
    flush()
    return '\n'.join(out)
if __name__ == '__main__':
    p = sys.argv[1]
    t = open(p, encoding='utf-8').read()
    sys.stdout.write(wrap(t))
