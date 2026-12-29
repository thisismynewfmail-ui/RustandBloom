R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next/b/rust/crates/bloom_godot/src/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
P='works_pages.rs'
sub(P,'''use bloom_core::life::mill::bargain::{Brought, Have, Shown, Way};
''','''use bloom_core::life::mill::bargain::{Brought, Have, Shown, Way};
use bloom_core::life::mill::belongings;
''')
sub(P,'''        "in_sight" => h.who != 0 && st.get(h.who).is_some(),
    }, true);
    d
}
''','''        "in_sight" => h.who != 0 && st.get(h.who).is_some(), "things" => &pockets(st, h.who),
    }, true);
    d
}
/// What somebody has with them, thing by thing.
fn pockets(st: &Stage, id: Id) -> PackedStringArray {
    st.soc.people.get(id as usize).filter(|_| id != 0).map_or(vec![], |q| belongings::all_they_have(q, 0)).iter().map(|h| GString::from(&h.it.said())).collect::<Vec<_>>().into()
}
''')
sub(P,'''        self.stage(|st| st.soc.card_of(lot_of(lot), no.max(0) as u32).map(|c| card(st, &c))).flatten().unwrap_or_default()
''','''        let l = lot_of(lot);
        self.stage(|st| st.soc.card_of(l, no.max(0) as u32).map(|c| {
            let mut d = card(st, &c);
            let things: VarArray = st.soc.what_became_of_it(l, c.found.lot).iter().map(|t| vdict! { "part" => t.0.as_str(), "where" => t.1.as_str() }.to_variant()).collect();
            d.set("things", &things);
            d
        })).flatten().unwrap_or_default()
''')
sub(P,'''    /// The form is signed. `o`: `who` or `slot`;''','''    /// What somebody has with them, thing by thing. For whoever tries out what becomes of that: with `n` over nought they have so many handfuls more first, such as people have with them.
    #[func]
    fn works_pockets(&self, id: i64, n: i64) -> PackedStringArray {
        self.stage(|st| {
            let id = id.max(0) as Id;
            if id == 0 || id as usize >= st.soc.people.len() { return PackedStringArray::new(); }
            if n > 0 {
                let mut v: Vec<Stack> = (0..n.min(6)).flat_map(|k| belongings::what_people_have((id as u64) << 8 | k as u64)).collect();
                let q = st.soc.p_mut(id);
                if q.hand.is_none() { q.hand = v.pop(); }
                q.coins += 14.0;
                for s in v { let _ = q.bag.add(s); }
            }
            pockets(st, id)
        })
        .unwrap_or_default()
    }
    /// The form is signed. `o`: `who` or `slot`;''')
