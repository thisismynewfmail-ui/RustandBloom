#!/usr/bin/env python3
# stage.py <full commit> <machines to leave out..>: a commit like the full one, without those machines (their files, and their lines in the lists). Prints its number.
import subprocess,sys,re,os
C='/tmp/claude-0/s/988394540130/scratchpad/copy/table'
env=dict(os.environ,GIT_INDEX_FILE='/tmp/claude-0/s/988394540130/scratchpad/mill/table/stage.index')
def git(*a,i=None): return subprocess.run(['git','-C',C,*a],input=i,capture_output=True,text=True,check=True,env=env).stdout
full=sys.argv[1]; out=sys.argv[2:]
git('read-tree',full)
M='rust/crates/bloom_mill/src/'
def put(p,s):
    h=git('hash-object','-w','--stdin',i=s).strip(); git('update-index','--cacheinfo',f'100644,{h},{p}')
def edit(p,L):
    s=git('show',f'{full}:{p}')
    for rx in L:
        s,n=re.subn(rx,'',s,flags=re.M)
        assert n==1,(p,rx,n)
    put(p,s)
for m in out:
    for f in [m]+(['clasp_score'] if m=='clasp' else []): git('update-index','--force-remove',f'{M}station/{f}.rs')
if out:
    edit(M+'station/mod.rs',[r for m in out for r in ([rf'^pub mod {m};\n',rf' {m}::MAKE,',rf'^    \("{m}", {m}::LINES\),\n']+([r'^pub mod clasp_score;\n'] if m=='clasp' else []))])
    edit(M+'heard.rs',[rf'^        "{m}" => &\[\("arm.*\n' for m in out])
    edit('rust/crates/bloom_core/src/life/mill/taste.rs',[rf'^    "{m}" \{{ .*\n' for m in out])
    edit('docs/systems/table-for-two.md',[rf'^\| `{m}` \| .*\n' for m in out]+([r', `mill one clasp out.png option=grip`'] if 'clasp' in out else []))
t=git('write-tree').strip()
print(git('commit-tree',t,'-p',full,'-m','table: without '+(' '.join(out) or 'nothing left out')).strip())
