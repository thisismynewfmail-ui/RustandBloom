import re,sys
B='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next/b/rust/crates/bloom_core/src/life/mill/'
def sub(f,a,b,n=1):
    s=open(B+f).read()
    if s.count(a)<1: print('NOT FOUND',f,a[:80]); return
    if s.count(a)>1 and n==1: print('MANY',f,s.count(a),a[:80]); return
    open(B+f,'w').write(s.replace(a,b))
# ---- the ledger: what they had with them, thing by thing
sub('mod.rs','''    /// how much money they had with them: it is in the till
    pub had: f32,
''','''    /// how much money they had with them: it is in the till
    pub had: f32,
    /// what they had with them, thing by thing, as it was taken off them; and by which of his ways out the fifth of the row has sent each (`bloom_mill::works::out`; nought: it is on its way still, or has gone up into the Store)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<(String, u8)>,
''')
# ---- belongings
sub('belongings.rs','''/// The longest thing that lies on that belt, and how broad the longest may be, metres. (Somebody has had a wardrobe in their bag, and it was sent for.)
''','''/// So many things of anybody's are written down one by one.
const LISTED: usize = 12;
/// On such a list: they have it back; somebody has had it off the belt.
const AGAIN: u8 = 20;
const MISSING: u8 = 21;
/// The longest thing that lies on that belt, and how broad the longest may be, metres. (Somebody has had a wardrobe in their bag, and it was sent for.)
''')
sub('belongings.rs','''        let (heads, goods): (Vec<Stack>, Vec<Stack>) = v.into_iter().partition(|s| soul_of(Some(s)).is_some());
''','''        for x in &v { self.is_on_the_list(l, d.lot, x, 0); }
        let (heads, goods): (Vec<Stack>, Vec<Stack>) = v.into_iter().partition(|s| soul_of(Some(s)).is_some());
''')
sub('belongings.rs','''    // ------------------------------------------------------------- it is theirs again

''','''    // ------------------------------------------------------------- it is written down

    /// On their page, under what they had with them: that there is such a thing (nought), or where it has gone.
    pub(super) fn is_on_the_list(&mut self, l: Place, lot: u32, s: &Stack, to: u8) {
        let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) else { return };
        let what = s.said();
        if to == 0 { if t.goods.len() < LISTED { t.goods.push((what, 0)); } } else if let Some(g) = t.goods.iter_mut().find(|g| g.1 == 0 && g.0 == what) { g.1 = to; }
    }
    /// What somebody had with them who has such a number, and where each of it is now, as anybody there would say it: for their page in the ledger, and for whoever asks.
    pub fn what_became_of_it(&self, l: Place, lot: u32) -> Vec<(String, String)> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let Some(t) = m.page(lot) else { return vec![] };
        // (what is under way there with their number on it, and what lies upstairs)
        let mut here: Vec<(String, String)> = vec![];
        for q in m.works.flow.toks.iter().filter(|q| q.c.docket.lot == lot && lot != 0) {
            let It::Ware(Ware::Goods(v)) = &q.c.it else { continue };
            let at = match q.at { Where::Kept(..) => "in the crate, for whoever comes for them", Where::In(_) => "it is being looked at", _ => "on the belt" };
            here.extend(v.iter().map(|s| (s.said(), at.to_string())));
        }
        for o in m.store.iter().filter(|o| o.lot == lot && lot != 0) {
            let It::Ware(Ware::Goods(v)) = &o.it else { continue };
            here.extend(v.iter().map(|s| (s.said(), format!("in the Store, \\u{a4}{:.0}", o.coins.max(1.0)))));
        }
        t.goods.iter().map(|(what, to)| {
            let is = match *to {
                out::BOX => "in the till".to_string(),
                out::STOVE => "it has been in the stove since".into(),
                out::SHELF => "it was there, and then it was not".into(),
                out::MOUTH => "down the flap, with the scrap".into(),
                out::HALL => "up again, over the counter".into(),
                AGAIN => "they have it back".into(),
                MISSING => "somebody has had it off the belt".into(),
                _ => match here.iter().position(|h| h.0 == *what) { Some(k) => here.remove(k).1, None => "sold".into() },
            };
            (what.clone(), is)
        }).collect()
    }
    /// Has somebody such a thing with them, by what they themselves call it?
    pub(super) fn has_again(q: &Person, what: &str) -> bool {
        q.hand.iter().chain(q.bag.slots.iter().flatten()).any(|s| the(s) == what)
    }

    // ------------------------------------------------------------- it is theirs again

''')
sub('belongings.rs','''            let Some(It::Ware(Ware::Goods(v))) = self.works.mills.at_mut(l).map(|m| m.works.flow.gone(t).it) else { continue };
            for x in v { self.is_theirs_again(l, who, x); }
''','''            let Some(c) = self.works.mills.at_mut(l).map(|m| m.works.flow.gone(t)) else { continue };
            let It::Ware(Ware::Goods(v)) = c.it else { continue };
            for x in v { self.is_theirs_again(l, who, c.docket.lot, x); }
''')
sub('belongings.rs','''    fn is_theirs_again(&mut self, l: Place, who: Id, s: Stack) {
        let name = the(&s);
''','''    fn is_theirs_again(&mut self, l: Place, who: Id, lot: u32, s: Stack) {
        let name = the(&s);
        self.is_on_the_list(l, lot, &s, AGAIN);
''')
sub('belongings.rs','''for s in self.is_fetched_out(l, at) { self.is_theirs_again(l, who, s); } }
''','''for s in self.is_fetched_out(l, at) { self.is_theirs_again(l, who, lot, s); } }
''')
sub('belongings.rs','''        for x in v {
            match to {
                _ if x.id == COIN => self.is_money(l, lot, &x),
''','''        for x in v {
            self.is_on_the_list(l, lot, &x, if x.id == COIN { out::BOX } else if to == out::STORE { 0 } else { to });
            match to {
                _ if x.id == COIN => self.is_money(l, lot, &x),
''')
sub('belongings.rs','''            It::Ware(Ware::Goods(v)) => for s in v {
                let has = by != 0''','''            It::Ware(Ware::Goods(v)) => for s in v {
                self.is_on_the_list(l, lot, &s, out::HALL);
                let has = by != 0''')
