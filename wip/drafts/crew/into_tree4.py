R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
def rd(p): return open(p,encoding='utf-8').read()
class F:
    def __init__(s,p): s.p=R+p; s.t=rd(s.p)
    def sub(s,old,new,n=1):
        assert s.t.count(old)==n,(s.p,old[:110],s.t.count(old)); s.t=s.t.replace(old,new)
    def after(s,old,new): s.sub(old,old+new)
out=[]
c=F('life/clockwork.rs')
if 'Been, Warned' not in c.t:
    c.sub('''    /// there are two of it (`double`); and what people say to one of two
    Twin, Which,
}
''','''    /// there are two of it (`double`); and what people say to one of two
    Twin, Which,
    /// it has hung in the scrap works, and has come out; and what one of theirs is told that has said no: that there is such a place (`mill`)
    Been, Warned,
}
''')
    c.sub('Cog::Owing | Cog::Amends | Cog::Which)\n    }','Cog::Owing | Cog::Amends | Cog::Which | Cog::Warned)\n    }')
    c.sub('Cog::Kindred | Cog::Ticket | Cog::Twin)\n    }','Cog::Kindred | Cog::Ticket | Cog::Twin | Cog::Been)\n    }')
    c.after('        Cog::Twin => m.d.twin().is_some(),\n','        Cog::Been => m.d.marks.is_some(),\n')
    c.sub('Cog::Abroad | Cog::Yard | Cog::Door | Cog::Spies | Cog::Twin => Cog::Small','Cog::Abroad | Cog::Yard | Cog::Door | Cog::Spies | Cog::Twin | Cog::Been => Cog::Small')
    c.after('        Cog::Twin | Cog::Which => Act::None,\n','        Cog::Been => *r.pick(&[Act::RubNeck, Act::HugSelf, Act::None]),\n        Cog::Warned => *r.pick(&[Act::Point, Act::CrossArms]),\n')
    c.after('            "spent" => span(&s.clock, self.gist().map_or(0.0, |g| g.spent)),\n','''            "hung" => d.marks.as_deref().map_or("a night".into(), |m| super::mill::victims::spell(m.hours)),
            "those" => d.marks.as_deref().map_or(String::new(), |m| super::mill::talk::listed(&m.names.iter().rev().take(3).map(|n| n.1.as_str()).collect::<Vec<_>>())),
''')
    c.sub('''    // ---- the parts
    for seat in &Seat::ALL[1..] {
        if d.lacks()''','''    // ---- it has hung in the scrap works, and has come out. It does not speak of it to everybody; and there are evenings when it does
    if let Some(m) = d.marks.as_deref() {
        let days = ((s.clock.t - m.out) / DAY) as f32;
        add((0.12 + 1.5 * m.deep() * near) * (0.4 + 0.9 * (-days / 30.0).exp()), Cog::Been, None);
    }
    // ---- the parts
    for seat in &Seat::ALL[1..] {
        if d.lacks()''')
    c.sub('''        add(1.0 + 3.2 * warm.max(0.0) - 0.8 * uneasy, Cog::Civil);
''','''        add(1.0 + 3.2 * warm.max(0.0) - 0.8 * uneasy, Cog::Civil);
        // (it has said no to them, or they cannot look at it any more; and there is somewhere in the town that takes anything)
        if d.owner == a && age >= 18.0 && s.house_in(x.town, false).is_some() {
            let balked = x.memory.iter().any(|m| m.act == Deed::Balked && m.by == b && s.clock.t - m.when < 8.0 * DAY);
            let hard = (0.55 - x.nature().temper.empathy).max(0.0) + 0.4 * (-warm).max(0.0);
            add(hard * if balked { 4.0 } else { 0.5 } * (0.4 + x.mood.anger), Cog::Warned);
        }
''')
    c.after('            Topic::Droid(Cog::Owing, _) => droid(Cog::Praised),\n','            Topic::Droid(Cog::Warned, _) => droid(if t.neuro + 0.4 * d.govern > 0.62 || d.marks.is_some() { Cog::Cowed } else { Cog::Defied }),\n')
    c.after('            Cog::Owing | Cog::Amends if self.p(b).made() => self.has_been_said(a, b, k == Cog::Amends),\n','            Cog::Warned if self.p(b).made() => self.is_threatened_with_it(a, b),\n')
    c.sub('yard: matches!(k, Cog::Of) && has(machina::unmakes)','yard: matches!(k, Cog::Of | Cog::Child) && has(machina::unmakes)')
