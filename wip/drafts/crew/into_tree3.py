import re
R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
N='/tmp/claude-0/s/988394540130/scratchpad/mill/crew/new/'
def rd(p): return open(p,encoding='utf-8').read()
def wr(p,s): open(p,'w',encoding='utf-8').write(s)
class F:
    def __init__(s,p): s.p=R+p; s.t=rd(s.p)
    def sub(s,old,new,n=1):
        assert s.t.count(old)==n,(s.p,old[:110],s.t.count(old)); s.t=s.t.replace(old,new)
    def after(s,old,new): s.sub(old,old+new)
    def before(s,old,new): s.sub(old,new+old)
out=[]
def done(f): out.append((f.p,f.t))
m=F('life/mill/mod.rs')
if 'pub mod ask;' not in m.t:
    m.sub('pub mod crew;\n','pub mod ask;\npub mod crew;\n')
    m.sub('pub mod words;\n','pub mod words;\n#[cfg(test)]\nmod lives;\n')
    m.sub('//! * `talk.rs`, `words.rs`: who says what, and the words.\n','//! * `talk.rs`, `ask.rs`, `words.rs`: who says what, what the player can say to them, and the words.\n')
done(m)
# ---- midnight, and what somebody makes up their mind about
o=F('life/owners.rs')
if 'a_night_at_the_mill' not in o.t:
    o.sub('            if makes { self.window_at_night(l) } else { self.yard_at_night(l) }\n','            if makes { self.window_at_night(l) } else { self.yard_at_night(l); self.a_night_at_the_mill(l) }\n')
    o.sub('''                } else if grown && self.p(owner).town == self.p(id).town {
                    want(self, owner, Aim::Sell, None, 0.8, 0.0);
                }
                return;
            }
''','''                } else if grown && self.p(owner).town == self.p(id).town {
                    // (what stands in the window is newer, and there is somewhere that takes the old one for it: `mill::desk`)
                    let aim = if self.would_trade(owner, id, 0.62) { Aim::Trade } else { Aim::Sell };
                    want(self, owner, aim, None, 0.8, 0.0);
                }
                return;
            }
            // ---- there is nothing the matter with it. There is only a new one
            if self.is_tired_of_its_face(owner, id) && self.would_trade(owner, id, 1.0) {
                want(self, owner, Aim::Trade, None, 0.75, 0.0);
                return;
            }
''')
    o.sub('''        if a.t - dt > 0.0 {
            if a.t > 2.2 {
                a.act = Act::None;
            }
            return a.t > 2.2;
        }
''','''        if a.t - dt > 0.0 {
            if a.t > 2.2 {
                a.act = Act::None;
            }
            // (at the scales there is more to be said, and it is written down three times)
            let more = self.soc.works.mills.ear.scales.iter().find(|s| s.0 == a.id).is_some_and(|s| s.1 > self.time);
            return a.t > 2.2 && !more;
        }
''')
    o.sub('''        let Some(b) = self.soc.about_a_part(a.id, Some(l)) else {
            a.act = if a.rng.chance(0.5) { Act::Shrug } else { Act::ShakeHead };
            return false;
        };
''','''        let what = self.soc.works.wants.get(&a.id).copied();
        let Some(b) = self.soc.about_a_part(a.id, Some(l)) else {
            a.act = if a.rng.chance(0.5) { Act::Shrug } else { Act::ShakeHead };
            return false;
        };
''')
    o.sub('''            a.yaw = yaw_of(s.pos - a.pos);
        }
        match self.soc.asks_for_another(a.id) {
''','''            a.yaw = yaw_of(s.pos - a.pos);
        }
        // (a head on a shelf is taken down there, and everything else that is agreed on over the scales has words of its own: `mill::desk`)
        if let Some(secs) = what.and_then(|w| self.words_at_the_scales(a, l, &w, &b)) {
            let until = self.time + secs;
            let v = &mut self.soc.works.mills.ear.scales;
            v.retain(|s| s.0 != a.id && s.1 > until - 90.0);
            v.push((a.id, until));
            if b.head != 0 { self.is_sold(a, b.head); }
            if b.bill != 0.0 { self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 }); }
            a.act = Act::None;
            return false;
        }
        match self.soc.asks_for_another(a.id) {
''')
done(o)
# ---- a night after it
k=F('life/made.rs')
if 'a_night_after(' not in k.t:
    k.after('        self.a_night_as_two(id);\n','''        if self.p(id).droid.as_deref().is_some_and(|d| d.marks.is_some()) {
            let mut r = Rng::new(hash(self.seed, &[id as i64, (self.clock.t / DAY).floor() as i64, 0xA0F7]));
            self.a_night_after(id, &mut r);
        }
''')
if 'token_of(p.id)' not in k.t:
    k.sub('''        for p in everyone(s) {
            assert!(at.contains_key(&p.id)''','''        for p in everyone(s) {
            // (whoever is in a scrap works is on its books, and on nobody else's: `mill`)
            if s.works.mills.all.iter().any(|m| m.1.token_of(p.id).is_some()) {
                assert!(!at.contains_key(&p.id), "{} hangs on the Line, and lives in a town", p.name());
                continue;
            }
            assert!(at.contains_key(&p.id)''')
