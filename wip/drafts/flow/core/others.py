"""my lines in the rest of life/: others.py <src folder of bloom_core>. Does nothing twice; says what it could not do."""
import sys, os
R=sys.argv[1]; bad=[]
def ed(name, subs):
    p=os.path.join(R,name); s=open(p).read(); was=s
    for a,b in subs:
        if b and b in s and (a in b or a not in s): continue
        if s.count(a)!=1:
            if not b and s.count(a)==0: continue
            bad.append((name, s.count(a), a[:100])); continue
        s=s.replace(a,b)
    if s!=was: open(p,'w').write(s); print('patched', name)
def cut(name, start, end, put):
    p=os.path.join(R,name); s=open(p).read()
    if start not in s: return
    if s.count(start)!=1 or end not in s: bad.append((name,'cut',start[:80])); return
    i=s.index(start); j=s.index(end,i); s=s[:i]+put+s[j:]; open(p,'w').write(s); print('cut', name, start.strip()[:50])
# ---- the clock
ed('life/society.rs',[
('''        self.the_two_houses();
        self.the_copyists();
''','''        self.the_two_houses();
        self.the_copyists();
        self.the_mills();
'''),
('''            // (on a cart: wherever that is)
            return at.into();
        }
''','''            // (on a cart: wherever that is)
            return at.into();
        }
        if let Some((at, _)) = p.droid.as_ref().and_then(|d| d.berth.line()).and_then(|(k, t)| self.where_on_the_line(k, t)) {
            // (in a scrap works: wherever the frame is by now, or the cup)
            return at.into();
        }
'''),
])
# ---- whoever is where they were put
ed('life/made.rs',[
('''            _ if d.berth.fixed() => "it has been fitted there",''','''            _ if d.berth.line().is_some() => "it hangs in the scrap works",
            _ if d.berth.fixed() => "it has been fitted there",'''),
('''        let lot = if on { self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32) } else { None };
        self.people[id as usize].at = at;
        self.set(id, Errand { goal: Goal::Rest, lot, spot: u16::MAX''','''        let lot = if on { self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32) } else { None };
        // (nor is one who hangs under the floor of a house company for whoever stands on it)
        let lot = lot.filter(|_| self.p(id).droid.as_ref().is_none_or(|d| d.berth.line().is_none()));
        self.people[id as usize].at = at;
        self.set(id, Errand { goal: Goal::Rest, lot, spot: u16::MAX'''),
('''            // whoever has nothing to stand on lies there, or is held, or rolls (`berth`)
            self.lies(a, dt);
        } else if''','''            // whoever has nothing to stand on lies there, or is held, or rolls (`berth`)
            self.lies(a, dt);
        } else if let Some(at) = berth.line() {
            self.hangs(a, at, dt);
        } else if'''),
])
# ---- the tests of others: whoever hangs there lives in its town like anybody else, as far as the books go, and has a berth
ed('life/made.rs',[
('''            // (whoever is in a scrap works is on its books, and on nobody else's: `mill`)
            if s.works.mills.all.iter().any(|m| m.1.token_of(p.id).is_some()) {
                assert!(!at.contains_key(&p.id), "{} hangs on the Line, and lives in a town", p.name());
                continue;
            }
''','''            // (whoever is in a scrap works is written down in its town like anybody else, and is there where its books say: `mill`)
'''),
])
ed('life/mill/lives.rs',[
('''        s.towns.iter_mut().for_each(|t| t.folk.retain(|x| x != id));
        s.leave_post(*id);
''','''        s.towns.iter_mut().for_each(|t| t.folk.retain(|x| x != id));
        s.towns[l.0 as usize].folk.push(*id);
        (s.p_mut(*id).town, s.p_mut(*id).home) = (l.0, Some(crate::life::person::Post { town: l.0, lot: l.1, spot: u16::MAX }));
        s.leave_post(*id);
'''),
('''        m.works.flow.put_at(tok, g.tr(way), 9_000_000 - 2_400_000 * k as u32);
''','''        m.works.flow.put_at(tok, g.tr(way), 9_000_000 - 2_400_000 * k as u32);
        s.people[*id as usize].droid.as_deref_mut().expect("made").berth = Berth::Line(key(l), tok);
        let m = s.works.mills.at_mut(l).expect("a works");
'''),
])
# ---- the houses
ed('life/bay.rs',[
('''                self.at_the_benches(*l, (QUARTER / HOUR) as f32);
                if !makes {
                    self.in_the_yard(*l);
                }
''','''                self.at_the_benches(*l, (QUARTER / HOUR) as f32);
'''),
('''            for (l, makes) in &v {
                self.at_the_benches''','''            for (l, _) in &v {
                self.at_the_benches'''),
('''        if j.ask == Ask::Undo {
            self.comes_apart(k, done);
            return;
        }
''',''),
('''            (_, Ask::Undo) => {
                self.works.jobs.remove(k);
                self.comes_to_the_end(&j);
            }
''','''            // (nobody is taken to pieces on a bench any more: `mill`)
            (_, Ask::Undo) => { self.works.jobs.remove(k); }
'''),
('''        self.being_copied(id).is_some() || self.works.jobs.iter()''','''        self.being_copied(id).is_some() || at.is_none() && self.p(id).droid.as_ref().is_some_and(|d| d.berth.line().is_some()) || self.works.jobs.iter()'''),
('''                if undo && was <= 0.0 && moves && on && self.soc.walks_out(id) {
                    // (it has seen the belt, and there is nothing in it any more that would make it go there)
                    if let Some(a) = self.get_mut(id) {
                        a.halt();
                        a.react = React::Flee { from: foot, t: 14.0 };
                        a.feel("fear", 0.8);
                    }
                    continue;
                }
''',''),
('''        let v: Vec<(Id, Prop, Id, Place, bool, bool)> = self.soc.works.jobs.iter().filter(|j| !j.ready()).filter_map(|j| Some((j.whom()?, j.prop(), j.hands, j.lot, matches!(j.what, Held::New(..)), j.ask == Ask::Undo))).collect();
        for (id, q, hands, l, new, undo) in v {
''','''        let v: Vec<(Id, Prop, Id, Place, bool)> = self.soc.works.jobs.iter().filter(|j| !j.ready()).filter_map(|j| Some((j.whom()?, j.prop(), j.hands, j.lot, matches!(j.what, Held::New(..))))).collect();
        for (id, q, hands, l, new) in v {
'''),
('''        if let Some(x) = left.and_then(|s| s.lump) {
            self.pressed(l, &x);
        }
''','''        if let Some(x) = left.and_then(|s| s.lump) {
            self.is_thrown_away(l, *x);
        }
'''),
])
# ---- the old yard: it is the shop over the works now, and goes in as a whole
here=os.path.dirname(os.path.abspath(__file__))
t=os.path.join(R,'life/scrap.rs'); now=open(t).read(); new=open(os.path.join(here,'scrap.rs')).read()
if now!=new:
    if now==open(os.path.join(here,'scrap.base.rs')).read(): open(t,'w').write(new); print('put in life/scrap.rs')
    else: bad.append(('life/scrap.rs','somebody has changed it'))
# ---- the stage
ed('life/stage.rs',[
('''        self.time += dt;
        self.soc.advance(self.soc.clock.t + (dt * self.soc.pace) as f64);
        self.stirred();
''','''        self.time += dt;
        self.minds_the_mill();
        self.soc.advance(self.soc.clock.t + (dt * self.soc.pace) as f64);
        self.stirred();
'''),
('''                let w = self.soc.whereabouts(*id);
                let d = (w[0] - c.x).hypot(w[2] - c.z);
                if d < REACH && self.store.loaded(w[0] as i32, w[2] as i32) {
                    v.push((d, *id));
                }
            }
        }
        // whoever walks with the player''','''                let w = self.soc.whereabouts(*id);
                let d = (w[0] - c.x).hypot(w[2] - c.z);
                if d < REACH && self.store.loaded(w[0] as i32, w[2] as i32) && !self.soc.is_down_there(*id, w, c) {
                    v.push((d, *id));
                }
            }
        }
        // whoever walks with the player'''),
])
for b in bad: print('NOT DONE', b)
