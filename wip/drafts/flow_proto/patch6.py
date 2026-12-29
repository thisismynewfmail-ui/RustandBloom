f=open('src/flow.rs').read()
def rep(a,b,n=1):
    global f
    assert a in f, a[:100]
    f=f.replace(a,b) if n==0 else f.replace(a,b,n)
# ---- the way to a door from any switch: the shortest
rep("""        for (i, t) in tracks.iter().enumerate() { if let (End::Node(n), End::At(s)) = (t.from, t.to) { way[n as usize][s as usize] = i as Tr; } }""",
"""        for s in 0..posts.len() {
            // (from the door backwards: how many metres it is from each switch, and by which way one sets out)
            let mut far = vec![u64::MAX; nodes as usize];
            loop {
                let mut better = false;
                for (i, t) in tracks.iter().enumerate() {
                    let End::Node(a) = t.from else { continue };
                    let rest = match t.to { End::At(q) => if q as usize == s { 0 } else { continue }, End::Node(b) => if far[b as usize] == u64::MAX { continue } else { far[b as usize] } };
                    let d = rest + t.um as u64;
                    if d < far[a as usize] { (far[a as usize], way[a as usize][s], better) = (d, i as Tr, true); }
                }
                if !better { break; }
            }
        }""")
rep("    pub fn room(&self, g: &Graph, t: Tr) -> bool { let l = &self.lanes[t as usize]; l.q.len() + (l.owed as usize) < g.tracks[t as usize].cap as usize }",
"""    pub fn room(&self, g: &Graph, t: Tr) -> bool { let l = &self.lanes[t as usize]; l.q.len() + (l.owed as usize) < g.tracks[t as usize].cap as usize }
    /// Is its beginning clear? Whoever was set down last has got a pitch along it.
    pub fn clear(&self, g: &Graph, t: Tr) -> bool { let t = t as usize; self.lanes[t].q.last().is_none_or(|q| q.1 >= g.tracks[t].pitch.min(g.tracks[t].um)) }
    /// How long until it is.
    fn clears(&self, g: &Graph, t: usize) -> Option<Ms> { let q = self.lanes[t].q.last()?; let w = &g.tracks[t]; let p = w.pitch.min(w.um); (q.1 < p && self.moves(g, t)).then(|| ((p - q.1) as u64).div_ceil(w.mm_s as u64)) }""")
rep("if to as usize == i || !self.room(g, to) { continue; }","if to as usize == i || !self.room(g, to) || !self.clear(g, to) { continue; }")
rep("let to = if side != 255 && self.room(g, side) { side } else { g.on[n as usize] };","let to = if side != 255 && self.room(g, side) { side } else { g.on[n as usize] };\n                let to = if to == 255 { side } else { to };")
rep("""                self.put(id, to);
                went = true;""","""                self.put(id, to);
                self.out.push_back(Hap::Past(id, n));
                went = true;""")
rep("pub enum Hap { Beat, Door(Tok, St), Idle(St),","pub enum Hap { Beat, /** gone past a switch: whoever hangs there has seen what is at it */ Past(Tok, u8), /** at the door, and somebody else is within */ Door(Tok, St), Idle(St),")
# a job that is over is told of when its ways out are clear
rep("if r.t >= r.long { r.over = true; self.out.push_back(Hap::Over(s as St)); }","if r.t >= r.long { r.over = true; self.posts[s].told = false; }")
rep("pub struct Post { pub run: Option<Run>, pub halt: bool, pub asked: bool,","pub struct Post { pub run: Option<Run>, pub halt: bool, pub asked: bool, /** that it is over has been said */ pub told: bool,")
rep("            // ---- a door with somebody at it, and nobody within","""            // ---- whoever is done with is let out as soon as the ways out are clear
            for s in 0..self.posts.len() {
                if self.posts[s].run.as_ref().is_some_and(|r| r.over) && !self.posts[s].told && g.out_of(s as St).all(|t| self.lanes[t as usize].owed == 0 || self.clear(g, t)) { self.posts[s].told = true; self.out.push_back(Hap::Over(s as St)); }
            }
            if !self.out.is_empty() { continue; }
            // ---- a door with somebody at it, and nobody within""")