# ---- row.rs: somebody has got it again
sub('row.rs','''    /// The one thing somebody minds most of all that they still have, if they mind any.
''','''    /// And whoever is through, and has something in their hand again that they had given up: somebody has had it off the belt, or has bought it upstairs, and has brought it to them.
    pub(in crate::life) fn those_who_have_it_again(&mut self, l: Place) {
        let v: Vec<(Id, String)> = self.works.mills.at(l).map_or(vec![], |m| m.minds.iter().filter(|i| i.row >> ROW.len() & 1 == 1 && !i.lost.is_empty()).filter_map(|i| {
            let q = self.p(i.who);
            if q.hand.is_none() && q.bag.is_empty() { return None; }
            Some((i.who, i.lost.iter().find(|x| Society::has_again(q, &x.what))?.what.clone()))
        }).collect());
        let now = self.clock.t;
        for (id, what) in v {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let i = m.inside_mut(id, now);
            i.lost.retain(|x| x.what != what);
            i.hope = (i.hope + 0.25).min(1.0);
            self.people[id as usize].mood.add("joy", 0.3);
            self.has_been_brought(id, &what);
            self.may_say_of(l, Voice::Victim, "again", id, 0, 300, Some(what));
        }
    }
    /// If it was given to them, and they know by whom, that is something that they will not forget.
    pub(super) fn has_been_brought(&mut self, id: Id, what: &str) {
        let now = self.clock.t;
        let bare = what.trim_start_matches("the ");
        let q = &mut self.people[id as usize];
        let Some(by) = q.memory.iter().rev().find(|m| m.act == Did::Gift && m.to == id && m.by != id && now - m.when < crate::time::DAY && m.note.contains(bare)).map(|m| m.by) else { return };
        let t = q.tie_mut(by, now);
        (t.like, t.trust) = ((t.like + 0.25).min(1.0), (t.trust + 0.30).min(1.0));
        let who = self.p(by).given.clone();
        self.people[id as usize].note(now, format!("{who} has brought me {what} back. I had stopped thinking that anybody would."), 0.85, vec![by]);
    }
    /// The one thing somebody minds most of all that they still have, if they mind any.
''')
sub('run.rs','''        self.those_in_the_row(l, g);
''','''        self.those_in_the_row(l, g);
        self.those_who_have_it_again(l);
''')
# ---- talk.rs: and afterwards, at the other end of the town
sub('talk.rs','''            let noise_: ()''','') if False else None
sub('talk.rs','''            let about = if behind && r.chance(1.6 * m.neck * dt) { "neck" }''','''            // (what they had with them that morning is in their hand again: somebody has looked for it, and has found it, and has brought it)
            if let Some(x) = m.lost.iter().find(|x| Society::has_again(self.soc.p(id), x)).cloned() {
                if let Some(m) = self.soc.p_mut(id).droid.as_deref_mut().and_then(|d| d.marks.as_deref_mut()) { m.lost.retain(|y| *y != x); m.pocket = if m.lost.is_empty() { 0.0 } else { m.pocket * 0.5 }; }
                self.soc.has_been_brought(id, &x);
                let Some(t) = pick(&[AFTER], Voice::Victim, "again", manner(self.soc.p(id), None), &Known::new().with("thing", x), &|_| false, &mut r) else { continue };
                let t = voice(t, self.soc.p(id), &mut r);
                if let Some(a) = self.get_mut(id) { a.play(crate::anim::clip::Act::SeeHand, 2.8); a.feel("joy", 0.5); }
                self.says_there(id, 0, t, 0.4);
                continue;
            }
            let about = if behind && r.chance(1.6 * m.neck * dt) { "neck" }''')
