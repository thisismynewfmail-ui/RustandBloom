import subprocess,re,sys,time
D='/tmp/claude-0/s/988394540130/scratchpad/mill/heads/day3/'
sys.argv=['x']; exec(open(D+'table.py').read().split("logs=sys.argv[1:]")[0])
t=open(D+'report.txt').read()
cols=[('in the upload (3a447a6), Kurogane, new','u3.log'),('now, Kurogane, new','n3.log'),('now, Kurogane, works5','o3.log'),('now, Meridian, new','n2.log'),('now, Meridian, works5','o2.log')]
data=[(n,read(f)) for n,f in cols]; data=[(n,u) for n,u in data if u]
o='| | this morning, Kurogane | '+' | '.join(n for n,_ in data)+' |\n'+'|---'*(len(data)+2)+'|\n'
was={'till':0,'terminal':0,'niche':0,'post':3,'fortune':1,'signal':6,'bell':0,'frame':0,'lamp':27,'rack':14,'heap':0}
for s in sorts:
    row=[str(was[s])]
    for n,u in data:
        v=u.get(s,{}); row.append(str(sum(a+b for a,b in v.values())))
    o+=f"| {name.get(s,s)} | "+' | '.join(row)+' |\n'
o+='| **sorts of eleven** | **5** | '+' | '.join(f"**{len([s for s in sorts if u.get(s)])}**" for n,u in data)+' |\n'
o+='| all uses | 51 | '+' | '.join(str(sum(a+b for v in u.values() for a,b in v.values())) for n,u in data)+' |\n'
n3=dict(data)['now, Kurogane, new']
print(o)
def what(u,s): return ', '.join(f"{w} {a+b}" for w,(a,b) in sorted(u.get(s,{}).items(),key=lambda x:-sum(x[1])))
for n,u in data: print(n,{s:what(u,s) for s in ('till','terminal','niche','post','fortune','bell','heap','rack','frame','signal','lamp')})
