# handover.py: out of a helper's transcript, what it said and what it did, in order, for whoever goes on with its work
import json,glob,os,sys
D='/root/.claude/projects/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/subagents/workflows/'
S='/tmp/claude-0/s/988394540130/scratchpad/notes/'
def digest(path):
    out=[]; n=0
    for l in open(path):
        try: j=json.loads(l)
        except: continue
        m=j.get('message',{}); c=m.get('content'); t=j.get('timestamp','')[11:16]
        if m.get('role')=='assistant' and isinstance(c,list):
            for x in c:
                if x.get('type')=='text' and x['text'].strip(): out.append(f"\n**{t}** {x['text'].strip()}")
                elif x.get('type')=='tool_use':
                    i=x.get('input',{}); n+=1
                    d=i.get('description') or i.get('file_path') or i.get('command') or json.dumps(i)
                    out.append(f"- {t} {x.get('name')}: {str(d).strip()[:230]}".replace('\n',' '))
    return out,n
if __name__=='__main__':
    for run,names in (('wf_f8cc26eb-0b3',None),('wf_da9c1648-d70',None)):
        for f in sorted(glob.glob(D+run+'/agent-*.jsonl')):
            head=open(f).read(90000)
            import re
            m=re.search(r'YOUR TOPIC: ([A-Z]+)',head) or re.search(r'(SPINE|BUILDINGS|MOVEMENT)',head)
            who=(m.group(1) if m else os.path.basename(f)[6:14]).lower()
            o,n=digest(f); p=S+f'handover_{who}.md'
            open(p,'w').write(f'# What {who} said and did, in order ({n} steps)\n'+'\n'.join(o)+'\n')
            print(who, os.path.basename(f)[6:14], n,'steps', os.path.getsize(p)//1024,'KB')
