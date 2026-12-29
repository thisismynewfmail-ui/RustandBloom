import sys
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/mill/docs')
import tables, wrap
wrap.W = 178
H='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/pages/'
r=lambda n: open(H+n,encoding='utf-8').read()
head = """## What stands there

Thirty-five sorts of station. What is in backticks is what they are called in the plan and in saved worlds, and is for ever; in italics is what people there call them; and the last column is the levers on the desk.

"""
t = r('scrap_a.md') + r('scrap_b.md') + head + tables.stations() + '\n' + r('scrap_c.md') + r('scrap_d.md') + r('scrap_e.md')
out = wrap.wrap(t).rstrip('\n') + '\n'
open('/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/systems/scrap-works.md','w',encoding='utf-8').write(out)
print(len(out.split('\n')), 'lines', len(out.split()), 'words')
