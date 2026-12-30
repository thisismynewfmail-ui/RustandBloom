# collect.py: the last words of every builder of the great works (from the journals of their runs) into notes/reports/great_<name>.md
import json,glob,os
S='/tmp/claude-0/s/988394540130/scratchpad'; W='/root/.claude/projects/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/subagents/workflows/'
for run in ('wf_6c03e702-e1a','wf_38b7d707-f39','wf_ea867889-b7c','wf_fe48e4cb-15e','wf_049afc9c-0d6','wf_ac0dfebe-43a','wf_be023100-e20','wf_38d11949-962','wf_6a520b89-2be','wf_4f618e26-25a','wf_4df43e0e-ebf','wf_78df2b8c-430'):
    j=W+run+'/journal.jsonl'; got=[]
    if os.path.exists(j):
        for l in open(j):
            try: d=json.loads(l)
            except ValueError: continue
            if d.get('type')=='result':
                r=d.get('result') or d.get('value') or d
                t=r if isinstance(r,str) else json.dumps(r)
                got.append(t)
    print(run,len(got),'ended',[len(t) for t in got])
    for k,t in enumerate(got):
        n={'wf_38b7d707-f39':'table','wf_ea867889-b7c':'house','wf_fe48e4cb-15e':'pages','wf_049afc9c-0d6':'giants','wf_ac0dfebe-43a':'light','wf_be023100-e20':'bench','wf_38d11949-962':'proving','wf_6a520b89-2be':'order','wf_4f618e26-25a':'staff','wf_4df43e0e-ebf':'riders','wf_78df2b8c-430':'control'}.get(run) or ('motion' if 'habit' in t[:3000] or 'MOTION' in t[:300].upper() else 'music')
        open(f'{S}/notes/reports/great_{n}.md','w').write(t)
