"""What is said about there being two of somebody, where the rest of what they say is; and the box with a voice in it."""
import sys
root=sys.argv[1]
done=[];bad=[]
def put(f,a,b,once=None):
    p=f'{root}/{f}'
    s=open(p).read()
    mark=once or b
    if mark in s: return
    if s.count(a)!=1:
        bad.append((f,s.count(a),a[:90])); return
    open(p,'w').write(s.replace(a,b)); done.append(f)
# ---- life/clockwork.rs
put('life/clockwork.rs','''    /// to one that has done something for them; and to one that they have done something to
    Owing, Amends,
}''','''    /// to one that has done something for them; and to one that they have done something to
    Owing, Amends,
    /// there are two of it (`double`); and what people say to one of two
    Twin, Which,
}''','    Twin, Which,\n}')
put('life/clockwork.rs','Cog::Seller | Cog::Selling | Cog::Owing | Cog::Amends)\n    }','Cog::Seller | Cog::Selling | Cog::Owing | Cog::Amends | Cog::Which)\n    }')
put('life/clockwork.rs','| Cog::Astride | Cog::Aside | Cog::Kindred | Cog::Ticket)','| Cog::Astride | Cog::Aside | Cog::Kindred | Cog::Ticket | Cog::Twin)')
put('life/clockwork.rs','''        Cog::Spies => m.lacking(),
        _ => true,
    };''','''        Cog::Spies => m.lacking(),
        Cog::Twin => m.d.twin().is_some(),
        _ => true,
    };''','Cog::Twin => m.d.twin().is_some(),')
put('life/clockwork.rs','''        Cog::Abroad | Cog::Yard | Cog::Door | Cog::Spies => Cog::Small,''','''        Cog::Abroad | Cog::Yard | Cog::Door | Cog::Spies | Cog::Twin => Cog::Small,''')
put('life/clockwork.rs','''                Cog::Order | Cog::Civil | Cog::Child | Cog::Eyed if q.it.is_none() => Cog::Of,''','''                Cog::Order | Cog::Civil | Cog::Child | Cog::Eyed | Cog::Which if q.it.is_none() => Cog::Of,''')
put('life/clockwork.rs','''    /// Are they still small?
    pub fn small(&self) -> bool {''','''    /// What one says to one of two whom one has known as one.
    pub fn to_one_of_two(&self) -> cogs::Lines {
        super::twins::to_one_of_two(super::double::to_one_of_two(self.s, self.me.id, self.b))
    }
    /// Are they still small?
    pub fn small(&self) -> bool {''','fn to_one_of_two(&self)')
put('life/clockwork.rs','''    // ---- the parts
    for seat in &Seat::ALL[1..] {''','''    // ---- there are two of it. To the other one there is nothing to be asked, and to anybody else there is not much to be said of anything besides, for a week or two
    if let Some(t) = d.twin() {
        let two = s.twins_of(a);
        let days = ((s.clock.t - t.when) / DAY) as f32;
        add(if two.contains(&b) { 6.0 } else if two.is_empty() { 0.0 } else { (0.2 + 1.8 * (-days / 20.0).exp()) * talk }, Cog::Twin, None);
    }
    // ---- the parts
    for seat in &Seat::ALL[1..] {''','let two = s.twins_of(a);')
put('life/clockwork.rs','''    if let Some(d) = &y.droid {
        if age < 13.0 {''','''    if let Some(d) = &y.droid {
        // (there are two of that one, and they know it)
        if let Some(t) = d.twin().filter(|t| t.kind != super::double::Kind::Moved) {
            let two = s.twins_of(b);
            let met = |i: Id| x.tie(i).is_some_and(|t| t.known > 0.05);
            let told = x.memory.iter().any(|m| m.act == Deed::Copied && (m.to == b || two.contains(&m.to)));
            let days = ((s.clock.t - t.when) / DAY) as f32;
            if !two.is_empty() && (told || met(b) && two.iter().any(|i| met(*i))) {
                add((0.3 + 2.4 * (-days / 12.0).exp()) * if age < 13.0 { 2.0 } else { 1.0 }, Cog::Which);
            }
        }
        if age < 13.0 {''','let two = s.twins_of(b);')
