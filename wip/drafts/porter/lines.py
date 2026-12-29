import sys
W={'S':'Staff','V':'Victim','W':'Watcher','H':'Head'}
out=[]
for l in open(sys.argv[1]):
    l=l.rstrip('\n')
    if not l: continue
    who,about,temper,text=l.split(' ',3)
    text=text.replace('\\','\\\\').replace('"','\\"')
    out.append(f'    l(Voice::{W[who]}, "{about}", Temper::{temper}, "{text}"),')
print('\n'.join(out))
