# diaries.py: what each of the stopped builders said and did, in order, for whoever goes on with their work
import json,glob,os,sys
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/bin')
from handover import digest, D
O='/tmp/claude-0/s/988394540130/scratchpad/notes/'
for run in ('wf_5405509d-675','wf_841afac5-032','wf_f9e49461-3de','wf_b4689944-a7e','wf_afb5c75e-5f0','wf_28d56606-446'):
    for f in sorted(glob.glob(D+run+'/agent-*.jsonl')):
        meta=f[:-6]+'.meta.json'; m=json.load(open(meta)) if os.path.exists(meta) else {}
        who=(m.get('label') or m.get('description') or os.path.basename(f)[6:14]).replace(':','_')
        o,n=digest(f); p=O+f'diary_{who}.md'
        open(p,'w').write(f'# What {who} said and did, in order ({n} steps), until everything was paused on 28 December at 13:59\n'+'\n'.join(o)+'\n')
        print(f'{who:20} {os.path.basename(f)[6:23]} {n:5} steps {os.path.getsize(p)//1024:4} KB')
