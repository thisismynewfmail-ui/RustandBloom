import re,sys,shutil,os
R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
N='/tmp/claude-0/s/988394540130/scratchpad/mill/crew/new/'
def rd(p): return open(p,encoding='utf-8').read()
def wr(p,s): open(p,'w',encoding='utf-8').write(s)
class F:
    def __init__(s,p): s.p=R+p; s.t=rd(s.p); s.o=s.t
    def sub(s,old,new,n=1):
        assert s.t.count(old)==n,(s.p,old[:90],s.t.count(old)); s.t=s.t.replace(old,new)
    def after(s,old,new): s.sub(old,old+new)
    def done(s): return (s.p,s.t)
out=[]
# ---- the types
m=F('life/mill/mod.rs')
if 'pub mod crew;' not in m.t:
    m.after('pub mod look;\n','pub mod crew;\npub mod desk;\npub mod shop;\npub mod talk;\npub mod taste;\npub mod victims;\npub mod words;\n')
    m.sub('//! * `look.rs`: all of that for whoever draws it.\n','''//! * `look.rs`: all of that for whoever draws it.
//! * `victims.rs`: what goes on in those it is done to, what they do about it, and what stays with them;
//! * `crew.rs`, `taste.rs`: those who work there, and how they come to do the one thing and not the other;
//! * `desk.rs`, `shop.rs`: the two counters upstairs, for the player and for everybody else;
//! * `talk.rs`, `words.rs`: who says what, and the words.
''')
    m.sub('''    pub relish: f32,
    pub bored: f32,
}
''','''    pub relish: f32,
    pub bored: f32,
    /// how they go about it, whom they get on with, what has gathered in them
    pub ways: crew::Ways,
}
''')
    m.sub('''    /// somebody has a K on them, until then
    pub kept: f64,
''','''    /// somebody has a K on them, until then
    pub kept: f64,
    /// what whoever brought them has ticked, and paid for
    pub ticks: desk::Ticks,
''')
    m.sub('''    #[serde(default)]
    pub crew: Vec<Hand>,
}
''','''    #[serde(default)]
    pub crew: Vec<Hand>,
    /// how many hands there have ever been
    #[serde(default)]
    pub hired: u32,
    /// what goes on in those who are in it
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub minds: Vec<victims::Inside>,
    /// who has come down there with a coat on
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guests: Vec<crew::Guest>,
}
''')
    m.sub('''    #[serde(skip)]
    pub said: Vec<Said>,
}
''','''    #[serde(skip)]
    pub said: Vec<Said>,
    /// who has set their heart on which new one, in the place of one of theirs (`desk`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub promised: Vec<(Id, Id)>,
    /// what has just been said there, and who may speak next
    #[serde(skip)]
    pub ear: talk::Ear,
}
''')
    m.sub('''        for (_, m) in &mut self.all {
            m.rename(re);
        }
''','''        for (_, m) in &mut self.all {
            m.rename(re);
        }
        for (a, b) in &mut self.promised { re(a); re(b); }
''')
    m.sub('        for h in &mut self.crew { re(&mut h.id); }\n','''        for h in &mut self.crew { re(&mut h.id); h.ways.rename(re); }
        for i in &mut self.minds { i.rename(re); }
        for g in &mut self.guests { re(&mut g.who); }
''')
out.append(m.done())
# ---- kept with the rest of the books
w=F('life/works.rs')
if 'pub mills:' not in w.t:
    w.sub('''    /// when the benches were last looked at
    pub seen: f64,
    /// those in sight''','''    /// the scrap works, and everybody and everything in them (`mill`)
    pub mills: super::mill::Mills,
    /// when the benches were last looked at
    pub seen: f64,
    /// those in sight''')
    w.sub('        self.copies.iter_mut().for_each(|c| c.rename(re));\n','        self.copies.iter_mut().for_each(|c| c.rename(re));\n        self.mills.rename(re);\n')
out.append(w.done())
# ---- what is left of it in somebody
d=F('droid/mod.rs')
if 'pub marks:' not in d.t:
    d.sub('''    pub twin: Option<Box<crate::life::double::Twin>>,
''','''    pub twin: Option<Box<crate::life::double::Twin>>,
    /// it has hung in the scrap works, and has come out: what is left of that (`life::mill::victims`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<Box<crate::life::mill::victims::Marks>>,
''')
    d.sub('twin: None }','twin: None, marks: None }')
out.append(d.done())
k=F('life/made.rs')
if 'self.marks.iter_mut()' not in k.t:
    k.after('        self.twin.iter_mut().for_each(|t| t.rename(re));\n','        self.marks.iter_mut().for_each(|m| m.rename(re));\n')
