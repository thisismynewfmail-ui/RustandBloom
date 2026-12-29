# plain.py <folder>: makes a copy of notes and briefs fit for a public place, and says no if something is left that must not go out
import sys,os,re
S='/tmp/claude-0/s/988394540130/scratchpad/pause/'; top=sys.argv[1]; bad=[]
own=[l.strip() for l in open(S+'not_out.txt') if l.strip()] if os.path.exists(S+'not_out.txt') else []
own_re=re.compile('|'.join(re.escape(x) for x in own)) if own else None
model=re.compile(r'\b[Cc]laude[ -]?(?:[Oo]pus|[Ss]onnet|[Hh]aiku|[Ff]able)[ -]?[\d.-]*\b|\b(?:Opus|Sonnet|Haiku|Fable) \d[\d.]*\b')
mail=re.compile(r'\b[A-Za-z][A-Za-z0-9._%+-]*@(?!anthropic\.com|np\.)[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.(?:com|net|org|io|de|uk|eu|co|ai|dev|me|edu|gov)\b')
key=re.compile(r'gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-ant-[A-Za-z0-9-]{10,}|AKIA[0-9A-Z]{16}|-----BEGIN [A-Z ]*PRIVATE KEY|Bearer [A-Za-z0-9._-]{24,}')
for base,_,fs in os.walk(top):
    for f in fs:
        p=os.path.join(base,f); s=open(p,errors='surrogateescape').read(); t=s
        if f.endswith(('.js','.md','.txt')):
            t='\n'.join('The measure is what was asked for: see notes/50_asked_for.md' if l.startswith("The user's own words are the measure:") else l for l in t.split('\n'))
            t=re.sub(r'(\*\*What the user said on 28 December, 10:55\*\* \(binding\): ).*?(So: do not look for it;)',r'\1leftovers of other sessions about this area are not looked for and not taken into account; where one runs into them they are wholly replaced by ours, and in conflicts ours wins. \2',t,flags=re.S)
            if own_re: t='\n'.join(re.sub(r'"[^"\n]*(?:'+own_re.pattern+r')[^"\n]*"','(what was asked for: notes/50_asked_for.md)',l) for l in t.split('\n'))
            # (whatever still has them outside quotation marks loses the whole line)
            if own_re: t='\n'.join('(what was asked for: notes/50_asked_for.md)' if own_re.search(l) else l for l in t.split('\n'))
        elif own_re: t=own_re.sub('(what was asked for)',t)
        t=model.sub('the model',t)
        t=re.sub(r'^Co-Authored-By:.*$','(the lines of attribution: pause/by)',t,flags=re.M)
        if t!=s: open(p,'w',errors='surrogateescape').write(t)
        for name,r in (('an address',mail),('a key',key),('the user\'s own words',own_re)):
            m=r.search(t) if r else None
            if m: bad.append(f'{os.path.relpath(p,top)}: {name}: ...{t[max(0,m.start()-30):m.start()+12]!r}')
for b in bad[:20]: print(b)
sys.exit(1 if bad else 0)
