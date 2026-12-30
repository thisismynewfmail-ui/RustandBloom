import sys
L='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/bloom_core/src/life/'
def edit(name, pairs):
    p=L+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('mill/ledger.rs',[
 ("""            It::Ware(_) => (d.what, d.some, d.on, d.walks, d.has) = (What::Ware, false, false, false, 0),
            It::Frame => {}""","""            It::Ware(_) => (d.what, d.some, d.on, d.walks, d.has) = (What::Ware, false, false, false, 0),
            // (at a table it is the clockwork that says whether something is being made there, or whether it is made)
            It::Work(w) => {
                let head = self.people.get(w.who as usize).filter(|q| w.who != 0 && q.alive()).and_then(|q| q.droid.as_deref()).map(|b| b.head);
                (d.some, d.on, d.walks) = (head.is_some(), w.who != 0 && self.p(w.who).wakeful(), false);
                (d.has, d.grams) = (w.has(), w.grams() + head.map_or(0, |h| grams(h.mass())));
                if let Some(c) = &w.chair { (d.cm, d.grade) = (c.limb.model().build.tall as u16, c.limb.grade); }
            }
            It::Frame => {}"""),
 ("""            It::Block(x) => x.iter().flat_map(|x| x.all()).filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),""","""            It::Block(x) => x.iter().flat_map(|x| x.all()).filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),
            It::Work(w) => w.chair.iter().flat_map(|x| x.all()).chain(&w.parts).chain(&w.spare).filter_map(|l| known(l.seed)).chain([c.docket.lot]).collect(),"""),
])
edit('mill/look.rs',[
 ("""            It::Ware(w) => Seen::Ware(Arc::new(w.clone())),
        }""","""            It::Ware(w) => Seen::Ware(Arc::new(w.clone())),
            // (at a table for two: whoever looks on; and if there is nobody, what sits there. All that lies between them is in `Look::tables`)
            It::Work(w) => if w.who != 0 { Seen::Soul(w.who) } else { w.chair.map_or(Seen::Empty, Seen::Part) },
        }"""),
 ("""    pub next: Vec<(St, f32)>,
}

/// What somebody has done last""","""    pub next: Vec<(St, f32)>,
    /// in a great house: every table at which something is being made, by the token that it goes by; what that is, and what sits there and lies there
    pub tables: Vec<(Tok, &'static str, Arc<super::roads::Table>)>,
    /// what the machine with the little doors has to show: which of its lamps are amber, green and red; how many are about who can speak, and what time it is (`station::Now::show`)
    pub show: [u32; 4],
}

/// What somebody has done last"""),
])
edit('mill/shop.rs',[
 ("""        Ware::Grafted { .. } => vec![],
    }
}""","""        // (what has a number on it is handed over at Pickup, and is a thing only from then on)
        Ware::Grafted { .. } | Ware::Made { .. } => vec![],
        Ware::Weighed(l) => vec![Stack::new(match l.of { Bulk::Wire => WIRE, Bulk::Oil => OIL, _ => SCRAP }, (l.grams / 1000).clamp(1, 64) as u16)],
    }
}"""),
 ("""                Ware::Ingot(b) | Ware::Weight(b) | Ware::Blank(b) | Ware::Hook(b) => ("metal",""","""                Ware::Made { no, .. } => ("made", self.page(*no).map_or(String::new(), |w| super::wishes::a(&w.kind)), self.page(*no).map_or(String::new(), |w| w.ware().card.to_string()), self.soul_of(*no).unwrap_or(0)),
                Ware::Weighed(b) => ("metal", b.of.name().to_string(), format!("{:.0} kilos.", b.grams as f32 / 1000.0), 0),
                Ware::Ingot(b) | Ware::Weight(b) | Ware::Blank(b) | Ware::Hook(b) => ("metal","""),
 ("""            It::Frame => ("odds", "a frame".into(), String::new(), 0),""","""            It::Frame | It::Work(_) => ("odds", "a frame".into(), String::new(), 0),"""),
 ("""                Ware::Grafted { who, .. } => self.p(*who).droid.as_deref().map_or(10.0, |d| d.worth() * 0.7 + 12.0),
            },
            It::Frame => 9.0,""","""                Ware::Grafted { who, .. } => self.p(*who).droid.as_deref().map_or(10.0, |d| d.worth() * 0.7 + 12.0),
                Ware::Made { no, .. } => self.page(*no).map_or(9.0, |w| self.fee_for(w.ware().id, w.grade) * super::pickup::WINDOW),
                Ware::Weighed(l) => kilo(l, 0.4),
            },
            It::Frame | It::Work(_) => 9.0,"""),
 ("""                    It::Frame => return Err("That belongs to the house.".into()),""","""                    It::Frame | It::Work(_) => return Err("That belongs to the house.".into()),"""),
 ("""pub const BOARDS: [&str; 8] = ["parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds"];""","""pub const BOARDS: [&str; 9] = ["parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds", "made"];"""),
 ("""    /// something out of the works, by the number of its ticket
    Ticket(u32),
}""","""    /// something out of the works, by the number of its ticket
    Ticket(u32),
    /// something that somebody has been made into, or a part of somebody: it stands in the window of Pickup until four, and this is the number on it
    Made(u32),
}"""),
 ("""    /// which board it is under: "parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds\"""","""    /// which board it is under: "parts", "heads", "whole", "cubes", "plates", "metal", "clothes", "odds", "made\""""),
 ("""        for o in self.works.mills.at(l).into_iter().flat_map(|m| m.store.iter()) { v.push(self.stall_of(o)); }""","""        for o in self.works.mills.at(l).into_iter().flat_map(|m| m.store.iter()) { v.push(self.stall_of(o)); }
        // ---- and by the street, in a great house, what has been made that day and nobody has ordered: until four
        for (_, _, no, coins) in self.in_the_window(l) {
            let Some(w) = self.page(no) else { continue };
            let who = self.soul_of(no).unwrap_or(0);
            v.push(Stall { what: Goods::Made(no), board: "made", name: super::wishes::a(&w.kind), words: w.ware().card.to_string(), lot: w.lot, coins, who, was: if who == 0 { w.of } else { 0 } });
        }"""),
 ("""                return Ok(Dealt { head: id, ..dealt(&s) });
            }
            Goods::Ticket(no) => {""","""                return Ok(Dealt { head: id, ..dealt(&s) });
            }
            // (the arm fetches it: it is theirs when it lies on the counter)
            Goods::Made(no) => { let bill = self.buys_out_of_the_window(l, by, no)?; return Ok(Dealt { bill, ..dealt(&s) }); }
            Goods::Ticket(no) => {"""),
])
edit('mill/bargain.rs',[
 ("""    match g { Goods::Part(n) => n as i64, Goods::Somebody(n) => n as i64 | 1 << 40, Goods::Ticket(n) => n as i64 | 1 << 41 }""","""    match g { Goods::Part(n) => n as i64, Goods::Somebody(n) => n as i64 | 1 << 40, Goods::Ticket(n) => n as i64 | 1 << 41, Goods::Made(n) => n as i64 | 1 << 42 }"""),
 ("""                Goods::Somebody(_) => None,
            };
            let kg = match s.what {""","""                Goods::Somebody(_) | Goods::Made(_) => None,
            };
            let kg = match s.what {
                Goods::Made(no) => self.soc.page(no).map_or(0.0, |w| w.parts.iter().map(|x| x.mass()).sum()),"""),
 ("""            (Goods::Somebody(id), None) => v.push(format!("Nobody has written down where {} is from.", self.p(id).given)),""","""            (Goods::Somebody(id), None) => v.push(format!("Nobody has written down where {} is from.", self.p(id).given)),
            // (in the window of Pickup: who that is, what they were that week, and until when)
            (Goods::Made(no), _) => if let Some(w) = self.page(no) {
                match self.soul_of(no) {
                    Some(id) => {
                        let q = self.p(id);
                        v.push(format!("{} is in it, and is awake.", q.given).replace(", and is awake", if q.wakeful() { ", and is awake" } else { "" }));
                        if w.times > 0 { v.push(format!("{} has been something else before: {}.", q.given, if w.times == 1 { "once".into() } else { format!("{} times", times(w.times as u32)) })); }
                    }
                    None => v.push(if w.of != 0 { format!("It was a part of {}. There is nobody in it.", self.p(w.of).given) } else { "Hands of the house. There is nobody in it.".into() }),
                }
                v.push("It stands there until four.".into());
            },"""),
 ("""        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.5 });
        if d.head != 0 {""","""        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.5 });
        if let Goods::Made(_) = what { return Ok(format!("It is put by for you: {}. The arm fetches it.", the(&s.stall.name))); }
        if d.head != 0 {"""),
 ("""    /// to be had back
    Keep,
}""","""    /// to be had back
    Keep,
    /// to be made into something: what, stands on the green sheet (`wishes.rs`)
    Make,
}"""),
 ("""        if how == Way::Keep && ticks.keep == 0 {""","""        // (nobody is kept there who is only kept; and what is to be made of somebody is written down on a sheet of its own)
        if how == Way::Make { return Err("Then it is the green one. What are they to be?".into()); }
        if how == Way::Keep && self.soc.makes_things(l) { return Err("They do not keep anybody here. They make things.".into()); }
        if how == Way::Keep && ticks.keep == 0 {"""),
 ("""            Way::Trade(_) => String::new(),
        };""","""            Way::Trade(_) | Way::Make => String::new(),
        };"""),
 ("""            Way::Keep => return Err("Parts are not kept. They are sold, or they are left.".into()),""","""            Way::Keep => return Err("Parts are not kept. They are sold, or they are left.".into()),
            Way::Make => return Err("Then it is the green one. What is it to be?".into()),"""),
 ("""fn the(n: &str) -> String {""","""pub(super) fn the(n: &str) -> String {"""),
])
edit('mill/touch.rs',[
 ("""            It::Soul(_) | It::Pair(..) => return None,
            It::Part(x) => {""","""            It::Soul(_) | It::Pair(..) => return None,
            // (whoever looks on is somebody, and one speaks to them; and if there is nobody it is a table with something on it)
            It::Work(w) => { if w.who != 0 { return None; } Touch { name: format!("{}, half made", super::wishes::a(&c.how)), sub: whose(c.lot), verbs: vec![], stack: None } }
            It::Part(x) => {"""),
 ("""                    Ware::Grafted { who, .. } => format!("{}, potted", self.soc.p(*who).given),""","""                    Ware::Grafted { who, .. } => format!("{}, potted", self.soc.p(*who).given),
                    Ware::Made { no, .. } => self.soc.page(*no).map_or("something".into(), |w| format!("{}{}", super::wishes::a(&w.kind), if w.plate.is_empty() { String::new() } else { format!(": {}", w.plate) })),
                    Ware::Weighed(b) => b.of.name().to_string(),"""),
])
edit('mill/own_hands.rs',[
 ("Ware::Grafted { .. } => \"somebody, potted\", _ => \"iron\" }.into(); }","Ware::Grafted { .. } => \"somebody, potted\", Ware::Made { no, .. } => self.page(*no).map_or(\"something\", |w| w.ware().name), Ware::Weighed(b) => b.of.name(), _ => \"iron\" }.into(); }"),
 ("""            It::Frame => c.name = "an empty frame".into(),""","""            It::Frame => c.name = if d.what == What::Table { "an empty table" } else { "an empty frame" }.into(),
            // (at a table for two: whoever looks on, and what it is to be)
            It::Work(w) => {
                let what = super::wishes::a(&d.how);
                c.name = if w.who != 0 { given(w.who) } else { what.clone() };
                c.on = w.who != 0 && self.p(w.who).wakeful();
                c.state = if w.who != 0 { format!("is to be {what}, or a part of {} is", super::desk::pronouns(self.p(w.who))[1]) } else { "half made, and nobody looks on".into() };
                c.lump = w.chair;
            }"""),
 ("Counter::Intake => g.st(\"weigh\"), Counter::Tally => g.st(\"tally\"),","Counter::Intake => super::great_house::named(g, \"weigh\")?, Counter::Tally => g.find(\"tally\")?, Counter::Pickup => g.find(\"pickup\")?,"),
 ("""    Intake, Store(&'static str), Tally,
}""","""    Intake, Store(&'static str), Tally,
    /// the little doors by the street, in a great house
    Pickup,
}"""),
 ("""Counter::Store(_) => "works_store", Counter::Tally => "works_tally" }""","""Counter::Store(_) => "works_store", Counter::Tally => "works_tally", Counter::Pickup => "works_pickup" }"""),
 ("""Counter::Store(_) => Verb::Sift, Counter::Tally => Verb::Study }""","""Counter::Store(_) | Counter::Pickup => Verb::Sift, Counter::Tally => Verb::Study }"""),
 ("""            None => { let s = g.st(match what { What::Frame => "hang", What::Head => "vault", _ => "yard" }); m.works.keep(s, t, None); }""","""            None => if let Some(s) = super::great_house::named(g, match what { What::Frame => "hang", What::Head | What::Table | What::Work | What::Ware => "vault", _ => "yard" }) { m.works.keep(s, t, None); }"""),
])
edit('mill/copies.rs',[
 ("""        m.works.flow.kept(g.st("vault")).filter_map""","""        // (in a great house it is she who hands things over at the little doors, and knows where everybody is)
        let Some(wall) = g.find("vault") else { return g.find("pickup").map(|s| m.runs_it(s)).filter(|i| *i != 0) };
        m.works.flow.kept(wall).filter_map"""),
])
edit('mill/wall.rs',[
 ("""        let trunks = m.works.flow.kept(g.st("pegs")).any(""","""        let trunks = g.find("pegs").is_some_and(|pegs| m.works.flow.kept(pegs).any("""),
 ("""x.limb.grade >= 1 && x.limb.model().gear.legs()));
        Some(Card {""","""x.limb.grade >= 1 && x.limb.model().gear.legs())));
        Some(Card {"""),
 ("""        let speed = 0.33;
        // ---- how long they are at what they are at just now""","""        let speed = 0.33;
        if g.gears.is_some() { return self.what_comes_in_a_great_one(m, g, t); }
        // ---- how long they are at what they are at just now"""),
 ("""    static ALL: [[OnceLock<f32>; 64]; 2] = [const { [const { OnceLock::new() }; 64] }; 2];
    *ALL[house.min(1) as usize][(s as usize).min(63)]""","""    static ALL: [[OnceLock<f32>; 256]; plan::HOUSES as usize] = [const { [const { OnceLock::new() }; 256] }; plan::HOUSES as usize];
    *ALL[house.min(plan::HOUSES - 1) as usize][s as usize]"""),
 ("""    /// The drawing, as it is now: for whoever stands before the wall.""","""    /// The same in a great house. Of whoever is to become something it can be said to the minute: the Knife Edge, the boxes of their road, one after the other, the proving floor and the little door. Of everybody else only what they are at.
    fn what_comes_in_a_great_one(&self, m: &Mill, g: &Graph, t: &bloom_mill::flow::Token<Cargo>) -> Vec<Next> {
        use bloom_mill::plan_great_roads::{Made, ROADS};
        let d = &t.c.docket;
        let mut v = vec![];
        let mut next = |id: &str, name: String, secs: f32, last: bool| if let Some(s) = g.find(id) { v.push(Next { st: s, name, floor: g.posts[s as usize].floor, secs, last }); };
        let Some(made) = Made::by_id(&d.how).filter(|_| d.letter == Letter::M && d.errand == Errand::None && d.what != What::Ware) else { return v };
        let soon = m.works.ready_in(g, t.id);
        let Some(ready) = soon.first().map(|s| s.1 as f32 / 1000.0) else { return v };
        let road = &ROADS[(made.road - 1) as usize];
        let boxes = road.boxes.len();
        // (backwards from the door: so long it is from there, and so long from each box to the next)
        let from = |k: usize| (ready - 240.0 - 120.0 * (boxes - k) as f32).max(5.0);
        if d.what != What::Work { next("usher.a", "the Knife Edge".into(), (from(0) - 20.0).max(5.0), false); }
        for (k, b) in road.boxes.iter().enumerate().skip(d.at as usize) { if v_len(k, d.at) < 9 { next(b.station, station::by_id(g.find(b.station).map_or("", |s| g.posts[s as usize].make)).map_or(b.station, |m| m.name).to_string(), from(k), false); } }
        next("pickup", format!("Pickup, as {}", super::wishes::a(&d.how)), ready, soon.len() == 1);
        for (k, ms) in soon.iter().skip(1) { next("pickup", format!("and once more, as {}", super::wishes::a(k)), *ms as f32 / 1000.0, Some(k) == soon.last().map(|s| &s.0)); }
        v
    }

    /// The drawing, as it is now: for whoever stands before the wall."""),
 ("""            let sort = match d.what { What::Frame => Sort::Empty,""","""            let sort = match d.what { What::Frame | What::Table => Sort::Empty,"""),
])
p=L+'mill/wall.rs'; s=open(p).read(); s=s.replace("if v_len(k, d.at) < 9 { next(b.station,","{ next(b.station,"); open(p,'w').write(s)
edit('mill/slips.rs',[
 ("""        Step::CoatOff => "hat, coat and shoes off".into(),
    }""","""        Step::CoatOff => "hat, coat and shoes off".into(),
        Step::Begun(k) => format!("begun: is to be {}", super::wishes::a(k)),
        Step::Tried => "tried once, and will be tried again".into(),
        Step::Made(no, k) => format!("made into {}, number {no}", super::wishes::a(k)),
        Step::Ready(n, k) => format!("{} lies ready, {}", super::wishes::a(k), super::pickup::where_that_is(*n)),
    }"""),
 ("""        v.push("--".into());
        v.extend(ticked(&t.ticks));
        v.push("--".into());
        v.push("Keep this half. The other half is round their neck.".into());""","""        v.push("--".into());
        // (nothing is said there of what has been ordered but how far it has got)
        let made = self.works.mills.at(l).map_or(vec![], |m| m.orders.iter().filter(|o| o.no == t.order && t.order != 0).flat_map(|o| &o.things).map(super::wishes::as_it_stands).collect::<Vec<_>>());
        if t.order != 0 {
            v.push(if made.is_empty() { "To be: nothing any more. It has been fetched, or it stands in the window, or it could not be made.".into() } else { "To be:".into() });
            v.extend(made);
            v.push("--".into());
            v.push("Keep this half. The other half is on the counter by the street.".into());
            v.push("Whoever shows it is handed what lies there. After a fortnight it stands in the window, and this is a piece of paper.".into());
            return v;
        }
        v.extend(ticked(&t.ticks));
        v.push("--".into());
        v.push("Keep this half. The other half is round their neck.".into());"""),
])
edit('mill/desk.rs',[
 ("""    /// it is part of the house now
    Built,""","""    /// it is part of the house now
    Built,
    /// they have been made into something: it lies at Pickup, or somebody has it
    Made,"""),
 ("""        let Some(tok) = m.token_of(t.who) else {
            // (on the shelves, where anybody can see them; or gone out by the door)""","""        // (whoever has been made into something is that, wherever it is)
        if let Some(w) = self.made_into(t.who) {
            let here = m.works.flow.toks.iter().find(|k| self.number_on(&k.c.it) == w.no);
            let is = format!("is {} now", super::wishes::a(&w.kind));
            return found(Still::Made, match here.map(|k| k.at) { Some(Where::Kept(_, n)) => format!("{is}; it lies at Pickup, {}", super::pickup::where_that_is(n)), Some(_) => format!("{is}; it is on its way to Pickup"), None => format!("{is}, and is not here any more") }, None);
        }
        let Some(tok) = m.token_of(t.who) else {
            // (on the shelves, where anybody can see them; or gone out by the door)"""),
 ("""        let g = self.works.mills.plans.get(&l);
        let at = m.works.flow.get(tok).map(|t| t.at);""","""        let g = self.works.mills.plans.get(&l);
        // (something has been begun of which they are a part, and nobody has them back any more; and until then it is two coins less than was paid)
        if let Some(o) = m.orders.iter().find(|o| o.no == t.order && t.order != 0) {
            let of = o.things.last().map_or(String::new(), |x| super::wishes::a(&x.kind));
            return if o.things.iter().any(|x| x.come >= super::wishes::Come::Begun) { found(Still::Hangs, format!("it has been begun: is to be {of}"), None) } else { found(Still::Hangs, format!("{left}; is to be {of}, and it has not been begun"), Some(0.0)) };
        }
        let table = m.works.flow.get(tok).is_some_and(|k| k.c.docket.what == bloom_mill::works::What::Work);
        if table { return found(Still::Hangs, "at a table for two; it has been begun".into(), None); }
        let at = m.works.flow.get(tok).map(|t| t.at);"""),
 ("""        let Some(price) = f.costs.filter(|_| !matches!(f.still, Still::Ended | Still::Went | Still::Built)) else { return Err(f) };
        // (they stand in the hall yet""","""        let Some(price) = f.costs.filter(|_| !matches!(f.still, Still::Ended | Still::Went | Still::Built | Still::Made)) else { return Err(f) };
        // (somebody has ordered something that is to be made of them, and thinks better of it: `wishes.rs`)
        if self.works.mills.at(l).is_some_and(|m| m.orders.iter().any(|o| o.what == Errand::Made && o.lot == f.lot)) { return self.thinks_better_before_the_cut(by, l, who).map(|back| -back).map_err(|_| f); }
        // (they stand in the hall yet"""),
])
edit('wrought/whereis.rs',[
 ("""pub enum Carrier<'a> { Stack(&'a mut Stack), Coat(&'a mut Garment), Wheels(&'a mut Vehicle) }""","""pub enum Carrier<'a> {
    Stack(&'a mut Stack), Coat(&'a mut Garment), Wheels(&'a mut Vehicle),
    /// it lies behind a little door at the works, and is not a thing in anybody's bag yet: only its number, and which row it belongs to
    Bare(&'a mut u32),
}"""),
 ("""Carrier::Wheels(v) => v.wrought }
    }
    pub fn item(&self)""","""Carrier::Wheels(v) => v.wrought, Carrier::Bare(n) => **n }
    }
    pub fn item(&self)"""),
 ("""Carrier::Wheels(_) => 0 }
    }""","""Carrier::Wheels(_) | Carrier::Bare(_) => 0 }
    }"""),
 ("""            Carrier::Wheels(v) => v.wrought = no,
        }""","""            Carrier::Wheels(v) => v.wrought = no,
            Carrier::Bare(n) => **n = no,
        }"""),
 ("""                if let It::Ware(Cargo::Goods(v)) = it { v.iter_mut().for_each(|s| f(Where::Works(*l), Carrier::Stack(s))) }""","""                match it {
                    It::Ware(Cargo::Goods(v)) => v.iter_mut().for_each(|s| f(Where::Works(*l), Carrier::Stack(s))),
                    It::Ware(Cargo::Made { no, .. }) => f(Where::Works(*l), Carrier::Bare(no)),
                    _ => {}
                }"""),
])
print('ok')
