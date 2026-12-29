R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
def rd(p): return open(p,encoding='utf-8').read()
class F:
    def __init__(s,p): s.p=R+p; s.t=rd(s.p)
    def sub(s,old,new,n=1):
        assert s.t.count(old)==n,(s.p,old[:110],s.t.count(old)); s.t=s.t.replace(old,new)
    def after(s,old,new): s.sub(old,old+new)
out=[]
m=F('life/mill/mod.rs')
if 'pub mod loose;' not in m.t:
    m.after('pub mod desk;\n','pub mod loose;\n')
    m.sub('''//! * `crew.rs`, `taste.rs`: those who work there, and how they come to do the one thing and not the other;
''','''//! * `crew.rs`, `taste.rs`: those who work there, and how they come to do the one thing and not the other; `loose.rs`: somebody has got down;
''')
out.append(m)
h=F('life/hands.rs')
if 'could_be_let_down' not in h.t:
    h.sub('''        match a {
            Aim::Person { id, dist, .. } if near(*dist) => {
                let q = self.soc.p(*id);
                let kin = self.get(*id).map_or(React::None, |l| l.react);
''','''        match a {
            // (whoever hangs in the scrap works: `mill::loose`)
            Aim::Person { id, dist, .. } if near(*dist) && self.could_be_let_down(*id) => {
                v.extend(if self.soc.p(*id).wakeful() { [Verb::Talk, Verb::Free] } else { [Verb::Free, Verb::SwitchOn] });
            }
            Aim::Person { id, dist, .. } if near(*dist) => {
                let q = self.soc.p(*id);
                let kin = self.get(*id).map_or(React::None, |l| l.react);
''')
    h.sub('''            Verb::Free => {
                self.soc.live.remove(&id);
''','''            Verb::Free if self.could_be_let_down(id) => match self.lets_down(id, PLAYER) {
                Ok(()) => Then::Say(format!("You undo the cuffs. {} is down.", self.soc.p(id).given)),
                Err(e) => Then::Say(e),
            },
            Verb::Free => {
                self.soc.live.remove(&id);
''')
out.append(h)
for f in out: open(f.p,'w',encoding='utf-8').write(f.t)
print('written',len(out))