put('life/clockwork.rs','''        Cog::Envy => Act::CrossArms,
''','''        Cog::Envy => Act::CrossArms,
        Cog::Twin | Cog::Which => Act::None,
''','Cog::Twin | Cog::Which => Act::None')
# ---- life/cogs.rs
put('life/cogs.rs','''        Cog::Owing | Cog::Amends | Cog::Order | Cog::Civil | Cog::Eyed | Cog::Of | Cog::OfOurs | Cog::Envy | Cog::Pity | Cog::Child | Cog::Seller | Cog::Selling | Cog::Head => {}''','''        // ------------------------------------------------------------- there are two of it (`twins`, `double`)
        Cog::Twin => {
            let two = m.d.twin();
            let to_it = two.is_some() && m.s.twins_of(m.me.id).contains(&m.b);
            v.class(m, if two.is_some_and(|t| !t.knows) { twins::MOVED } else if to_it { twins::BESIDE } else { twins::TWICE });
            v.so(to_it && two.is_some_and(|t| t.gap), m, twins::GAP);
        }
        Cog::Which | Cog::Owing | Cog::Amends | Cog::Order | Cog::Civil | Cog::Eyed | Cog::Of | Cog::OfOurs | Cog::Envy | Cog::Pity | Cog::Child | Cog::Seller | Cog::Selling | Cog::Head => {}''','Cog::Which | Cog::Owing')
put('life/cogs.rs','''use super::society::Society;
use crate::civ::style::*;''','''use super::society::Society;
use super::twins;
use crate::civ::style::*;''','use super::twins;')
put('life/cogs.rs','''        Cog::Amends => v.any(&["I've not been good to you.''','''        // there are two of them, and one has said good morning to the other
        Cog::Which => v.any(q.to_one_of_two()),
        Cog::Amends => v.any(&["I've not been good to you.''','Cog::Which => v.any(')
# ---- llm/clockwork.rs
put('llm/clockwork.rs','''    // ---- and what it has noticed about them, and about whoever was there before it. (Nobody has asked)
''','''    // ---- there are two of it: that comes before anything else that it could think of itself
    if let Some(t) = crate::life::double::as_it_knows(s, id) {
        o.say(0, format!("\\n{t}"));
    }
    // ---- and what it has noticed about them, and about whoever was there before it. (Nobody has asked)
''','crate::life::double::as_it_knows')
# ---- life/item.rs, world/things.rs, life/handle.rs
put('life/item.rs','''    DROID_LEG "android leg" Part, 1 40.0 8.0 (0xD8D4CC 0x3A3E48);
}''','''    DROID_LEG "android leg" Part, 1 40.0 8.0 (0xD8D4CC 0x3A3E48);
    // nine sentences of somebody's, and nobody (`life::double`)
    VOICE_BOX "voice box" Material, 1 12.0 0.6 (0x2E2A28 0xC89A48);
}''','VOICE_BOX "voice box"')
put('world/things.rs','''        DROID_HEAD => {
''','''        VOICE_BOX => {
            // the size of a fist: black tin, a brass grille with a reed behind it, and the end of a neck, that it would have been fitted to
            m.t(0.0, 0.0, 0.0, 5.6, 1.0, 5.0, "steel_dark", W);
            m.t(0.0, 1.0, 0.0, 5.0, 4.2, 4.4, "steel_dark", a);
            m.t(0.0, 5.2, 0.0, 3.6, 0.6, 3.0, "steel_dark", W);
            m.drum(0.0, 5.6, 0.0, 1.8, 1.2, "brass", "brass", W);
            for k in 0..5 {
                m.t(0.0, 1.6 + 0.7 * k as f32, -2.35, 3.4 - 0.3 * (k as f32 - 2.0).abs(), 0.36, 0.5, "brass", b);
            }
            m.t(1.9, 1.4, -2.3, 0.6, 0.6, 0.4, "glow_amber", W);
        }
        DROID_HEAD => {
''','        VOICE_BOX => {')
put('life/handle.rs','''        let s = self.soc.p(PLAYER).bag.slots.get(slot)?.clone()?;
        let food = matches!(s.def().kind, What::Food { .. });
        if !food && s.def().kind != What::Goods {''','''        let s = self.soc.p(PLAYER).bag.slots.get(slot)?.clone()?;
        if s.id == VOICE_BOX {
            return Some(self.says_its_piece(&s));
        }
        let food = matches!(s.def().kind, What::Food { .. });
        if !food && s.def().kind != What::Goods {''','self.says_its_piece(&s)')
print('changed:',sorted(set(done)))
print('NOT:' if bad else 'all in place',*bad,sep='\n  ')