out.append(c)
g=F('life/cogs.rs')
if 'Cog::Been =>' not in g.t:
    g.sub('        Cog::Which | Cog::Owing | Cog::Amends | Cog::Order','''        // ------------------------------------------------------------- it has hung in the scrap works, and has come out (`mill`)
        Cog::Been => {
            v.class(m, [
                &["I hung there for {hung}. I have the number of hooks, if it is wanted.", "It goes down forty-seven metres. From the street one would say one.", "They were exact. I had always thought that I should like a place where they were exact."],
                &["They were so civil. I've had worse evenings from people who loved me.", "I've been somewhere. I came back with my own face, which I'm told is unusual."],
                &["I was only there for {hung}. It isn't anything. I still say good night to the ones on either side.", "They took my coat, and they gave me a number for it. I'd like to know who's got the coat."],
                &["Hung there. {hung}. Got down.", "Heavy, down there. Not the weight. The other thing."],
                &["I've been right to the bottom! You wouldn't like it! There's a bottom!", "They've a line, and you go round on it! I came off! You don't all come off!"],
            ]);
            v.when(m.d.marks.as_deref().is_some_and(|k| !k.names.is_empty()), &["I know {those}. I say them in the morning, so that somebody has.", "If you ever hear of {those}, would you tell me? It needn't be good."]);
            v.when(m.trust > 0.3, &["When somebody stands behind me I stop talking. You'll have noticed. It isn't you."]);
        }
        Cog::Warned | Cog::Which | Cog::Owing | Cog::Amends | Cog::Order''')
    g.after('''        Cog::Amends => v.any(&["I've not been good to you. I do know that.", "I'm sorry. You needn't say that it's quite all right."]),
''','''        // to one of theirs, that has said no: that there is such a place
        Cog::Warned => {
            v.any(&["You do know that there's a place for the ones who don't.", "They take them at any hour, down there. I've looked it up.", "One more of those, and we go for a walk, you and I.", "They don't ask one why, at the scales. I thought that you'd like to know that.", "I'd not have to give a reason. You think about that, while you do the floor."]);
            v.when(cool, &["Do you know what they give for one like you? By the kilo?", "I kept the slip from the last one. It's in the drawer. You dust that drawer."]);
        }
''')
    g.sub('''            v.when(q.yard, &["You can hear the yard when the wind's this way. I tell the children that it's trams.", "There's a wall of heads, down at the yard, behind glass. I went to buy a hinge. I didn't buy a hinge."]);
''','''            v.when(q.yard, &["You can hear the yard when the wind's this way. I tell the children that it's trams.", "There's a wall of heads, down at the yard, behind glass. I went to buy a hinge. I didn't buy a hinge.", "It goes down, you know. From the street it's only a yard. My brother-in-law did the drains.", "The sky's orange over there, of an evening. I say that it's the bakers.", "You can smell it on the days when they do the oil. We shut the windows, and nobody says what for.", "I went in there out of the rain, once. They were all awake. They all looked round to see who it was."]);
''')
    g.after('''            v.when(q.head, &["{pet}! It's me! I came to see you! Mum says that I'm not to, but I came!"]);
''','''            v.when(q.yard, &["What's down at the yard, {pet}? Dad says that it's trams.", "You won't go for a walk with anybody, will you, {pet}? Say that you won't."]);
''')
out.append(g)
n=F('life/sense.rs')
if 'has it in their ears all day' not in n.t:
    n.sub('''        // ---- ears
        for n in noises {
            if n.by == a.id {
                continue;
            }
''','''        // ---- ears
        // (whoever works in a scrap works has it in their ears all day, and does not look up for it: `mill::crew`)
        let deaf = self.soc.works_there(a.id).is_some();
        for n in noises {
            if n.by == a.id || deaf && n.plea == Plea::None {
                continue;
            }
''')
out.append(n)
k=F('life/spark.rs')
if 'self.soc.relish(a.id)' not in k.t:
    k.sub('''        if let Some(c) = made {
            // ---- one of their own. They do not look away
''','''        if let Some(r) = self.soc.relish(a.id) {
            // (whoever does that for a living, in a scrap works, looks at it as one looks at somebody else's work: `mill::crew`)
            a.feel("joy", 0.2 * r);
            return;
        }
        if let Some(c) = made {
            // ---- one of their own. They do not look away
''')
out.append(k)
h=F('life/finders.rs')
if 'words_over_a_bag' not in h.t:
    h.sub('''            Bear::Sell(l) => {
                self.leaves_the_stage(who);
''','''            Bear::Sell(l) => {
                self.words_over_a_bag(a, l);
                self.leaves_the_stage(who);
''')
out.append(h)
t=F('life/talk.rs')
if 'first_words_there' not in t.t:
    t.sub('''        // whoever has somebody's head held under their nose does not begin with the weather
''','''        // (nor does whoever hangs in the scrap works, or works there: `mill::ask`)
        if let Some(l) = Parley::first_words_there(s, with, r).filter(|_| !hostile) {
            return Parley { with, said: vec![(false, l)], hostile, arms, ..Default::default() };
        }
        // whoever has somebody's head held under their nose does not begin with the weather
''')
out.append(t)
q=F('llm/clockwork.rs')
if 'd.berth.line().is_some()' not in q.t:
    q.sub('''    let Some(d) = &q.droid else { return String::new() };
    let what = if d.torso.is_none() { "only a head" }''','''    let Some(d) = &q.droid else { return String::new() };
    // (whoever hangs in the scrap works has been told where that is: `who`)
    if d.berth.line().is_some() {
        return String::new();
    }
    let what = if d.torso.is_none() { "only a head" }''')
out.append(q)
for f in out: open(f.p,'w',encoding='utf-8').write(f.t)
print('written',len(out))
