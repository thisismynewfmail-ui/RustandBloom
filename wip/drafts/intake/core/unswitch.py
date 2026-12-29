# takes the switch out: from then on the row always stands. Run once on the copy
import re,sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/intake/rust/crates/'
def sub(f,a,b,n=1):
    s=open(R+f).read()
    assert s.count(a)==n,(f,s.count(a),a[:80])
    open(R+f,'w').write(s.replace(a,b))
P='bloom_mill/src/plan.rs'
sub(P,'''    if !row_stands() { v.truncate(v.len() - 5); }
''','')
s=open(R+P).read()
i=s.index('/// Does the row behind the Intake stand?'); j=s.index('/// So many things lie at most in the broker',i)
s=s[:i]+s[j:]
i=s.index('    if row_stands() {\n'); k=i+len('    if row_stands() {\n')
e=s.index('\n    }\n',k)
body=s[k:e+1]
body=''.join((l[4:] if l.startswith('    ') else l) for l in body.splitlines(True))
s=s[:i]+body+s[e+len('\n    }\n'):]
open(R+P,'w').write(s)
I='bloom_core/src/civ/own/mill/inside.rs'
sub(I,'use bloom_mill::plan::row_stands;\n','')
sub(I,'if row_stands() { 17.9 } else { 19.0 }','17.9')
s=open(R+I).read()
i=s.index('    if row_stands() {\n'); k=i+len('    if row_stands() {\n'); m=s.index('    } else {\n',k); e=s.index('\n    }\n',m)
body=''.join(l[4:] for l in s[k:m].splitlines(True))
s=s[:i]+body+s[e+len('\n    }\n'):]
open(R+I,'w').write(s)
sub('bloom_core/src/life/duty.rs','if bloom_mill::plan::row_stands() && self.p(id)','if self.p(id)')
sub('bloom_core/src/life/mill/belongings.rs','''    if !bloom_mill::plan::row_stands() { return None; }
''','')
sub('bloom_core/src/life/mill/crew.rs','''    let row = if bloom_mill::plan::row_stands() { row } else { &[] };
''','')
sub('bloom_core/src/life/mill/crew.rs','8 + if bloom_mill::plan::row_stands() { ROW } else { 0 } + tier.min(4) as usize','8 + ROW + tier.min(4) as usize')
sub('bloom_core/src/life/mill/fitted.rs','        if bloom_mill::plan::row_stands() { self.has_something_with_them(id); }\n','        self.has_something_with_them(id);\n')
sub('bloom_core/src/life/mill/fitted.rs','else if bloom_mill::plan::row_stands() { self.has_something_with_them(id); }','else { self.has_something_with_them(id); }')
T='bloom_core/src/life/mill/searched.rs'
s=open(R+T).read()
s=s.replace('''//!
//! (As long as the row stands only for whoever asks for it, `plan::row_stands`, these have nothing to say without it.)
''','')
s=s.replace(' Nothing, as long as there is no row.','').replace('fn a_house(black: bool) -> Option<(Society, Place)> {\n    if !plan::row_stands() { return None; }\n','fn a_house(black: bool) -> (Society, Place) {\n').replace('    Some((s, l))\n}\nfn mill(','    (s, l)\n}\nfn mill(')
s=re.sub(r'let Some\(\(mut s, l\)\) = a_house\(([^\n;]*)\) else \{ return \};',r'let (mut s, l) = a_house(\1);',s)
s=s.replace('use bloom_mill::plan;\n','')
open(R+T,'w').write(s)
print('left:',s.count('row_stands'),s.count('else { return }'))
N='bloom_core/src/civ/own/mill/numbers.rs'
sub(N,'pub const DRAWN: u16 = 7;','pub const DRAWN: u16 = 8;')
