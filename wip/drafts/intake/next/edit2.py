B='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next/b/rust/crates/bloom_core/src/life/mill/'
def sub(f,a,b,n=1):
    s=open(B+f).read()
    if s.count(a)<1: print('NOT FOUND',f,a[:80]); return
    if s.count(a)>1 and n==1: print('MANY',f,s.count(a),a[:80]); return
    open(B+f,'w').write(s.replace(a,b))
sub('belongings.rs','const MISSING: u8 = 21;','pub(super) const MISSING: u8 = 21;')
sub('belongings.rs','''for x in v { if x.id == COIN { self.is_money(l, lot, &x); } else {''','''for x in v { if x.id == COIN { self.is_on_the_list(l, lot, &x, out::BOX); self.is_money(l, lot, &x); } else {''')
sub('routes.rs','''        m.works.taken(&g, tok);
''','''        m.works.taken(&g, tok);
        if let It::Ware(Ware::Goods(v)) = &t.c.it { for x in v { self.soc.is_on_the_list(l, t.c.docket.lot, x, super::belongings::MISSING); } }
''')
# ---- one's own hands
sub('touch.rs','''                let name = match w {
                    Ware::Goods(_) => given''','''                // (one thing is called what it is. A heap of them is somebody's)
                let one = if let Ware::Goods(v) = w { v.first().filter(|_| v.len() == 1) } else { None };
                let name = match w {
                    Ware::Goods(_) if one.is_some() => one.map_or(String::new(), |s| if s.n > 1 { s.said() } else { s.name() }),
                    Ware::Goods(_) => given''')
sub('touch.rs','''                let sub = match w { Ware::Goods(v) if !v.is_empty()''','''                let sub = match w { Ware::Goods(_) if one.is_some() => whose(c.lot), Ware::Goods(v) if !v.is_empty()''')
sub('touch.rs','''        let things = self.soc.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).is_some_and(|t| matches!(t.c.it, It::Ware(Ware::Goods(_))));
        let sub = self.of_the_works(l, tok).map(|t| t.sub);
        match self.into_the_hand(|st| st.takes_from_the_works(l, tok)) {
            Ok(_) if things => Then::Say(format!("It is in your bag now: {}.", sub.unwrap_or_default())),
''','''        let things = self.soc.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map_or(0, |t| if let It::Ware(Ware::Goods(v)) = &t.c.it { v.len() } else { 0 });
        let of = self.of_the_works(l, tok);
        match self.into_the_hand(|st| st.takes_from_the_works(l, tok)) {
            Ok(_) if things == 1 => Then::Say(of.map_or(String::new(), |t| format!("{}. It is in your bag now.", crate::life::handle::capital(&t.sub)))),
            Ok(_) if things > 1 => Then::Say(format!("It is in your bag now: {}.", of.map(|t| t.sub).unwrap_or_default())),
''')
sub('touch.rs','''    /// What would become of whatever is in one's hand if one let go of it there: what the key for it says. Err: why it will not do. Nothing, if nobody would think of it.
    pub fn would_go_there(&self, l: Place, at: There) -> Option<Result<&'static str, String>> {
        let x = *self.part_in_hand()?;
''','''    /// Whatever is in one's hand that is no piece of anybody.
    fn thing_in_hand(&self) -> Option<&Stack> {
        self.soc.p(PLAYER).bag.slots.get(self.you.slot)?.as_ref().filter(|s| s.lump.is_none() && !s.locked())
    }
    /// Is there anything in one's hand of which a works would know what to do with it?
    pub fn has_something_for_it(&self) -> bool {
        self.part_in_hand().is_some() || self.thing_in_hand().is_some()
    }
    /// Of all the ways there are there is one on which there lies what has been taken off people; and on that one may lay what one likes. It is looked at like all the rest.
    fn would_lie_there(&self, l: Place, at: There) -> Option<Result<&'static str, String>> {
        let There::On(t, s) = at else { return None };
        self.thing_in_hand()?;
        let (m, g) = (self.soc.works.mills.at(l)?, self.soc.works.mills.plans.get(&l)?);
        if g.ways.get(t as usize)?.id != TRAY { return None; }
        if !m.works.flow.room(g, t) || m.gap_near(g, t, um_of(g, m.house, t, s)).is_none() { return Some(Err("There is no room on it.".into())); }
        Some(Ok("Put it on the belt"))
    }
    /// And there it lies, without a number.
    fn lies_there_now(&mut self, l: Place, g: &Graph, at: There) -> Result<(), String> {
        let There::On(t, s) = at else { return Err("Not there.".into()) };
        let slot = self.you.slot;
        let x = self.thing_in_hand().cloned().ok_or("There is nothing in your hand.")?;
        let mut d = Docket { what: What::Ware, grams: (x.mass() * 1000.0).max(1.0) as u32, ..Docket::default() };
        d.goes = self.soc.is_bound_for(l, 0, &d, &x);
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        let Some(um) = m.gap_near(g, t, um_of(g, m.house, t, s)) else { return Err("There is no room on it.".into()) };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let tok = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Ware(Ware::Goods(vec![x])) });
        m.works.flow.put_at(tok, t, um);
        let pos = self.soc.where_on_the_line(key(l), tok).map_or(self.you.hand, |p| p.0);
        self.me().bag.slots[slot] = None;
        self.events.push(Event::Sound { name: "tick", at: pos, loud: 0.5 });
        Ok(())
    }

    /// What would become of whatever is in one's hand if one let go of it there: what the key for it says. Err: why it will not do. Nothing, if nobody would think of it.
    pub fn would_go_there(&self, l: Place, at: There) -> Option<Result<&'static str, String>> {
        let Some(x) = self.part_in_hand().copied() else { return self.would_lie_there(l, at) };
''')
sub('touch.rs','''        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        let (slot, x) =''','''        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        if self.part_in_hand().is_none() { return self.lies_there_now(l, &g, at); }
        let (slot, x) =''')