done(k)
# ---- nobody who is not grown gets past that door
s=F('life/society.rs')
if 'is_let_in' not in s.t:
    s.sub('            if !serves(self.arch(l)).contains(&g) || !self.land.stands(l) || self.dead_ends.get(&(id, l)).is_some_and(|t| now < *t) {','            if !serves(self.arch(l)).contains(&g) || !self.land.stands(l) || !self.is_let_in(id, l) || self.dead_ends.get(&(id, l)).is_some_and(|t| now < *t) {')
if 'self.look_for(id, g).filter' not in s.t:
    s.sub('            if let Some(l) = self.look_for(id, g) {\n                return Some(l);\n            }\n        }\n        best.map(|b| b.1)','            if let Some(l) = self.look_for(id, g).filter(|l| self.is_let_in(id, *l)) {\n                return Some(l);\n            }\n        }\n        best.map(|b| b.1)')
done(s)
# ---- the copy of somebody who has hung there has hung there, as far as it knows
dd=F('life/double.rs')
if 'marks: old.marks.clone()' not in dd.t:
    dd.after('            twin: Some(Box::new(Twin { others: vec![c.form.of], second: true, kind: c.form.kind, when: now, told: c.form.kind == Kind::Knows, ..Twin::default() })),\n','            // (whoever has hung in the scrap works has hung there twice now)\n            marks: old.marks.clone(),\n')
done(dd)
# ---- where it can be seen, and heard
t=F('life/stage.rs')
if 'self.in_the_mill(dt)' not in t.t:
    t.after('        self.at_the_works(dt);\n','        self.in_the_mill(dt);\n        self.on_the_way_there();\n        self.it_comes_back(dt);\n')
done(t)
q=F('life/sense.rs')
if 'at_the_lever' not in q.t:
    q.sub('''    pub fn stay(&mut self, a: &mut Live, k: Stay, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        a.sub -= dt;
''','''    pub fn stay(&mut self, a: &mut Live, k: Stay, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        a.sub -= dt;
        // (whoever is on the staff of a scrap works has a lever: `mill::crew`)
        if !matches!(k, Stay::Bed) {
            if let Some(v) = self.at_the_lever(a, dt) {
                return v;
            }
        }
''')
done(q)
# ---- what the player can say to them
c=F('life/talk.rs')
if 'Mill(super::mill::ask::Say)' not in c.t:
    c.sub('''    Bail,
    Plead,
}
''','''    Bail,
    Plead,
    /// to whoever hangs in the scrap works, or works there, or stands behind one of its counters (`mill::ask`)
    Mill(super::mill::ask::Say),
}
''')
    c.sub('            v.splice(at..at, self.of_what_is_held(s));\n','            v.splice(at..at, self.of_the_mill(s).into_iter().chain(self.of_what_is_held(s)));\n')
    c.sub('''        for c in self.of_what_is_held(s) {
            add(c.ask, c.text, c.check);
        }
''','''        for c in self.of_what_is_held(s).into_iter().chain(self.of_the_mill(s)) {
            add(c.ask, c.text, c.check);
        }
''')
    c.sub('        let held = self.of_it_in_the_hand(s, c.ask, r).or_else(|| self.over_the_desk(s, c.ask, won, r));\n','        let held = self.of_it_in_the_hand(s, c.ask, r).or_else(|| self.over_the_desk(s, c.ask, won, r)).or_else(|| self.the_mill_answers(s, c.ask, r));\n')
done(c)
# ---- and what a language model is told, that speaks as one of them
l=F('llm/clockwork.rs')
if 'where_it_hangs' not in l.t:
    l.after('''    if let Some(t) = crate::life::double::as_it_knows(s, id) {
        o.say(0, format!("\\n{t}"));
    }
''','''    // ---- it hangs in the scrap works, or works there; or has been in there, and has come out
    if let Some(t) = s.where_it_hangs(id).or_else(|| s.how_it_works_there(id)) {
        o.say(0, format!("\\n{t}"));
    }
    if let Some(t) = s.what_it_has_left(id) {
        o.say(1, format!("\\n{t}"));
    }
''')
done(l)
for f in ('ask.rs','crew.rs','desk.rs','shop.rs','talk.rs','taste.rs','victims.rs','words.rs','lives.rs'):
    out.append((R+'life/mill/'+f, rd(N+f)))
d=rd(R+'droid/mod.rs')
v=[x for x in out if x[0].endswith('victims.rs')][0]
if 'pub pressed:' not in d:
    out.remove(v); out.append((v[0], v[1].replace('    d.pressed.is_some()\n','    let _ = d;\n    false\n')))
for a,b in out: wr(a,b)
print('written',len(out))