rep("""            if let Some((_, s)) = l.q.first().filter(|_| self.moves(g, i)) { let t = &g.tracks[i]; if *s < t.um { dt = dt.min(((t.um - s) as u64).div_ceil(t.mm_s as u64)); } }""",
"""            if let Some((_, s)) = l.q.first().filter(|_| self.moves(g, i)) { let t = &g.tracks[i]; if *s < t.um { dt = dt.min(((t.um - s) as u64).div_ceil(t.mm_s as u64)); } }
            if let Some(n) = self.clears(g, i) { dt = dt.min(n.max(1)); }""")
# checks: every switch has a way on or leads only to doors
rep("""        for n in 0..self.nodes { if self.on[n as usize] == 255 { bad.push(format!("switch {n} has no way on")); } }""","""        for n in 0..self.nodes { if self.on[n as usize] == 255 { bad.push(format!("switch {n} has no way on")); } if !self.tracks.iter().any(|t| t.to == End::Node(n)) { bad.push(format!("nothing ever gets to switch {n}")); } }""")
open('src/flow.rs','w').write(f)

s=open('src/main.rs').read()
def rp(a,b,n=1):
    global s
    assert a in s, a[:100]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
a=s.index("    // ---- in\n"); b=s.index("    // ---- heads\n")
s=s[:a]+"""    // ---- in
    w("in", 'l', st("intake"), st("strip"), 9.0, 0.5, 3);
    w("tip", 'h', st("cart"), st("hopper"), 30.0, 9.0, 12);
    w("c-h", 'l', st("cart"), st("hang"), 12.0, 0.5, 3);
    w("h-up", 'l', st("hang"), st("store"), 12.0, 0.5, 2);
    w("s-w", 'r', st("strip"), st("wash"), 5.0, 0.35, 2);
    w("w-h", 'r', st("wash"), st("hang"), 5.0, 0.35, 2);
    w("h-s", 'r', st("hang"), st("sorter"), 9.0, 0.35, 3);
    w("goods", 'l', st("strip"), st("store"), 9.0, 0.4, 4);
    w("rags", 'h', st("strip"), st("baler"), 40.0, 9.0, 6);
    w("s-cups", 'c', st("strip"), st("reader"), 24.0, 0.4, 20);
    // ---- the ring: J7 -> S14 -> J14 -> S40 -> J40 -> foot -> S7 -> J7
    w("r1", 'r', n(0), n(1), 40.0, 0.25, 60);
    w("r2", 'r', n(1), n(2), 10.0, 0.25, 60);
    w("r3", 'r', n(2), n(3), 116.0, 0.25, 60);
    w("r4", 'r', n(3), n(4), 10.0, 0.25, 60);
    w("r5", 'r', n(4), n(5), 36.0, 0.25, 60);
    w("r6", 'r', n(5), n(6), 176.0, 0.50, 90);
    w("r7", 'r', n(6), n(0), 10.0, 0.25, 6);
    // ---- the loop on -7: past the hanging-up, and the sorting machine
    w("7a", 'r', n(6), n(7), 8.0, 0.30, 4);
    w("7b", 'r', n(7), n(8), 9.0, 0.30, 4);
    w("7c", 'r', n(8), n(0), 7.0, 0.30, 3);
    w("7-h", 'r', n(7), st("hang"), 13.0, 0.35, 6);
    w("7-d", 'r', n(7), st("hang"), 6.0, 0.35, 2);
    w("7-s", 'r', n(8), st("sorter"), 6.0, 0.35, 2);
    w("s-0", 'r', st("sorter"), n(0), 6.0, 0.35, 2);
    // ---- the loop on -14: past two bays, the head cutter, the drain
    w("14a", 'r', n(1), n(9), 6.0, 0.30, 3);
    w("14b", 'r', n(9), n(10), 8.0, 0.30, 4);
    w("14c", 'r', n(10), n(11), 8.0, 0.30, 4);
    w("14d", 'r', n(11), n(12), 8.0, 0.30, 4);
    w("14e", 'r', n(12), n(2), 8.0, 0.30, 4);
    w("14-l1", 'r', n(9), st("limber1"), 5.0, 0.35, 2);
    w("14-l2", 'r', n(10), st("limber2"), 5.0, 0.35, 2);
    w("14-h", 'r', n(11), st("header"), 5.0, 0.35, 2);
    w("14-d", 'r', n(12), st("drain"), 5.0, 0.35, 2);
    w("l1-o", 'r', st("limber1"), n(10), 6.0, 0.35, 2);
    w("l2-o", 'r', st("limber2"), n(11), 6.0, 0.35, 2);
    w("h-o", 'r', st("header"), n(12), 6.0, 0.35, 2);
    w("d-o", 'r', st("drain"), n(2), 8.0, 0.35, 2);
    w("h-d", 'r', st("header"), st("drain"), 7.0, 0.35, 2);
    w("d-u", 'r', st("drain"), st("unwind"), 6.0, 0.35, 2);
    w("d-t", 'b', st("drain"), st("tester"), 8.0, 0.30, 4);
    // ---- the loop on -40: past the cube, the plate, the shredder
    w("40a", 'r', n(3), n(13), 8.0, 0.30, 4);
    w("40b", 'r', n(13), n(14), 9.0, 0.30, 4);
    w("40c", 'r', n(14), n(15), 9.0, 0.30, 4);
    w("40d", 'r', n(15), n(4), 8.0, 0.30, 4);
    w("40-c", 'r', n(13), st("cuber"), 6.0, 0.35, 2);
    w("40-p", 'r', n(14), st("platen"), 6.0, 0.35, 2);
    w("40-x", 'r', n(15), st("shredder"), 6.0, 0.35, 2);
    w("c-o", 'r', st("cuber"), n(14), 6.0, 0.35, 2);
    w("p-o", 'r', st("platen"), n(15), 6.0, 0.35, 2);
    w("x-o", 'r', st("shredder"), n(4), 6.0, 0.35, 2);
"""+s[b:]
rp('Graph::new(posts, t, 7, &["r1", "r2", "r3", "r4", "r5", "r6", "r7"], circuit)','Graph::new(posts, t, 16, &["r1", "r2", "r3", "r4", "r5", "r6", "r7", "7b", "7c", "14b", "14c", "14d", "14e", "40b", "40c", "40d"], circuit)')
rp('["r1", "r2", "r3", "r4", "r5", "r6"].iter().map','["r1", "r3", "r5", "r6"].iter().map')
# names that have changed
rp('by(self, "6-d")','by(self, "7-d")'); rp('by(self, "6-h")','by(self, "7-h")')
rp('self.free("6-h", 1)','self.free("7-h", 1)'); rp('&[("h-up", 1), ("6-h", 1)]','&[("h-up", 1), ("7-h", 1)]')
s=s.replace('self.g.tr("6-h")','self.g.tr("7-h")').replace('self.g.tr("6-d")','self.g.tr("7-d")')
rp('("l1-h", "l1-t")','("l1-o", "l1-t")'); rp('("l2-h", "l2-t")','("l2-o", "l2-t")')
rp('"limber1" => go(self, id, "l1-h", None),','"limber1" => { let h = self.g.st("header"); go(self, id, "l1-o", Some(h)) }')
rp('"limber2" => go(self, id, "l2-h", None),','"limber2" => { let h = self.g.st("header"); go(self, id, "l2-o", Some(h)) }')
s=s.replace('self.free("h-1", 1)','self.free("h-o", 1)').replace('("h-1", 1)','("h-o", 1)').replace('self.g.tr("h-1")','self.g.tr("h-o")')
s=s.replace('let to = if soul { "d-1" }','let to = if soul { "d-o" }').replace('go(self, id, "d-1", Some(c))','go(self, id, "d-o", Some(c))')
s=s.replace('by(self, "4-c")','by(self, "40-c")').replace('by(self, "4-x")','by(self, "40-x")')
s=s.replace('self.free("c-5", 1)','self.free("c-o", 1)').replace('("c-5", 1)','("c-o", 1)').replace('"c-5"','"c-o"')
s=s.replace('self.free("p-5", 1)','self.free("p-o", 1)').replace('("p-5", 1)','("p-o", 1)').replace('"p-5"','"p-o"')
s=s.replace('self.free("x-5", 1)','self.free("x-o", 1)').replace('("x-5", 1)','("x-o", 1)').replace('self.g.tr("x-5")','self.g.tr("x-o")')
# frames from hang after taking down: spur 7-h begins at the switch; the frame goes back onto it from the bay
rp("Hap::Jammed(_) => self.note(\"stuck\", 1.0), Hap::Door(..) => {} }","Hap::Jammed(_) => self.note(\"stuck\", 1.0), Hap::Past(id, _) => { if !matches!(self.f.tok(id).c, Cargo::Frame) { self.note(\"past a switch\", 1.0) } } Hap::Door(..) => {} }")
rp('("the ring stands still for two hours", "r3"','("the ring stands still for two hours", "r1"')
open('src/main.rs','w').write(s)
