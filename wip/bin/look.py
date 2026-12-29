# look.py <checkout> <base>: is there anything in what has come since <base> that must not go out? It reads, and changes nothing.
import sys,os,re,subprocess
S='/tmp/claude-0/s/988394540130/scratchpad/pause/'; top,base=sys.argv[1:3]; bad=[]
own=[l.strip() for l in open(S+'not_out.txt') if l.strip()] if os.path.exists(S+'not_out.txt') else []
rules=[('an address',re.compile(r'\b[A-Za-z][A-Za-z0-9._%+-]*@(?!anthropic\.com|np\.)[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.(?:com|net|org|io|de|uk|eu|co|ai|dev|me|edu|gov)\b')),
 ('a key',re.compile(r'gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-ant-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16}|-----BEGIN [A-Z ]*PRIVATE KEY|Bearer [A-Za-z0-9._-]{24,}')),
 ('the name of a model',re.compile(r'\b[Cc]laude[ -]?(?:[Oo]pus|[Ss]onnet|[Hh]aiku|[Ff]able)[ -]?[\d.-]*\b|\b(?:Opus|Sonnet|Haiku|Fable) \d[\d.]*\b')),
 ('a path of the workshop',re.compile(r'/tmp/claude|/root/\.claude|scratchpad'))]
if own: rules.append(("the user's own words",re.compile('|'.join(re.escape(x) for x in own))))
d=subprocess.run(['git','-C',top,'diff','--no-color','-U0',base,'HEAD','--','.',':(exclude)godot/bin'],capture_output=True).stdout.decode(errors='replace'); f=''
for l in d.split('\n'):
    if l.startswith('+++ '): f=l[6:]; continue
    if not l.startswith('+'): continue
    for n,r in rules:
        m=r.search(l)
        if m: bad.append(f'{f}: {n}: ...{l[max(0,m.start()-40):m.end()+20]!r}')
for f in subprocess.run(['git','-C',top,'log','--format=%an <%ae>',f'{base}..HEAD'],capture_output=True,text=True).stdout.split('\n'):
    if f and 'noreply@' not in f: bad.append('a commit by '+f.split('<')[0])
print('\n'.join(sorted(set(bad))[:40]) or 'nothing in it that must not go out'); sys.exit(1 if bad else 0)