sub('touch.rs','use bloom_mill::works::{Docket, Letter, What};','use bloom_mill::works::{Docket, Letter, What, TRAY};')
# ---- what one can ask
sub('ask.rs','''    // ---- to somebody for whom there is a word
    Word(Id),
}''','''    // ---- to somebody for whom there is a word
    Word(Id),
    /// what has become of what they had with them? To him who has had it before him, and over the counter
    Things(Id),
}''')
sub('ask.rs','use super::words::{AFTER, CREW, HANGING, OWNERS};','use super::words::{AFTER, CREW, HANGING, OWNERS, SORTED};')
sub('ask.rs','''    /// What the player may do to somebody who hangs there''','''    /// Is that he who sits at the end of the belt behind the Intake, and says what a thing is worth?
    fn sits_at_the_belt(&self, id: Id) -> Option<Place> {
        self.works.mills.all.iter().find_map(|(l, m)| { let s = self.works.mills.plans.get(l)?.find("broker")?; m.built.iter().any(|b| b.0 == s && b.2 == id).then_some(*l) })
    }
    /// What has become of what somebody had with them, as one says it: "The locket: in the Store. The letter: ..". Their number as well.
    fn says_where_it_is(&self, l: Place, w: Id) -> Option<(u32, String)> {
        let no = self.works.mills.at(l)?.page_of(w)?.no;
        Some((no, self.what_became_of_it(l, no).iter().take(5).map(|(a, b)| format!("{}: {b}.", crate::life::handle::capital(a))).collect::<Vec<_>>().join(" ")))
    }
    /// What the player may do to somebody who hangs there''')
sub('ask.rs','''        if let Some((l, intake)) = s.keeps_a_counter(id) {
''','''        // ---- whoever has had all of it before him behind the Intake
        let had = |l: Place, w: Id| s.works.mills.at(l).and_then(|m| m.page_of(w)).is_some_and(|t| !t.goods.is_empty());
        if let Some(l) = s.sits_at_the_belt(id) {
            for w in s.whom_one_asks_after(l).into_iter().filter(|w| had(l, *w)) { add(Say::Things(w), format!("What has become of {}'s things?", s.p(w).given)); }
            return v;
        }
        if let Some((l, intake)) = s.keeps_a_counter(id) {
''')
sub('ask.rs','''                if let Some(c) = f.costs { add(Say::Back(w)''','''                if had(l, w) { add(Say::Things(w), format!("What has become of {} things?", pronouns(s.p(w))[2])); }
                if let Some(c) = f.costs { add(Say::Back(w)''')
sub('ask.rs','''            // ---- and whoever ought to know
            Say::Word(from) => {''','''            Say::Things(w) => {
                let l = s.sits_at_the_belt(id).or_else(|| s.keeps_a_counter(id).map(|x| x.0))?;
                let (no, v) = s.says_where_it_is(l, w)?;
                let k = k0.clone().with("name", given(s, w)).with("no", no.to_string());
                feel(s, 0.01, 0.02);
                if s.sits_at_the_belt(id).is_none() { return Some(if v.is_empty() { format!("Lot {no}. There was nothing.") } else { format!("Lot {no}. {v}") }); }
                pick(&[SORTED], Voice::Head, if v.is_empty() { "no things" } else { "things" }, Temper::Any, &k.with("things", v), &|_| false, r)?
            }
            // ---- and whoever ought to know
            Say::Word(from) => {''')
# ---- on the counter
sub('bargain.rs','''            let note = note.or(self.is_short_of(l, pays));
''','''            let note = note.or(self.is_short_of(l, pays)).or_else(|| super::belongings::goes_as_well(q));
''')
s=open(B+'belongings.rs').read()
a='''/// How much each of the four would find on somebody: so many things.
'''
if s.count(a)==1:
    s=s.replace(a,'''/// What is said to whoever brings somebody who has something with them: that it does not come back out of there.
pub fn goes_as_well(q: &Person) -> Option<String> {
    if !bloom_mill::plan::row_stands() { return None; }
    let v = all_they_have(q, 0);
    let mut n: Vec<String> = v.iter().take(4).map(|h| h.it.said()).collect();
    if v.len() > 4 { n.push(format!("{} things more", v.len() - 4)); }
    (!v.is_empty()).then(|| format!("{} has {} with them. All of that is taken off them behind the wall.", q.given, super::talk::listed(&n.iter().map(|x| x.as_str()).collect::<Vec<_>>())))
}
'''+a)
    open(B+'belongings.rs','w').write(s)
else: print('pockets not found')
