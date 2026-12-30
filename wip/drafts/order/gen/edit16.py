import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='rust/crates/bloom_core/src/life/mill/'
s=open(R+W+'great_house.rs').read()
i=s.index('impl Society {')
new='''impl Society {
    /// For whoever tries things out, as long as no town has one of its own: from now on the works on that lot is one of the great ones, with everybody who goes about in it. No wall of it is drawn for that; it is only what goes on in there.
    pub fn is_a_great_one(&mut self, l: Place, house: u8) {
        let q = &mut self.works.mills;
        q.fitted = true;
        q.all.retain(|m| m.0 != l);
        q.plans.remove(&l);
        q.going.retain(|k, _| k.0 != l);
        self.is_built(l, house);
        self.is_full_of_people(l);
    }
'''
if 'fn is_a_great_one' not in s:
    s=s[:i]+new+s[i+len('impl Society {\n'):]
    open(R+W+'great_house.rs','w').write(s)
edit(W+'ordered.rs',[
 ("""fn a_great_one(s: &mut Society, l: Place, house: u8) {
    s.works.mills.fitted = true;
    s.works.mills.all.retain(|m| m.0 != l);
    s.works.mills.plans.remove(&l);
    s.works.mills.going.retain(|k, _| k.0 != l);
    s.is_built(l, house);
    s.works.mills.watched = Some(l);
    s.is_full_of_people(l);
}
""","""fn a_great_one(s: &mut Society, l: Place, house: u8) {
    s.works.mills.watched = Some(l);
    s.is_a_great_one(l, house);
}
"""),
])
edit('rust/crates/bloom_godot/src/works_pages.rs',[
 ("""    // ------------------------------------------------------------- Pickup
""","""    /// For trying things out, as long as no town has one of its own: the works on that lot is one of the two great ones from now on (2 or 3), with everybody who goes about in it. No wall of it is drawn.
    #[func]
    fn works_becomes(&self, lot: Vector2i, house: i64) -> bool {
        self.stage(|st| st.soc.is_a_great_one(lot_of(lot), house.clamp(2, 3) as u8)).is_some()
    }

    // ------------------------------------------------------------- Pickup
"""),
])
print('ok')
