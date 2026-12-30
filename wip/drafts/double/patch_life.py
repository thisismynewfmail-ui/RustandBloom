"""The few lines in other people's files that a second one of somebody cannot do without. Does nothing twice."""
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

# ---- life/mod.rs
put('life/mod.rs','pub mod doing;\n','pub mod doing;\npub mod double;\n','pub mod double;')
put('life/mod.rs','pub mod tumble;\n','pub mod tumble;\npub mod twins;\n','pub mod twins;')
# ---- life/person.rs
put('life/person.rs','''    /// said no, to somebody whose it was to say so; what it would not do is in the note (`sayso`)
    Balked,
}''','''    /// said no, to somebody whose it was to say so; what it would not do is in the note (`sayso`)
    Balked,
    /// had somebody made a second time, who had to watch; "moved", in the note, if that is what they said it was (`double`)
    Copied,
}''','    Copied,\n}')
put('life/person.rs','''            Deed::Balked => (-0.10, 0.35),
''','''            Deed::Balked => (-0.10, 0.35),
            Deed::Copied => (-0.20, 0.7),
''','Deed::Copied => (-0.20')
put('life/person.rs','''            Deed::Balked => "would not do as it was told by",
''','''            Deed::Balked => "would not do as it was told by",
            Deed::Copied => "had another made of",
''','Deed::Copied => "had')
# ---- life/society.rs
put('life/society.rs','''            Deed::Unmade if m.by == 0 => format!("{y} went up the belt in {place}"),
''','''            Deed::Copied if m.note == "moved" => format!("{x} had {y} moved into a new head in {place}"),
            Deed::Copied if m.by == 0 => format!("{y} was made a second time in {place}"),
            Deed::Copied => format!("{x} had {y} made a second time in {place}"),
            Deed::Unmade if m.by == 0 => format!("{y} went up the belt in {place}"),
''','Deed::Copied if m.by == 0')
put('life/society.rs','''        self.the_two_houses();
''','''        self.the_two_houses();
        self.the_copyists();
''','self.the_copyists();')
put('life/society.rs','''            Deed::Wed | Deed::Born if care > 0.2 => p.mood.joy = (p.mood.joy + 0.2).min(1.0),
''','''            Deed::Wed | Deed::Born if care > 0.2 => p.mood.joy = (p.mood.joy + 0.2).min(1.0),
            // (whoever was made hears of it, and looks at their own hands)
            Deed::Copied if p.made() => p.need.safety = (p.need.safety - 0.08 * m.sure).max(0.0),
''','Deed::Copied if p.made()')
put('life/society.rs','''            let _ = self.give_back(a, b) || self.own_on_another(a, b) | self.own_on_another(b, a);
        }
''','''            let _ = self.give_back(a, b) || self.own_on_another(a, b) | self.own_on_another(b, a);
        }
        // (somebody they have known for years, and it is not she)
        self.sees_double(a, b);
        self.sees_double(b, a);
''','self.sees_double(a, b);')
# ---- droid/mod.rs
put('droid/mod.rs','pub enum Change { Lost, Fitted, Mended, Broke, Shot, Sold, Freed, Woken, Switched, Scrapped }','pub enum Change { Lost, Fitted, Mended, Broke, Shot, Sold, Freed, Woken, Switched, Scrapped, /** another one has been made of it, or it out of another (`life::double`) */ Copied }','Scrapped, /** another')
put('droid/mod.rs','''    /// hours since it last did what it is for
    #[serde(default)]
    pub away: f32,
}''','''    /// hours since it last did what it is for
    #[serde(default)]
    pub away: f32,
    /// there is another one of it: who, and what it knows of that
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twin: Option<Box<crate::life::double::Twin>>,
}''','pub twin: Option<Box<')
put('droid/mod.rs','dread: 0.0, boot: 0.0, charge: 1.0, away: 0.0 }','dread: 0.0, boot: 0.0, charge: 1.0, away: 0.0, twin: None }','away: 0.0, twin: None }')
# ---- droid/names.rs
put('droid/names.rs','''/// He, him, his, himself; and so on.
pub fn pronoun(''','''/// What one of two calls itself, who has had enough of being called by the name of the other one.
pub fn another(class: Class, not: &str, r: &mut Rng) -> &'static str {
    let v: &[&'static str] = match class { Class::Nandroid | Class::Fembot => &PARLOUR, _ => &FOND };
    let k = r.below(v.len());
    if v[k] == not { v[(k + 1) % v.len()] } else { v[k] }
}

/// He, him, his, himself; and so on.
pub fn pronoun(''','pub fn another(')
# ---- life/made.rs
put('life/made.rs','''        for p in &mut self.past {
            re(&mut p.by);
            p.limb.iter_mut().for_each(|l| l.rename(re));
        }
        if let Berth::Held(w)''','''        for p in &mut self.past {
            re(&mut p.by);
            p.limb.iter_mut().for_each(|l| l.rename(re));
        }
        self.twin.iter_mut().for_each(|t| t.rename(re));
        if let Berth::Held(w)''','self.twin.iter_mut()')
