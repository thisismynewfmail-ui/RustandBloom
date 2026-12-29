R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
def edit(p, subs):
    s=open(R+p).read()
    for a,b in subs:
        assert s.count(a)==1, (p, s.count(a), a[:110])
        s=s.replace(a,b,1)
    open(R+p,'w').write(s)
edit('rust/crates/bloom_mill/src/ride.rs', [('''    /// How something stands that goes along a way: at which place, and which way it looks, upright. `came` is the way it was on before''','''    /// Which way something lies that lies on a belt or slides down a chute there: its two ends are on it, so far apart, and so it is turned little by little where the way turns.
    pub fn lies(&self, t: Tr, s: f32) -> Vec3 {
        const HALF: f32 = 0.24;
        let w = self.way(t);
        let (a, b) = ((s - HALF).max(0.0), (s + HALF).min(w.long()));
        let d = w.at(b).0 - w.at(a).0;
        if d.length_squared() > 1e-4 { d.normalize() } else { w.at(s).1 }
    }
    /// How something stands that goes along a way: at which place, and which way it looks, upright. `came` is the way it was on before''')])
edit('rust/crates/bloom_godot/src/works_ways.rs', [('''Mount::Bed | Mount::Slide | Mount::Cage => { let d = w.at(s).1; let x''','''Mount::Bed | Mount::Slide | Mount::Cage => { let d = net.lies(tr, s); let x''')])
# the tool: what is not drawn is not anywhere
edit('rust/crates/bloom_godot/src/works_hand.rs', [('''            None => self.goods().at(h.key(p.tok)).or_else(|| ways.spot(h, p.tok)),
''','''            // (a limb or a block of which nothing is to be seen is not drawn at all, unless it is one of many)
            None => self.goods().at(h.key(p.tok)).or_else(|| ways.spot(h, p.tok, matches!(p.is, Seen::Part(_) | Seen::Block(_)))),
'''),('''("kept", "hopper") => 12.0,''','''("kept", "hopper") => 12.0, ("on", "vault.store" | "parts.wash") => 7.5,''')])
edit('rust/crates/bloom_godot/src/works_ways.rs', [('''    pub(crate) fn spot(&self, h: &Here, tok: Tok) -> Option<Vec3> {
        self.all.get(&tok).filter(|r| r.beat == self.beat).map(|r| h.room.transform_point3(r.at.translation.into()))
''','''    pub(crate) fn spot(&self, h: &Here, tok: Tok, thing: bool) -> Option<Vec3> {
        self.all.get(&tok).filter(|r| r.beat == self.beat && (!thing || r.among)).map(|r| h.room.transform_point3(r.at.translation.into()))
''')])
