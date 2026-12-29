import textwrap,sys,re
H=lambda t: re.sub(r'`[^`]*`|\[[^\]]*\]\([^)]*\)',lambda m:m[0].replace(' ','\x01'),t)
p=sys.argv[1]+'/docs/systems/machines-with-heads.md'
s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
sub("(The rest stand where nobody works.)","(What is left empty is for\nwhoever the player finds, or stands where nobody works.)")
out=[]; code=False
for q in s.split('\n\n'):
    lines=q.split('\n')
    if '```' in q or q.startswith(('|','#','!','*  ')) or max(map(len,lines))<=185: out.append(q); continue
    if q.startswith('* '):
        items=[]
        for l in lines:
            if l.startswith('* '): items.append(l[2:])
            else: items[-1]+=' '+l.strip()
        out.append('\n'.join(textwrap.fill(H(i),178,initial_indent='* ',subsequent_indent='  ',break_long_words=False,break_on_hyphens=False) for i in items)); continue
    if lines[0][:2] in ('1.','2.','3.'): out.append(q); continue
    out.append(textwrap.fill(H(' '.join(l.strip() for l in lines)),178,break_long_words=False,break_on_hyphens=False))
s='\n\n'.join(out).replace('\x01',' ')
open(p,'w').write(s)