# ---- words
sub('words.rs','''        Fights "Go on, look. Turn out what you like. You'll find a hole in it.";
''','''        Fights "Go on, look. Turn out every pocket there is. There's a hole in the left one.";
''')
sub('words.rs','''        Any "They looked in there. I didn't know that there was a 'there' to look in." "They say thank you.''','''        Any "That coat has eleven pockets. I'd have said four." "They say thank you.''')
sub('words.rs','''        Talks "Count. I make it three. It's a good deep hole, that.";
''','''        Talks "Count. I make it three. It's a very long way, that.";
''')
sub('words.rs','''        Numb "Two hands. Nothing in them.";
    }
}
''','''        Numb "Two hands. Nothing in them.";
    }
    // somebody has brought it to them
    "again" {
        Any "It's {thing}. Somebody has had it in their hand. It's warm." "You went and got it. You went all the way and got it.";
        Pleads "Don't let them see that I have it. Stand there. Stand so that they don't see.";
        Bargains "That makes me one thing up on them. I've never been one up on anybody.";
        Fights "Now let them come.";
        Talks "I'd just been thinking what I should say about {thing}, if anybody asked. And nobody was going to ask.";
        Warns "They'll have it again at the next door. Never mind. I've had it twice now.";
        Proud "Thank you. I should like that to be written down as well.";
        Numb "Oh. It's mine. I know that it's mine.";
    }
}
// ================================================================ he who sits at the end of the belt behind the Intake, and has had all of it before him
SORTED: Head {
    // asked what has become of somebody's things
    "things" {
        Any "Lot {no}. {things}" "{name}. I have it in front of me. {things}" "One forgets a face. One does not forget a hammer. {things}";
    }
    // of somebody who had nothing
    "no things" {
        Any "Lot {no} came with two hands, and there was nothing in them. It was very restful." "Nothing. I looked twice, because one does.";
    }
}
''')
s=open(B+'words.rs').read()
a='''        Numb "Empty.";
    }
    // asked about it, or not asked
'''
if s.count(a)==1:
    s=s.replace(a,'''        Numb "Empty.";
    }
    // and then there is something in it again
    "again" {
        Any "That's mine. That's the very one. Where did you find it?" "It's {thing}. I'd stopped looking. I want you to know that I'd stopped looking.";
        Pleads "Can I keep it this time?";
        Bargains "What do I owe you? No. Whatever it is, I owe you that.";
        Fights "They said that it was gone. They looked me in the face and said that it was gone.";
        Talks "I had a whole speech for this. I've had it ready for weeks, and now I don't seem to have it on me.";
        Warns "Don't ever tell anybody how much I minded.";
        Proud "I knew that it would turn up. I didn't. I didn't know that at all.";
        Numb "It's {thing}. It's here. It's in my hand.";
    }
    // asked about it, or not asked
''')
    open(B+'words.rs','w').write(s)
else: print('AFTER pocket not found')