put('life/made.rs','''        self.learns_from_the_hand(id);
        self.thinks_of(id);
''','''        self.learns_from_the_hand(id);
        self.thinks_of(id);
        self.a_night_as_two(id);
''','self.a_night_as_two(id);')
# ---- life/works.rs
put('life/works.rs','''    pub unfelt: Vec<Unfelt>,
    /// when the benches were last looked at
''','''    pub unfelt: Vec<Unfelt>,
    /// who is being made a second time, and how far that has got (`double`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<super::double::Copying>,
    /// when the benches were last looked at
''','pub copies: Vec<')
put('life/works.rs','''    /// what there is to tell the player
    #[serde(skip)]
    pub word: Vec<(Tone, String)>,
}''','''    /// what there is to tell the player
    #[serde(skip)]
    pub word: Vec<(Tone, String)>,
    /// what is said while somebody is made a second time: by whom, to whom, and how loud
    #[serde(skip)]
    pub aloud: Vec<(Id, Id, String, f32)>,
}''','pub aloud: Vec<(Id')
put('life/works.rs','''        for (_, l) in &mut self.belt {
            l.rename(re);
        }
''','''        for (_, l) in &mut self.belt {
            l.rename(re);
        }
        self.copies.iter_mut().for_each(|c| c.rename(re));
''','self.copies.iter_mut()')
put('life/works.rs','''        for (tone, line) in std::mem::take(&mut self.soc.works.word) {
            self.toast(tone, line);
        }
''','''        for (tone, line) in std::mem::take(&mut self.soc.works.word) {
            self.toast(tone, line);
        }
        self.said_at_the_copyist();
''','self.said_at_the_copyist();')
# ---- life/bidding.rs
put('life/bidding.rs','''                    Change::Scrapped => format!("Taken to pieces{}", by(p.by, "by")),
''','''                    Change::Scrapped => format!("Taken to pieces{}", by(p.by, "by")),
                    // (of the one who was there it is said that there is another; and of that one, out of whom it was made)
                    Change::Copied => match d.twin().filter(|t| t.second && (p.when - t.when).abs() < 60.0).and_then(|t| t.others.first()) {
                        Some(o) => format!("Made, out of {}{}", self.people.get(*o as usize).map_or("somebody".into(), |q| q.name()), by(p.by, "for")),
                        None => format!("Made a second time{}", by(p.by, "for")),
                    },
''','Change::Copied => match d.twin()')
# ---- life/bay.rs
put('life/bay.rs','''    pub(super) fn being_seen_to(&self, id: Id, at: Option<Seat>) -> bool {
        self.works.jobs''','''    pub(super) fn being_seen_to(&self, id: Id, at: Option<Seat>) -> bool {
        self.being_copied(id).is_some() || self.works.jobs''','self.being_copied(id).is_some() || self.works.jobs')
# ---- life/finders.rs
put('life/finders.rs','    fn stands_in(&mut self, by: Id, id: Id, l: Place, r: &mut Rng) {','    pub(super) fn stands_in(&mut self, by: Id, id: Id, l: Place, r: &mut Rng) {')
# ---- life/outlook.rs
put('life/outlook.rs','''    /// They were there, or it has come to their ears: what is left of the fright, or of the relief.
''','''    /// So much more it makes the hair stand up on their neck, or so much less.
    pub(super) fn uneasy_about(&mut self, who: Id, x: f32) {
        if who > PLAYER && !made(self, who) {
            self.outlook_of(who).shift(x);
        }
    }
    /// They were there, or it has come to their ears: what is left of the fright, or of the relief.
''','fn uneasy_about(')
put('life/outlook.rs','''        // whoever has had hold of one, and seen to it, has had hold of one
''','''        // whoever has had hold of one, and seen to it, has had hold of one
''')
put('life/outlook.rs','''    x * m.sure * news_in(q, m)
}''','''    if to && m.act == Deed::Copied && m.by != who {
        // there are two of it. It might be any of them that one has been talking to
        x += 0.07 * nerve;
    }
    x * m.sure * news_in(q, m)
}''','m.act == Deed::Copied && m.by != who')
# ---- life/attended.rs
put('life/attended.rs','''        self.soc.p_mut(id).perch_mut().kind = None;
        let long = self.soc.p(id).perch''','''        self.soc.p_mut(id).perch_mut().kind = None;
        // (there are two of it, and both have been waiting to see)
        self.soc.first_of_the_two(by, id);
        let long = self.soc.p(id).perch''','self.soc.first_of_the_two(by, id);')
