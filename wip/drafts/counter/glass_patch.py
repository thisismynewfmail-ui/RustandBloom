# the lines in the game that the bell cannot do without: it stays turned to the door for an hour, and it has to be wound every second day
f='/home/user/RustandBloom/rust/crates/bloom_core/src/life/doing.rs'
s=open(f).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n, (s.count(a), a[:140])
    s=s.replace(a,b)
rep("""    /// until when a lamp has looked after whoever that was, and when it is next looked round in all this
""","""    /// how far round a glass has turned to the door that somebody went out by, in degrees, and until when it stays like that; and the day on which one was last wound
    towards: FxHashMap<u32, (f32, f64)>,
    wound: FxHashMap<u32, i64>,
    /// until when a lamp has looked after whoever that was, and when it is next looked round in all this
""")
rep("""        now.retain_mut(|u| { let end = u.doing.t >= u.doing.long; if end { over.append(&mut u.moved) } !end });
        self.heads.busy.now = now;
""","""        let mut glass = vec![];
        now.retain_mut(|u| { let end = u.doing.t >= u.doing.long; if end { over.append(&mut u.moved); if u.doing.kind == p::HEAD_BELL { glass.push(u.doing) } } !end });
        self.heads.busy.now = now;
        for d in glass { self.the_glass_has(&d) }
""")
rep("""                p::HEAD_SHELF => self.heads.busy.forward.get(&prop).copied().unwrap_or(0.0),
                p::WAKING_FRAME =>""","""                p::HEAD_SHELF => self.heads.busy.forward.get(&prop).copied().unwrap_or(0.0),
                p::HEAD_BELL => self.how_the_glass_stands(prop),
                p::WAKING_FRAME =>""")
rep("""    /// begun again, the first place in the ones, the second in the tens, the third in the hundreds.
    pub fn how_they_stand(""","""    /// begun again, the first place in the ones, the second in the tens, the third in the hundreds. A glass: how far it has turned to a door, in degrees, or that it has run down.
    pub fn how_they_stand(""")
rep("""    fn how_they_feel(&self, a: &Live) -> Mind {
""","""    /// How a glass stands ([`bloom_mill::station::head_bell`]): it has been wound within two days, or it has run down; and for an hour after it has seen something it is turned to the door.
    fn how_the_glass_stands(&self, prop: u32) -> f32 {
        let day = (self.soc.clock.t / crate::time::DAY).floor() as i64;
        // (of those that nobody has wound since the world was opened every fourth stands still)
        if self.heads.busy.wound.get(&prop).map_or(prop % 4 == 3, |d| day - d >= 2) { return head_bell::RUN_DOWN }
        self.heads.busy.towards.get(&prop).filter(|t| self.soc.clock.t < t.1).map_or(0.0, |t| t.0)
    }
    /// Something that a glass was about is over: it stays as it has turned, or it goes again.
    fn the_glass_has(&mut self, d: &Doing) {
        match d.what {
            "witness" => { self.heads.busy.towards.insert(d.prop, (head_bell::bearing(d.job.at), self.soc.clock.t + 3600.0)); }
            "wind" => { self.heads.busy.wound.insert(d.prop, (self.soc.clock.t / crate::time::DAY).floor() as i64); }
            "in" | "out" | "torn" => { self.heads.busy.towards.remove(&d.prop); }
            _ => {}
        }
    }
    fn how_they_feel(&self, a: &Live) -> Mind {
""")
rep("""            kind: if make == "rack" {""","""            kind: if make == "bell" { head_bell::stood(self.how_the_glass_stands(q.id)) } else if make == "rack" {""")
rep("""if guest && k == 0 { "guest" } else if grown && lives(a.id) && a.rng.chance(0.3) { "wind" }""","""if guest && k == 0 { "guest" } else if grown && lives(a.id) && (self.how_the_glass_stands(q.id) >= head_bell::RUN_DOWN || a.rng.chance(0.3)) { "wind" }""")
rep("use bloom_mill::station::{self, Job, Make, Mind, Now, Spec};","use bloom_mill::station::{self, head_bell, Job, Make, Mind, Now, Spec};")
open(f,'w').write(s)
print("doing.rs")
