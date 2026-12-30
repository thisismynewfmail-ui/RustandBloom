import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
p=R+'bloom_core/src/life/mill/roads.rs'; s=open(p).read()
a='''        if d.what != What::Work { return; }
        let Some(o) = m.orders.iter().find(|o| o.no == d.order && d.order != 0) else { return };
'''
if s.count(a)==1:
    s=s.replace(a,'''        if d.what != What::Work { return; }
        // (whatever is spun or struck there for the first time rings with the notes that are hers)
        if let Some(of) = self.table(l, d.lot_token(m)).map(|w| w.of).filter(|i| *i != 0) { j.tune = crate::sound::great::tunes::eight(of as u64); }
        let Some(o) = m.orders.iter().find(|o| o.no == d.order && d.order != 0) else { return };
''')
print('x')
