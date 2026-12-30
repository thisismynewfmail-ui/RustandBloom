# writes plan_great_ways.rs out of the table of the design
import sys,re,collections,textwrap
sys.argv=['x']; exec(open('/tmp/claude-0/s/988394540130/scratchpad/house/gen/ways.py').read().split("for n,s in out:")[0])
R={n:s for n,s in out if isinstance(s,str)}; Lst={n:s for n,s in out if not isinstance(s,str)}
F={w['id']:w['floor'] for w in M}
o=[]
o.append('''//! The ways of the great works, one by one, as they were measured when the house was drawn: `metres in Meridian|metres in Kurogane`, or one number where both are the same. Nothing is decided here; how it is read,
//! and what it means, stands in `plan_great.rs`. As long as nobody has laid them they are as long as is written here.
//!
//! In a chain every way lies between two joints and is called after the one at which it ends. `@strip.a` is the switch before that station and `strip.a@` the one behind it; on the river `cup@exam.b` and
//! `exam.b@cup`. Where something falls or rises with a wall there are three numbers with a stroke between them: out to the edge, down or up, and in again.

/// Rings, and the loop under the square: what they are called, and from joint to joint once round.
pub const RINGS: &[(&str, &str)] = &[''')
def wrap(s,ind,w=226):
    return ('\\\n'+' '*ind).join(textwrap.wrap(s,w-ind,break_long_words=False,break_on_hyphens=False,drop_whitespace=True)).replace('\\\n',' \\\n')
for n in ('ring7','square','great','small','floor','ring0','river'): o.append(f'    ("{n}", "{wrap(R[n],8)}"),')
o.append('''];
/// From a switch into a station beside a ring, and out of it again: metres in, metres out. People in frames; and tables.
pub const SIDINGS: &str = "\\''')
def items(l,per=6):
    v=[]; cur=''
    for x in l:
        if len(cur)+len(x)>200: v.append(cur); cur=''
        cur+=(' ; ' if cur else '')+x
    v.append(cur); return ' ; \\\n    '.join(v)
def pack(s):
    a=s.split(); return ' '.join(a)
o.append('    '+items([pack(x) for x in Lst['SIDINGS frames .5']])+'";')
o.append('pub const SIDINGS_0: &str = "\\'); o.append('    '+items([pack(x) for x in Lst['SIDINGS tables .6']])+'";')
# spurs
sp=[]; rest=collections.OrderedDict()
for n,l in Lst.items():
    if n.startswith('SID') or n=='SPURS': continue
    rest[n]=list(l)
c=rest['Cups 0.4']; keep=[]
D2={x.split()[0]:x for x in c}
for x in c:
    i=x.split()[0]
    if i.startswith('in.') and 'out.'+i[3:] in D2 and not i.endswith('.h'): sp.append(f"{i[3:]} {x.split()[2]}")
    elif i.startswith('out.') and 'in.'+i[4:] in D2 and not i.endswith('.h'): pass
    else: keep.append(x)
rest['Cups 0.4']=keep
o.append('/// The river of heads has a way over the gallery to every station that wants one, and back: both as long.'); o.append('pub const SPURS: &str = "\\'); o.append('    '+items(sp)+'";')
o.append('''/// What moves with the walls: four piers, four rows down, seven roads up. The ways of a row are called after the storey they leave (`row1.14`), the first of them is `row1.in`; the last of a road is `road1.end`.
pub const WALLS: &[(&str, &str)] = &[''')
for n in ['pier1','pier2','pier3','pier4','row1','row2','row3','row4']+[f'road{r}' for r in range(1,8)]: o.append(f'''    ("{n}", "{wrap(R[n].split('   #')[0],8)}"),''')
o.append('''];
/// All the others: sort and metres a second, and then each with its name, from where to where, how long, and its floor; `cap3`: no more than three at once, though there would be room; `table`, `both`: for tables, for tables
/// and frames; `frame`: a hoist that takes a frame with whoever hangs in it; `^`: straight up or down, and whoever comes after somebody has to keep further off; `stroke`: goes with the walls.
pub const OTHERS: &[(&str, f32, &str)] = &[''')
for n,l in rest.items():
    k,v=n.split(); 
    if not l: continue
    o.append(f'    ("{k}", {float(v)}, "\\'); o.append('        '+items(l).replace('\n    ','\n        ')+'"),')
o.append('];')
t='\n'.join(o)+'\n'
open('/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/plan_great_ways.rs','w').write(t)
print(len(t.split('\n')),'lines',len(t),'bytes; longest',max(map(len,t.split('\n'))))
# floors of the river, and of rings
import json as J
print({w['id']:w['floor'] for w in M if w['ring']=='river'})
print({w['ring']:w['floor'] for w in M if w['ring'] and w['ring']!='river'})
