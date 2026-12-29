import re,sys
D='/tmp/claude-0/s/988394540130/scratchpad/mill/heads/day3/'
sorts=['till','terminal','niche','post','fortune','signal','bell','frame','lamp','rack','heap']
name={'niche':'box at a door','fortune':'fortune box'}
def read(f):
    try: t=open(D+f).read()
    except OSError: return None
    if 'sorts of eleven' not in t and ' in ' not in t: return None
    u={}
    for l in t.split('\n'):
        m=re.match(r'\s+(\w+) (\w+)\s+(somebody|by itself|the player)\s+(\d+)\s*$',l)
        if m: u.setdefault(m[1],{}).setdefault(m[2],[0,0]); u[m[1]][m[2]][0 if m[3]!='by itself' else 1]+=int(m[4])
    return u if re.search(r'test result: ok',t) else None
logs=sys.argv[1:]
data=[(f,read(f)) for f in logs]
print('| | '+' | '.join(f for f,_ in data)+' |'); print('|---'*(len(data)+1)+'|')
for s in sorts:
    row=[]
    for f,u in data:
        if u is None: row.append('?'); continue
        v=u.get(s,{}); n=sum(a+b for a,b in v.values())
        row.append(f"**{n}**: "+', '.join(f"{w} {a+b}" for w,(a,b) in sorted(v.items(),key=lambda x:-sum(x[1]))) if n else '0')
    print(f"| {name.get(s,s)} | "+' | '.join(row)+' |')
for f,u in data:
    if u: print(f, 'sorts',len([s for s in sorts if u.get(s)]),'uses',sum(a+b for v in u.values() for a,b in v.values()),'by somebody',sum(a for v in u.values() for a,b in v.values()))
