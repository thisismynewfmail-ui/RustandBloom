import re,os,glob,collections
R='trial'; d=collections.defaultdict(list)
def nocom(s):
    s=re.sub(r'//[^\n]*',lambda m:' '*len(m.group(0)),s)
    s=re.sub(r'"(?:\\.|[^"\\])*"',lambda m:'"'+' '*(len(m.group(0))-2)+'"' if '\n' not in m.group(0) else '"'+re.sub(r'[^\n]',' ',m.group(0)[1:-1])+'"',s,flags=re.S)
    s=re.sub(r"'(?:\\.|[^'\\\n])'",lambda m:"' '".ljust(len(m.group(0))),s)
    return s
for p in glob.glob(R+'/life/**/*.rs',recursive=True):
    s=nocom(open(p).read())
    for m in re.finditer(r'^( *)impl(?:<[^>]*>)?\s+(\w+)(?:<[^{]*>)?\s*\{',s,re.M):
        i=m.end(); k=1; j=i
        while k and j<len(s):
            if s[j]=='{': k+=1
            elif s[j]=='}': k-=1
            j+=1
        body=s[i:j]
        depth=0; pos=0
        for f in re.finditer(r'fn\s+(\w+)|[{}]',body):
            t=f.group(0)
            if t=='{': depth+=1
            elif t=='}': depth-=1
            elif depth==0: d[(m.group(2),f.group(1))].append(os.path.relpath(p,R+'/life')+':'+str(s[:i+f.start()].count('\n')+1))
for (t,n),v in sorted(d.items()):
    if len(v)>1 and t in('Society','Stage','Mill','Mills','Live','Person','Works','Droid'): print(t,n,v)
