R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/'
p=R+'works_many.rs'; s=open(p).read()
a='''    /// Has it been drawn here in the last picture? (Whoever is on the line between near and far stays where they are.)
'''
assert a in s
s=s.replace(a,'''    /// It is where it was in the last picture, and as far off: nobody has asked anew. Is it still drawn here?
    pub fn stays(&mut self, who: u64) -> bool {
        let Some((c, i)) = self.at.get(&who).copied() else { return false };
        let Some(q) = self.all.iter_mut().find(|q| q.key == c).filter(|q| q.up && q.bright && !q.gone[i]) else { return false };
        q.said[i] = self.beat;
        true
    }
'''+a,1)
open(p,'w').write(s)
p=R+'works_ways.rs'; s=open(p).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1, a[:100]
    s=s.replace(a,b,n)
# rider's key
sub('''    among: bool,
    tick: u32,
''','''    among: bool,
    /// and by that number they know it
    key: u64,
    tick: u32,
''')
sub("among: false, tick: seed as u32,","among: false, key: 0, tick: seed as u32,")
# is_one_of_many says by which number
sub('''    fn is_one_of_many(&mut self, h: &Here, m: &mut Moment, of: works_many::Place, id: Id, dist: f32, at: &Affine3A) -> bool {
        if m.cast.is_taken(id) { return false; }
        let Some(k) = m.cast.looks(id) else { return false };
        let who = mix(k ^ (id as u64) << 32);
        if dist < if self.many.has(who) { works_many::NEAR } else { works_many::FAR } { return false; }
''','''    fn is_one_of_many(&mut self, h: &Here, m: &mut Moment, of: works_many::Place, id: Id, r: &mut Rider, at: &Affine3A) -> bool {
        r.among = false;
        if m.cast.is_taken(id) { return false; }
        let Some(k) = m.cast.looks(id) else { return false };
        let who = mix(k ^ (id as u64) << 32);
        if r.dist < if self.many.has(who) { works_many::NEAR } else { works_many::FAR } { return false; }
''')
sub('''        if !self.many.far(who, of, || as_drawn(cast, id, &world), at, m.floor) { return false; }
        m.cast.many.insert(id, world);
        true
''','''        if !self.many.far(who, of, || as_drawn(cast, id, &world), at, m.floor) { return false; }
        m.cast.many.insert(id, world);
        (r.among, r.key, r.at) = (true, who, *at);
        true
''')
sub('''            r.among = self.is_one_of_many(h, m, of, id, r.dist, &seat);
            if r.among { return; }
''','''            let hook = r.at;
            let far = self.is_one_of_many(h, m, of, id, r, &seat);
            r.at = hook;
            if far { return; }
''')
sub('''            r.among = matches!(p.what, What::Head | What::Cube) && self.is_one_of_many(h, m, of, id, r.dist, &at);
            if r.among { return; }
''','''            r.among = false;
            if matches!(p.what, What::Head | What::Cube) && self.is_one_of_many(h, m, of, id, r, &at) { return; }
''')
# kept: every fourth picture
sub('''    fn keeps(&mut self, h: &Here, m: &mut Moment, st: St, n: u16, p: &Piece, r: &mut Rider) {
        self.lets_go(m.floor, r);
''','''    fn keeps(&mut self, h: &Here, m: &mut Moment, st: St, n: u16, p: &Piece, r: &mut Rider) {
        self.lets_go(m.floor, r);
        // (what lies on a shelf a dozen metres off lies there: three pictures out of four that is all there is to say)
        if r.among && r.fall.is_none() && r.asks.is_none() && (r.tick & 3) != 0 && self.many.stays(r.key) {
            r.tick = r.tick.wrapping_add(1);
            if let Some(id) = h.who(p) { m.cast.many.insert(id, h.room * r.at); }
            return;
        }
''')
sub('''            if still {
                let (dist, at) = (Vec3::from(at.translation).distance(m.eye), h.room.inverse() * at);
                let of = self.room_of(h, st);
                self.is_one_of_many(h, m, of, id, dist, &at);
            }
            return;
''','''            r.tick = r.tick.wrapping_add(1);
            r.among = false;
            if still {
                r.dist = Vec3::from(at.translation).distance(m.eye);
                let at = h.room.inverse() * at;
                let of = self.room_of(h, st);
                self.is_one_of_many(h, m, of, id, r, &at);
            }
            return;
''')
sub('''        r.among = far && self.many.far(key, of, || look, &(at * own), m.floor);
        if r.among {
''','''        r.among = far && self.many.far(key, of, || look, &(at * own), m.floor);
        r.key = key;
        if r.among {
''')
# far parts: nothing sways that nobody can see swaying
sub('''    due: Vec<bool>,
''','''    due: Vec<bool>,
    /// and is it near enough for one to see whether what hangs there sways?
    close: Vec<bool>,
''')
sub('''            let every = if far < 6.0 || q.used.is_empty() { 1 } else if far < 14.0 { 2 } else { 3 };
            (beat + i) % every == 0
        })).collect();
''','''            let every = if far < 6.0 || q.used.is_empty() { 1 } else if far < 14.0 { 2 } else { 3 };
            (beat + i) % every == 0
        })).collect();
        self.close = self.parts.iter().map(|p| p.as_ref().is_some_and(|p| (p.lo - own).max(own - p.hi).max(Vec3::ZERO).length() < 14.0)).collect();
''')
sub('''                let sway = Quat::from_rotation_x(stir(*s * 0.7 + m.clock * 0.4, t as u64) * 0.05) * Quat::from_rotation_z(stir(*s * 0.9 + m.clock * 0.3, t as u64 + 9) * 0.05);
''','''                let sway = if close { Quat::from_rotation_x(stir(*s * 0.7 + m.clock * 0.4, t as u64) * 0.05) * Quat::from_rotation_z(stir(*s * 0.9 + m.clock * 0.3, t as u64 + 9) * 0.05) } else { Quat::IDENTITY };
''')
sub('''            between(w.long(), w.pitch, self.runs.past(t as Tr, w.pitch), taken.get(&(t as Tr)).unwrap_or(&none), &mut v);
''','''            between(w.long(), w.pitch, self.runs.past(t as Tr, w.pitch), taken.get(&(t as Tr)).unwrap_or(&none), &mut v);
            let close = self.close.get(y.of[t] as usize) == Some(&true);
''')
sub('''                    let from = if g.full { &f.shut } else { &f.open };
                    for (b, rest) in from.iter().enumerate() {
                        // (what hangs from the way itself stays upright; everything on it leans)
                        let at = if b == 0 && o.per > 1 { g.at * *rest } else { g.at * pivot(o.what) * Affine3A::from_quat(g.lean) * pivot(o.what).inverse() * *rest };
''','''                    let from = if g.full { &f.shut } else { &f.open };
                    let leans = if g.lean == Quat::IDENTITY { g.at } else { g.at * pivot(o.what) * Affine3A::from_quat(g.lean) * pivot(o.what).inverse() };
                    for (b, rest) in from.iter().enumerate() {
                        // (what hangs from the way itself stays upright; everything on it leans)
                        let at = if b == 0 && o.per > 1 { g.at * *rest } else { leans * *rest };
''')
open(p,'w').write(s)
