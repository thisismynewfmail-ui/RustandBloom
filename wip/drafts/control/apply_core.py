#!/usr/bin/env python3
"""apply_core.py <root of a copy>: puts my hooks into the core and the bridge; every place has to be there exactly once, or it says which is not and leaves that file as it was."""
import sys,os
R=sys.argv[1]
M=R+'/rust/crates/bloom_core/src/life/mill/'
bad=0
def ed(p,pairs):
    global bad
    t=open(p).read(); ok=True
    for a,b in pairs:
        n=t.count(a)
        if b in t and n==0: continue
        if n!=1:
            print('NOT:',p.split('/')[-1],n,repr(a[:110])); ok=False; bad+=1; continue
        t=t.replace(a,b)
    if ok: open(p,'w').write(t)
ed(M+'mod.rs',[
 ('pub mod run;\n','pub mod run;\npub mod control;\npub mod board;\n'),
 ('pub enum Lever { Station(St), Way(Tr), Floor(i8), Mains(u8), All }','pub enum Lever {\n    Station(St), Way(Tr), Floor(i8), Mains(u8), All,\n    /// what goes all at once in a great house, by its place in a list that never changes (`control.rs`): a row or a road, a wheel, a ring; and the brake of the beam, on which all of that hangs\n    Gang(u8), Wheel(u8), Ring(u8), Brake,\n}'),
 ('''    #[serde(default, skip_serializing_if = "is_no_day")]
    pub four: i64,
}''','''    #[serde(default, skip_serializing_if = "is_no_day")]
    pub four: i64,
    /// what there is on the master desk of a great house: the paper, and what has been done from there in this shift (`control.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desk: Option<Box<control::Paper>>,
}'''),
 ('counter: vec![], four: 0,\n','counter: vec![], four: 0, desk: None,\n'),
 ('//! * `own_hands.rs`, `touch.rs`: what the player does there, at a desk, and with nothing but their own two hands;\n','//! * `own_hands.rs`, `touch.rs`: what the player does there, at a desk, and with nothing but their own two hands;\n//! * `control.rs`, `board.rs`: the master desk of a great house, from which one can have hold of all of it, and what stands on its tube;\n'),
])
ed(M+'routes.rs',[
 ('''        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let now = m.works.flow.now;
        if !m.pulls(what, stop) { return false; }''','''        let g = self.plan_at(l);
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let now = m.works.flow.now;
        if !m.pulls(g.as_deref(), what, stop) { return false; }'''),
 ('            m.pulls(what, false);\n','            m.pulls(Some(g), what, false);\n'),
 ('    fn pulls(&mut self, what: Lever, stop: bool) -> bool {\n','    fn pulls(&mut self, g: Option<&Graph>, what: Lever, stop: bool) -> bool {\n'),
 ('            Lever::All => f.power = if stop { 1 << circuit::FEED | 1 << circuit::CHUTES } else { u8::MAX },\n','            Lever::All => f.power = if stop { 1 << circuit::FEED | 1 << circuit::CHUTES } else { u8::MAX },\n            // (what goes all at once: `control.rs`)\n            Lever::Gang(_) | Lever::Wheel(_) | Lever::Ring(_) | Lever::Brake => return g.is_some_and(|g| self.pulls_all_of_it(g, what, stop)),\n'),
 ('        if m.stopped.is_empty() || awake == 0 { return; }\n        let v: Vec<(Lever, Id, Ms)>','        // (as long as somebody stands at the master desk nobody down there turns anything on again: they look up, and wait)\n        if m.stopped.is_empty() || awake == 0 || at_the_desk { return; }\n        let v: Vec<(Lever, Id, Ms)>'),
 ('        let awake = self.works.mills.at(l).map_or(0, |m| if m.unseen()','        let at_the_desk = self.works.mills.is_somebody_at_the_desk(l);\n        let awake = self.works.mills.at(l).map_or(0, |m| if m.unseen()'),
 ('''        self.is_out_of_it(id);
        let by = o.as_ref().map_or(0, |o| o.by);
        let at = self.entry(l);
''','''        self.is_out_of_it(id);
        // (whoever has been let go from the master desk goes out by the door, and nobody hands them over)
        if o.as_ref().is_some_and(|o| o.how == super::control::FREE) { self.walks_out_free(l, id); return; }
        let by = o.as_ref().map_or(0, |o| o.by);
        let at = self.entry(l);
'''),
])
ed(M+'run.rs',[
 ('        if post.make == "tally" { self.somebody_asks(l, g, s); return; }\n','        if post.make == "tally" { self.somebody_asks(l, g, s); return; }\n        if post.make == "control" { self.the_desk_shows(l, g, s); return; }\n'),
 ('        if g.gears.is_some() { self.comes_into_a_great_one(l, g); }\n','        if g.gears.is_some() { self.comes_into_a_great_one(l, g); self.the_desk_goes_on(l, g); }\n'),
 ('!matches!(post.make, "weigh" | "tally" | "vault" | "pickup")).then_some(p.long / 2);','!matches!(post.make, "weigh" | "tally" | "vault" | "pickup" | "control")).then_some(p.long / 2);'),
])
ed(M+'talk.rs',[
 ("        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s.when as i64, s.victim as i64, s.hands as i64, s.about.len() as i64, 0x5A1D]));\n","        // (whoever hangs over the master desk, and she who types there and says only what stands on the paper)\n        if make == \"control\" { return self.the_desk_speaks(l, s.st, s.who, s.about).map(|(who, text)| Spoken { who, to: 0, text, loud: 0.5 }); }\n        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s.when as i64, s.victim as i64, s.hands as i64, s.about.len() as i64, 0x5A1D]));\n"),
])
ed(M+'crew.rs',[
 ('        let at = has.or(own);\n','        // (or somebody has gone up to the cabin: `control.rs`)\n        let at = has.or_else(|| self.who_has_gone_up(l).filter(|u| u.0 == id).and_then(|_| g.find("control"))).or(own);\n'),
 ('        let (at, face) = (room.transform_point3(foot), room.transform_point3(q.spot([0.0, 1.75, -0.85])));\n','        let (foot, before) = if q.id == "control" { let (a, b) = super::control::AT_THE_WHEEL; (q.spot(a), q.spot(b)) } else { (foot, q.spot([0.0, 1.75, -0.85])) };\n        let (at, face) = (room.transform_point3(foot), room.transform_point3(before));\n'),
])
ed(M+'wall.rs',[('    fn is_where(&self, m: &Mill, g: &Graph,','    pub(super) fn is_where(&self, m: &Mill, g: &Graph,')])
ed(M+'look.rs',[
 ('    pub show: [u32; 4],\n}','    pub show: [u32; 4],\n    /// in a great house: how its master desk stands, and the last lines that have been typed there (`control.rs`)\n    pub desk: Option<Arc<super::control::Seen>>,\n}'),
 ('            tables, show, pulse: f.pulse,\n','            tables, show, pulse: f.pulse, desk: self.desk_seen(l),\n'),
 ('            "lamps" => (m.tank[Bulk::Charge as usize]','            // (the wheel of the beat: by its own hair, for nought says that nobody has been at it)\n            "control" => m.desk_stands(g).1.max(0.001),\n            "lamps" => (m.tank[Bulk::Charge as usize]'),
])
ed(M+'touch.rs',[
 ('''    pub fn of_the_works(&self, l: Place, tok: Tok) -> Option<Touch> {
''','''    pub fn of_the_works(&self, l: Place, tok: Tok) -> Option<Touch> {
        // (the front of a machine that one can stand to: `control.rs`)
        if tok >= super::control::FRONT { return self.the_front_of(l, tok); }
'''),
 ('''    pub fn takes_it_there(&mut self, l: Place, tok: Tok) -> Then {
''','''    pub fn takes_it_there(&mut self, l: Place, tok: Tok) -> Then {
        if let Some(t) = self.stands_to_the_front(l, tok) { return t; }
'''),
])
ed(M+'own_hands.rs',[
 ('''    pub(super) haggled: Vec<Haggled>,
}''','''    pub(super) haggled: Vec<Haggled>,
    /// whether somebody stands at the page of a master desk, and in which house; and what they have asked for there once already (`control.rs`)
    pub(super) up_there: Option<Place>,
    pub(super) twice: Vec<((Place, u8), f64)>,
    pub(super) much: Option<f32>,
}'''),
 ('        let mut o = o;\n        if g.posts[s as usize].id == "copyist" {\n','        let mut o = o;\n        // (how much at once, if it has been said at the master desk)\n        if let Some(v) = self.soc.works.mills.desks.much { o.much = Some(v); }\n        if g.posts[s as usize].id == "copyist" {\n'),
 ('''    /// the little doors by the street, in a great house
    Pickup,
}''','''    /// the little doors by the street, in a great house
    Pickup,
    /// and the desk over the middle of its hall, from which one has hold of all of it
    Control,
}'''),
 ('Counter::Pickup => "works_pickup" }','Counter::Pickup => "works_pickup", Counter::Control => "works_control" }'),
 ('match self { Counter::Desk(_) => Verb::Levers,','match self { Counter::Desk(_) | Counter::Control => Verb::Levers,'),
 ('"pickup" => Some(Counter::Pickup), _ => Some(Counter::Desk(s as St)) }','"pickup" => Some(Counter::Pickup), "control" => Some(Counter::Control), _ => Some(Counter::Desk(s as St)) }'),
 ('Counter::Pickup => g.find("pickup")?, Counter::Store(_) => return None };','Counter::Pickup => g.find("pickup")?, Counter::Control => g.find("control")?, Counter::Store(_) => return None };'),
 ('        if !self.creative && desk.is_some_and(|d| (d - self.you.pos).length() > REACH) { return Err("One would have to stand at it.".into()); }','        // (whoever stands at the master desk stands at all of them)\n        if !self.creative && desk.is_some_and(|d| (d - self.you.pos).length() > REACH) && !self.is_at_the_master_desk(l) { return Err("One would have to stand at it.".into()); }'),
 ('''    fn may_have_the_lever(&mut self, l: Place, s: St, about: &'static str) -> Result<(), String> {
''','''    fn may_have_the_lever(&mut self, l: Place, s: St, about: &'static str) -> Result<(), String> {
        if let Some(r) = self.asks_him_instead(l, s, about) { return r; }
'''),
 ('''        self.soc.prints_a_slip(l, s);
        let at = d.eye;
''','''        self.soc.prints_a_slip(l, s);
        self.from_up_there(l, s, Does::Set, &format!("SET GOING, {}", n.name.to_uppercase()));
        let at = d.eye;
'''),
 ('''        self.soc.has_the_lever_down(l, Lever::Station(s), on, PLAYER);
''','''        self.soc.has_the_lever_down(l, Lever::Station(s), on, PLAYER);
        self.from_up_there(l, s, if on { Does::Hold } else { Does::Go }, if on { "HELD" } else { "GOES ON" });
'''),
 ('''        self.soc.has_the_lever_down(l, Lever::Floor(floor), down, PLAYER);
''','''        self.soc.has_the_lever_down(l, Lever::Floor(floor), down, PLAYER);
        self.from_up_there(l, s, if down { Does::Hold } else { Does::Go }, if down { "THE WHOLE STOREY STANDS" } else { "THE STOREY GOES ON" });
'''),
 ('''                    if how == "back" { f.cut_short(s); }
                }
''','''                    if how == "back" { f.cut_short(s); }
                }
                self.from_up_there(l, s, Does::Go, "TURNED BACK, IT HAD STUCK");
'''),
 ('use super::bargain::Haggled;\n','use super::bargain::Haggled;\nuse super::control::Does;\n'),
])
G=R+'/rust/crates/bloom_godot/src/'
ed(G+'works_pages.rs',[('\nfn caller(st: &Stage, c: &Caller) -> VarDictionary {','\npub(crate) fn caller(st: &Stage, c: &Caller) -> VarDictionary {'),('\nfn desk(st: &Stage, q: &Desk) -> VarDictionary {','\npub(crate) fn desk(st: &Stage, q: &Desk) -> VarDictionary {')])
print('done' if not bad else f'{bad} places are not as they were')
