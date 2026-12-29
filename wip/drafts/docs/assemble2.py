import sys
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/mill/docs')
import tables, wrap
wrap.W = 178
H='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/pages/'
r=lambda n: open(H+n,encoding='utf-8').read()
t = r('heads.md') + "## The eleven\n\n" + tables.heads() + '\n' + r('heads_b.md')
out = wrap.wrap(t).rstrip('\n') + '\n'
open('/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/systems/machines-with-heads.md','w',encoding='utf-8').write(out)
print(len(out.split('\n')), 'lines', len(out.split()), 'words')
