R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
def rd(p): return open(p,encoding='utf-8').read()
class F:
    def __init__(s,p): s.p=R+p; s.t=rd(s.p)
    def sub(s,old,new,n=1):
        assert s.t.count(old)==n,(s.p,old[:110],s.t.count(old)); s.t=s.t.replace(old,new)
    def after(s,old,new): s.sub(old,old+new)
out=[]
o=F('life/society.rs')
if 'is_at_the_lever' not in o.t:
    o.sub('''        if self.march(id) {
            return;
        }
        // (whoever has just seen something dreadful''','''        if self.march(id) {
            return;
        }
        // (whoever is on the staff of a scrap works is there, by day and by night: `mill::crew`)
        if self.is_at_the_lever(id) {
            return;
        }
        // (whoever has just seen something dreadful''')
    o.sub('''        self.used_up(id, e, hours);
''','''        self.used_up(id, e, hours);
        // (whoever has had a lever in their hand in a scrap works has done nothing else, and it is in the books of the works: `mill::crew`)
        if e.goal == Goal::Work && self.works_there(id).is_some() {
            return;
        }
''')
out.append(o)
for f in out: open(f.p,'w',encoding='utf-8').write(f.t)
print('written',len(out))