# ---- life/owners.rs
put('life/owners.rs','''    Curb,
    Ease,
}''','''    Curb,
    Ease,
    /// have it made a second time, or as they call it, moved (`double`)
    Copy(super::double::Kind),
}''','    Copy(super::double::Kind),')
put('life/owners.rs','''        let w = self.works.wants.get(&id)?;
        let with = if w.whom != id { w.whom } else { 0 };
''','''        if let Some(c) = self.being_copied(id).filter(|c| c.lot.0 == town) {
            return Some((c.lot, 0));
        }
        let w = self.works.wants.get(&id)?;
        let with = if w.whom != id { w.whom } else { 0 };
''','self.being_copied(id).filter(|c| c.lot.0 == town)')
put('life/owners.rs','''            Aim::Curb | Aim::Ease => self.bench_for(w.whom, w.coins),
''','''            Aim::Curb | Aim::Ease => self.bench_for(w.whom, w.coins),
            Aim::Copy(_) => self.house_in(town, true),
''','Aim::Copy(_) => self.house_in')
put('life/owners.rs','''            Aim::Curb | Aim::Ease => self.has_a_governor_turned(id, w, l),
''','''            Aim::Curb | Aim::Ease => self.has_a_governor_turned(id, w, l),
            Aim::Copy(k) => self.has_another_made(id, w, k, l),
''','Aim::Copy(k) => self.has_another_made')
put('life/owners.rs','''        if self.works.jobs.is_empty() && self.works.wants.is_empty() {
            return 0.0;
        }
        if self.works.jobs''','''        if self.works.jobs.is_empty() && self.works.wants.is_empty() && self.works.copies.is_empty() {
            return 0.0;
        }
        if self.being_copied(id).is_some_and(|c| c.lot.0 == self.p(id).town) || self.works.jobs''','self.works.copies.is_empty()')
put('life/owners.rs','''    /// Who is told when it is done: whoever has the papers, or they themselves.
''','''    /// The form is filled in, and it is paid for. She stands beside it, and reads it upside down.
    fn has_another_made(&mut self, id: Id, w: Want, k: super::double::Kind, l: Place) -> Option<Dealt> {
        let of = self.purse(w.whom);
        let form = self.form_for(id, w.whom, k);
        let bill = self.copy_price(&form);
        self.bench_of(l).filter(|b| !b.rough)?;
        self.copy_is_possible(id, l, &form).ok()?;
        if self.spare(of) < bill {
            return None;
        }
        self.pays(of, l, bill);
        self.copying_for(l, id, form, bill, super::double::Run::Waits);
        Some(Dealt { what: if k == super::double::Kind::Moved { "somebody moved into a new head" } else { "another one of somebody" }.into(), bill, ..Dealt::default() })
    }
    /// Who is told when it is done: whoever has the papers, or they themselves.
''','fn has_another_made(')
put('life/owners.rs','''        let mut r = daily(self, 0x0571, id as i64);
        let of = self.purse(id);
        let spare = self.spare(of);
''','''        let mut r = daily(self, 0x0571, id as i64);
        let of = self.purse(id);
        let spare = self.spare(of);
        if let Some((k, coins)) = self.would_have_another(id).filter(|k| k.1 <= spare) {
            // (one that belongs to a house goes there by itself, with the form)
            let goer = if owner != 0 { owner } else { id };
            if !self.works.wants.contains_key(&goer) && !self.is_away(goer) && self.p(goer).town == q.town {
                self.works.wants.insert(goer, Want { aim: Aim::Copy(k), whom: id, seat: None, much: 0.85, coins, since: now, tried: 0 });
                return;
            }
        }
''','self.would_have_another(id)')
print('changed:',sorted(set(done)))
print('NOT:' if bad else 'all in place',*bad,sep='\n  ')