out.append(k.done())
# ---- what is remembered of it
p=F('life/person.rs')
if '    Hung,' not in p.t:
    p.sub('''    Copied,
}
impl Deed {''','''    Copied,
    /// had somebody hung up in the scrap works: whoever signed, and whoever it was; why, or how long it was, is in the note (`mill`)
    Hung,
    /// had somebody back from there
    Fetched,
    /// took their time over somebody there, and liked it; at which station, is in the note
    Relished,
}
impl Deed {''')
    p.after('            Deed::Copied => (-0.20, 0.7),\n','''            Deed::Hung => (-0.30, 0.75),
            Deed::Fetched => (0.45, 0.7),
            Deed::Relished => (-0.60, 0.6),
''')
    p.after('            Deed::Copied => "had another made of",\n','            Deed::Hung => "sent to the scrap works", Deed::Fetched => "had back from the scrap works", Deed::Relished => "enjoyed it, with",\n')
out.append(p.done())
s=F('life/society.rs')
if 'Deed::Hung if' not in s.t:
    s.after('            Deed::Copied => format!("{x} had {y} made a second time in {place}"),\n','''            // (whoever has been in there says it otherwise than whoever has only heard of it)
            Deed::Hung if m.by == 0 => format!("{y} hung on the Line in {place}{}", if m.note.is_empty() { String::new() } else { format!(" for {}", m.note) }),
            Deed::Hung => format!("{x} took {y} to the scrap works in {place}"),
            Deed::Fetched => format!("{x} fetched {y} back from the scrap works in {place}"),
            Deed::Relished => format!("{x} took their time over {y}{} in {place}, and liked it", if m.note.is_empty() { String::new() } else { format!(" at {}", m.note) }),
            Deed::Escaped if m.note == "the Line" => format!("{x} got away out of the scrap works in {place}"),
''')
out.append(s.done())
# ---- customers
o=F('life/owners.rs')
if 'Trade,\n' not in o.t:
    o.sub('''    Copy(super::double::Kind),
}
/// Something somebody''','''    Copy(super::double::Kind),
    /// give an old one of theirs for a new one, at the scrap works (`mill::desk`)
    Trade,
    /// have somebody back from there
    Fetch,
}
/// Something somebody''')
    o.sub('''    /// or a head that is theirs now, and sits where it sat: they have to go over and take it out (in sight; out of it they have it already)
    pub head: Id,
}
''','''    /// or a head that is theirs now, and sits where it sat: they have to go over and take it out (in sight; out of it they have it already)
    pub head: Id,
    /// they have looked round once, at whoever they have left there; and what the ledger said, if they came too late (`mill::desk`)
    pub looks: bool,
    pub late: Option<super::mill::desk::Found>,
}
''')
    o.sub('        let with = if w.whom != id { w.whom } else { 0 };\n','        let with = if w.whom != id && w.aim != Aim::Fetch { w.whom } else { 0 };\n')
    o.after('            Aim::Copy(_) => self.house_in(town, true),\n','            Aim::Trade | Aim::Fetch => self.house_in(town, false),\n')
    o.sub('        let there = w.whom == id || matches!(w.aim, Aim::Buy | Aim::Hawk) || self.is_brought(w.whom, l);','        let there = w.whom == id || matches!(w.aim, Aim::Buy | Aim::Hawk | Aim::Fetch) || self.is_brought(w.whom, l);')
    o.after('            Aim::Copy(k) => self.has_another_made(id, w, k, l),\n','            Aim::Trade => self.trades(id, w, l),\n            Aim::Fetch => self.comes_for_somebody(id, w, l),\n')
    o.sub('''        if self.arch(l) != ANDROID_FACTORY {
            let n = self.sent_to_the_yard(whom, id, l);
            return Some(Dealt { what, bill: -n, ..Dealt::default() });
        }
''','''        if self.arch(l) != ANDROID_FACTORY {
            // (why, and what is ticked, is written on the slip: `mill::desk`)
            let why = self.why_give_up(id, whom);
            let ticks = self.what_they_tick(id, whom, why, &mut daily(self, 0x71C5, whom as i64));
            let n = self.gives_up(whom, id, l, ticks, why)?;
            return Some(Dealt { what, bill: -n.coins, looks: n.turned, ..Dealt::default() });
        }
''')
out.append(o.done())
for f in ('crew.rs','desk.rs','shop.rs','talk.rs','taste.rs','victims.rs','words.rs'):
    out.append((R+'life/mill/'+f, rd(N+f)))
v=[x for x in out if x[0].endswith('victims.rs')][0]
if 'pub pressed:' not in d.t:
    out.remove(v); out.append((v[0], v[1].replace('    d.pressed.is_some()\n','    let _ = d;\n    false\n')))
for a,b in out: wr(a,b)
print('written',len(out))
