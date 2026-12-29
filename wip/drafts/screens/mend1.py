import sys
base=sys.argv[1]
def edit(p, reps):
    p=base+'/'+p
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a)
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('rust/crates/bloom_core/src/life/mill/bargain.rs',[
('''    fn comes_along(&mut self, id: Id) {
''','''    pub(super) fn comes_along(&mut self, id: Id) {
'''),
('''            let pays = d.all().map(|(_, x)| self.soc.gives_for(l, &Lump::from(Limb { soul: 0, ..*x }))).sum::<f32>() * price;
            v.push(Have { what: Brought::Who(id), name: q.given.clone(), state: super::desk::what_is_left(d), kg: d.mass(), pays: pays.min(self.soc.till(l)), who: id, on: q.wakeful(), lump: None, note, why });
''','''            let pays = d.all().map(|(_, x)| self.soc.gives_for(l, &Lump::from(Limb { soul: 0, ..*x }))).sum::<f32>() * price;
            let note = note.or(self.is_short_of(l, pays));
            v.push(Have { what: Brought::Who(id), name: q.given.clone(), state: super::desk::what_is_left(d), kg: d.mass(), pays: pays.min(self.soc.till(l)), who: id, on: q.wakeful(), lump: None, note, why });
'''),
('''                let note = (s.owner != 0 && s.owner != PLAYER).then(|| "It has somebody else's number on it.".to_string());
''','''                let note = (s.owner != 0 && s.owner != PLAYER).then(|| "It has somebody else's number on it.".to_string()).or(self.is_short_of(l, self.soc.gives_for(l, x)));
'''),
('''    /// Those in the window of the works that makes them, in the same town: whom one could have for an old one. The cheapest first.
''','''    /// What is said when there is not as much in the till as would have to come out of it.
    fn is_short_of(&self, l: Place, pays: f32) -> Option<String> {
        (self.soc.till(l) + 0.5 < pays).then(|| if self.soc.till(l) < 1.0 { "It would come to more. There is nothing in the till today.".to_string() } else { "It would come to more. That is all there is in the till today.".into() })
    }
    /// Those in the window of the works that makes them, in the same town: whom one could have for an old one. The cheapest first.
'''),
])
edit('rust/crates/bloom_core/src/life/mill/wall.rs',[
('''        let shelf = self.soc.works.mills.at(l).is_some_and(|m| m.token_of(who).is_none());
        self.soc.fetches_back(PLAYER, l, who).map_err(|f| format!("{}: {}.", f.name, f.state))?;
        // (whoever stands on a shelf upstairs is lifted off it, there and then)
        Ok(if shelf { format!("{name} is handed to you over the counter.") } else { format!("A bell rings, a long way down. {name} comes up over the scales when the Line has brought {} round.", super::desk::pronouns(self.soc.p(who))[1]) })
''','''        let shelf = self.soc.works.mills.at(l).is_some_and(|m| m.token_of(who).is_none());
        self.soc.fetches_back(PLAYER, l, who).map_err(|f| format!("{}: {}.", f.name, f.state))?;
        // (whoever stands on a shelf upstairs, or in the hall yet, is handed over there and then: if one is up there as well)
        let them = super::desk::pronouns(self.soc.p(who))[1];
        if !shelf { return Ok(format!("A bell rings, a long way down. {name} comes up over the scales when the Line has brought {them} round.")); }
        if (self.you.pos.y - self.soc.entry(l)[1]).abs() < 3.0 { self.comes_along(who); return Ok(format!("{name} is handed to you over the counter.")); }
        self.soc.p_mut(who).follows = PLAYER;
        Ok(format!("{name} is upstairs yet, before the scales, and has been told to wait there for you."))
'''),
])
edit('rust/crates/bloom_core/src/life/mill/wall.rs',[
('''        let letter = if d.letter != Letter::None { d.letter } else { t.steps.iter().rev().find_map(|s| if let super::Step::Sorted(l) = s.1 { Some(l) } else { None }).unwrap_or_default() };
''','''        // (whoever has not been called yet has the letter that whoever signed has had written down)
        let given = || m.gate.iter().find(|a| a.who == t.who).map_or(Letter::None, |a| a.letter);
        let letter = if d.letter != Letter::None { d.letter } else { t.steps.iter().rev().find_map(|s| if let super::Step::Sorted(l) = s.1 { Some(l) } else { None }).unwrap_or_else(given) };
'''),
])
edit('rust/crates/bloom_core/src/life/handle.rs',[
('''            if q.kind == p::WORKS_DESK { v.clear(); }
            v.insert(0, w);
''','''            if q.kind == p::WORKS_DESK { v.clear(); }
            // (and nothing is on two keys at once)
            v.retain(|x| *x != w);
            v.insert(0, w);
'''),
])
edit('rust/crates/bloom_core/src/life/mill/bargain.rs',[
('''        Ok(format!("{} is wrapped up for you.", capital(&the(&s.stall.name))))
''','''        Ok(format!("Wrapped up for you: {}.", the(&s.stall.name)))
'''),
])
