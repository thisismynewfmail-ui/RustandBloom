# diaries_now.py <run> ..: what each of the stopped helpers of these runs said and did, in order, for whoever goes on with their work
import json,glob,os,sys,time
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/bin')
from handover import digest, D
O='/tmp/claude-0/s/988394540130/scratchpad/notes/'
for run in sys.argv[1:]:
    for f in sorted(glob.glob(D+run+'/agent-*.jsonl')):
        meta=f[:-6]+'.meta.json'; m=json.load(open(meta)) if os.path.exists(meta) else {}
        who=(m.get('label') or m.get('description') or os.path.basename(f)[6:14]).replace(':','_').replace(' ','_')
        o,n=digest(f); p=O+f'diary_{who}.md'
        open(p,'w').write(f'# What {who} said and did, in order ({n} steps), until everything was paused on 29 December at 08:38\n'+'\n'.join(o)+'\n')
        print(f'{who:20} {os.path.basename(f)[6:23]} {n:5} steps {os.path.getsize(p)//1024:4} KB')
