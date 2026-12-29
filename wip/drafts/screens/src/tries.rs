
// ------------------------------------------------------------------------------------------ for whoever goes from desk to desk with a list, and tries every lever there is

/// What could stand at a gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// somebody; who is off; who has neither arms nor legs any more; who has one arm less; who is over two metres
    Whole, Off, Bare, OneArm, Big,
    /// only their head; and one that is off
    Head, HeadOff,
    /// an arm, a trunk, somebody who is half a metre each way
    Arm, Trunk, Cube,
    /// iron, by the hundredweight; and the same, white
    Iron, Hot,
}
/// What there has to be at a station so that a lever of it is good for something: what it is; by which way it has come (`in`: to its gate; `kept`: it is there already); what it has been fetched for,
/// and under which letter.
type Needs = (Sort, &'static str, Errand, Letter);

/// All that has to come together for one of them. Nothing: the house does that when it has the time, and it is about nobody.
fn needs(post: &str, option: &str) -> Vec<Needs> {
    use {Errand as E, Letter as L, Sort::*};
    let (none, up) = ((E::None, L::None), (E::Owner, L::K));
    let one = |w: Sort, way: &'static str, (e, l): (E, L)| vec![(w, way, e, l)];
    let so = |n: usize, w: Sort, way: &'static str, (e, l): (E, L)| vec![(w, way, e, l); n];
    match (post.split('.').next().unwrap_or(post), option) {
        ("weigh", "back") => one(Whole, "receive.weigh", up),
        ("receive", "back") => one(Whole, "hang.receive", up),
        ("receive", "floor") => one(Big, "weigh.receive", none),
        ("receive", _) => one(Whole, "weigh.receive", none),
        ("hang" | "strip", "down" | "return") => one(Whole, "in", up),
        ("hang", "basket") => one(Bare, "receive.hang", none),
        ("hang", _) => one(Whole, "receive.hang", none),
        ("gills", "polish") => one(Whole, "in", (E::Store, L::W)),
        ("strip" | "sorter" | "gills" | "interview" | "undoer" | "pull", _) => one(Whole, "in", none),
        ("header", "rejoin") => vec![(Trunk, "in", E::Rejoin, L::A), (Head, "cup.header", E::Rejoin, L::H)],
        ("header", _) => one(Whole, "in", (E::None, L::H)),
        ("drain" | "lamps", "fill") | ("unwind", "rewind") => one(Whole, "in", up),
        ("drain", "give") => so(2, Whole, "in", none),
        ("drain" | "lamps" | "unwind", _) => one(Whole, "in", none),
        ("quiet", "wake" | "tell") => one(HeadOff, "in", none),
        ("vault", "put") => one(Head, "in", none),
        ("vault", "fetch") => one(Head, "in", (E::Store, L::H)),
        ("vault", _) => vec![],
        ("copyist", _) => one(Head, "in", (E::Copy, L::H)),
        ("graft", _) => one(Head, "in", (E::Graft, L::H)),
        ("headline" | "exam" | "wipe" | "quiet", _) => one(Head, "in", none),
        ("scullery", _) => one(Arm, "parts.wash", none),
        ("rebuild", "own" | "odd") => vec![(Head, "cup.rebuild", E::Rebuild, L::H), (Trunk, "pegs.rebuild", E::Rebuild, L::A), (Arm, "pegs.rebuild", E::Rebuild, L::A)],
        ("rebuild", "limb") => vec![(OneArm, "in", E::Rebuild, L::K), (Arm, "pegs.rebuild", E::Rebuild, L::A)],
        ("rebuild", _) => one(Whole, "in", (E::None, L::S)),
        ("hopper", "gulp") => one(Whole, "in", (E::Hopper, L::X)),
        ("hopper", "bolt") => so(6, Iron, "kept", none),
        ("hopper", "pick") => one(Arm, "kept", none),
        ("jaws", "feed") => one(Iron, "hopper.jaws", none),
        ("jaws", "crack") => one(Big, "in", (E::Jaws, L::X)),
        ("jaws", _) => one(Whole, "in", (E::Jaws, L::X)),
        ("shredder", "load") => one(Iron, "hopper.shredder", none),
        ("shredder", _) => one(Whole, "in", (E::Shredder, L::X)),
        ("cuber", "bits") => so(5, Arm, "belt.cuber", none),
        ("cuber", "pair") => so(2, Whole, "in", (E::Cuber, L::C)),
        ("cuber", _) => one(Whole, "in", (E::Cuber, L::C)),
        ("mangle", "sheet") => one(Hot, "cast.mangle", none),
        ("mangle", "limbs") => so(3, Arm, "belt.mangle", none),
        ("mangle", _) => one(Whole, "in", (E::Mangle, L::C)),
        ("book", "bust") => vec![(Bare, "in", E::Book, L::X), (Hot, "ladle.book", E::None, L::None)],
        ("book", "likeness") => vec![(Whole, "in", E::Book, L::X), (Hot, "ladle.book", E::None, L::None)],
        ("book", _) => one(Hot, "ladle.book", none),
        ("stacker", "fetch") => one(Cube, "kept", (E::Store, L::C)),
        ("stacker", "yard") => one(Cube, "kept", (E::Yard, L::C)),
        ("stacker", "fire") => one(Cube, "kept", (E::Furnace, L::C)),
        ("stacker", _) => one(Cube, "cuber.stacker", none),
        ("magnet", "one" | "keep") => one(Cube, "kept", none),
        ("magnet", "grab") => so(2, Iron, "kept", none),
        ("furnace", "bell") => so(3, Iron, "magnet.furnace", none),
        ("furnace", "tap") => so(4, Hot, "kept", none),
        ("furnace", "door" | "turn") => one(Whole, "in", (E::Furnace, L::D)),
        ("ladle", "likeness") => vec![(Hot, "furnace.ladle", E::None, L::None), (Whole, "in.book", E::Book, L::X)],
        ("ladle", _) => one(Hot, "furnace.ladle", none),
        ("cast", _) => one(Hot, "ladle.cast", none),
        ("forge", "egg") => one(Head, "drop.forge", (E::Forge, L::H)),
        ("forge", "hoop") => one(Cube, "stacker.forge", (E::Forge, L::C)),
        ("forge", "true") => one(Arm, "pegs.forge", (E::Forge, L::A)),
        ("forge", _) => one(Hot, "cast.forge", none),
        _ => vec![],
    }
}

impl Stage {
    /// Somebody, or something, such as a lever is meant for stands at the gate of its station from now on: made for it, with a number, a page and a docket as they would have by the time they came
    /// there, on the way by which they would have come. The house does nothing there by itself for a minute. For whoever tries the levers one after the other (`drill_desks.gd`, `counters.rs`); nobody
    /// comes into a town by it who is not in the works. `option`: the word of the lever. Who it is; nought: it is nobody. Err: why there is nobody.
    pub fn stands_at_the_gate(&mut self, l: Place, st: &str, option: &str) -> Result<Id, String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find(st) else { return Err("Nothing stands here that has a desk.".into()) };
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        m.works.flow.posts[s as usize].not_before = m.works.flow.now + 60_000;
        if m.works.flow.posts[s as usize].run.is_some() { m.works.flow.cut_short(s); return Err("It is at something, and lets go of it.".into()); }
        if self.soc.could_begin(l, &g, s).iter().any(|o| o.option == option) { return Ok(self.whoever_is_first(l, s).unwrap_or(0)); }
        let v = needs(st, option);
        if v.is_empty() { return Err("It does that by itself, when it has the time.".into()); }
        let first = self.soc.brings_to_it(l, &g, s, option, &v);
        if self.soc.could_begin(l, &g, s).iter().any(|o| o.option == option) { Ok(first) } else { Err(format!("Not even with {}.", v.iter().map(|n| format!("{:?}", n.0).to_lowercase()).collect::<Vec<_>>().join(" and "))) }
    }
}
impl Society {
    /// They are there: whoever stood in their way goes round once more.
    fn brings_to_it(&mut self, l: Place, g: &Graph, s: St, option: &str, v: &[Needs]) -> Id {
        for w in g.ways_in(s).collect::<Vec<_>>() { while let Some(t) = self.works.mills.at(l).and_then(|m| m.works.flow.first(g, w)) { self.stands_aside(l, g, t); } }
        self.works.mills.next_order += 1;
        let order = self.works.mills.next_order;
        let (mut who, mut behind) = (0, vec![]);
        for (k, (what, way, errand, letter)) in v.iter().enumerate() {
            let Some(it) = self.is_made_for_it(l, *what, option, (order as u64) << 8 | k as u64) else { continue };
            let Some(way) = (match *way { "kept" => Some(None), "in" => g.find_way(&format!("in.{}", g.posts[s as usize].id)).map(Some), w => g.find_way(w).map(Some) }) else { continue };
            let soul = Cargo { docket: Docket::default(), it: it.clone() }.who().unwrap_or(0);
            let mut d = Docket { what: if *what == Sort::Cube { What::Cube } else { What::default() }, letter: *letter, errand: *errand, begun: true, ..Docket::default() };
            if matches!(errand, Errand::Rebuild | Errand::Rejoin | Errand::Copy | Errand::Graft) { d.order = order; }
            if matches!(option, "one" | "back" | "works" | "out" | "two") && matches!(g.posts[s as usize].make, "undoer" | "wipe" | "graft") || g.posts[s as usize].id == "copyist" { d.how = option.into(); }
            self.reads_the_scales(&it, &mut d);
            d.framed = way.is_some_and(|w| g.ways[w as usize].kind == bloom_mill::flow::Kind::Rail || g.ways[w as usize].id == "in.furnace") && matches!(d.what, What::Body | What::Trunk);
            d.lot = if soul != 0 { self.opens_a_page(l, soul, 0, "stands there to be tried", 0.0) } else { self.works.mills.next_lot += 1; self.works.mills.next_lot };
            // (of whoever is to have back what was theirs it is their own)
            if option == "own" && k > 0 { if let Some(m) = self.works.mills.at(l) { d.lot = m.page_of(who).map_or(d.lot, |t| t.no); } }
            let Some(m) = self.works.mills.at_mut(l) else { return who };
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            if d.framed { as_if_sent(m, g.posts[s as usize].id, &mut d); }
            let lot = d.lot;
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
            match way {
                Some(w) => {
                    // (one behind the other, as far apart as they hang)
                    let n = behind.iter().filter(|x| **x == w).count() as u32;
                    behind.push(w);
                    let q = &g.ways[w as usize];
                    m.works.flow.put_at(t, w, q.um.saturating_sub(q.pitch * n));
                }
                // (whoever is meant is the first of all who are kept there)
                None => {
                    let at = k as u16;
                    if let Some(o) = m.works.flow.kept(s).find(|x| x.0 == at).map(|x| x.1.id) { let n = m.works.flow.free_place(s); m.works.flow.tok_mut(o).at = Where::Kept(s, n); }
                    m.works.keep(s, t, Some(at));
                }
            }
            if soul != 0 {
                if let Some(p) = m.lots.iter_mut().rev().find(|p| p.who == soul) { p.no = lot; }
                m.inside_mut(soul, 0.0);
                self.is_there_now(l, t);
                if who == 0 { who = soul; }
            }
        }
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.nudge(s); }
        who
    }
    /// Whoever hangs before a gate goes round once more, a head is put on the wall, and whatever is nobody lies in the yard.
    fn stands_aside(&mut self, l: Place, g: &Graph, t: Tok) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some((framed, what)) = m.works.docket(t).map(|d| (d.framed || d.what == What::Frame, d.what)) else { return };
        let f = &m.works.flow;
        let way = framed.then(|| (0..g.ways.len() as Tr).find(|w| { let q = &g.ways[*w as usize]; q.main && q.kind == bloom_mill::flow::Kind::Rail && f.room(g, *w) && f.clear(g, *w) })).flatten();
        match way {
            Some(w) => { m.works.flow.put(t, w); m.works.flow.tok_mut(t).to = None; }
            None => { let s = g.st(match what { What::Frame => "hang", What::Head => "vault", _ => "yard" }); m.works.keep(s, t, None); }
        }
        self.is_there_now(l, t);
    }
    /// One of that sort. Nobody has ever seen them before.
    fn is_made_for_it(&mut self, l: Place, what: Sort, option: &str, no: u64) -> Option<It> {
        let iron = |hot: bool, kg: u32| Some(It::Load(Load { of: super::Bulk::Metal, grams: kg * 1000, lots: vec![], hot }));
        match what {
            Sort::Iron => return iron(false, 24),
            Sort::Hot => return iron(true, 100),
            Sort::Trunk | Sort::Arm => {
                let mut x = (0..12).map(|k| self.a_body_of_nobodys(l, no << 4 | k)).find(|x| x.on[0].is_some() && x.limb.grade >= 2)?;
                if what == Sort::Trunk { x.limb.grade = x.limb.grade.max(4); return Some(It::Part(x)); }
                return Some(It::Part(Lump::from(crate::droid::Limb { grade: if option == "true" { 2 } else { 4 }, ..x.on[0]? })));
            }
            _ => {}
        }
        let (at, culture) = (self.entry(l), self.land.towns.get(l.0 as usize)?.culture);
        let class = if what == Sort::Big { Class::Labor } else { [Class::Nandroid, Class::Basic, Class::Fembot][no as usize % 3] };
        let mut one = |model: Option<u8>| self.make_android(&Draft { model, ..Draft::new(class, Role::None, l.0, culture) }, at);
        let mut id = one(None);
        if what == Sort::Big { for k in 0..12 { if self.p(id).droid.as_deref().is_some_and(|d| d.tall() > 2.05 || d.mass() > 160.0) { break; } self.kill(id, 0, "was not large enough"); id = self.make_android(&Draft { model: Some(k), ..Draft::new(class, Role::None, l.0, culture) }, at); } }
        self.leave_post(id);
        self.drop_errand(id);
        let q = self.p_mut(id);
        q.home = Some(crate::life::person::Post { town: l.0, lot: l.1, spot: u16::MAX });
        let d = q.droid.as_deref_mut()?;
        (d.owner, d.firm, d.price) = (0, Some(l), None);
        let gone: &[Seat] = match what { Sort::Head | Sort::HeadOff => &[Seat::Torso], Sort::Bare => &Seat::LIMBS, Sort::OneArm => &[Seat::ArmL], _ => &[] };
        for x in gone { d.take(*x); }
        // (whoever is to be rinsed has been somewhere)
        for x in Seat::ALL { if let Some(x) = d.limb_mut(x) { x.soil = [7; 4]; } }
        q.refitted();
        if matches!(what, Sort::Off | Sort::HeadOff) { self.switch_android(id, false, 0); }
        if what == Sort::Cube { self.is_pressed(id, 0, crate::life::works::Leave::Dark, crate::droid::pressed::How::Cube, Vec3::ZERO, 0.4, no as u32, None); }
        Some(It::Soul(id))
    }
}
/// What would be written on somebody's docket by the time they are called to such a station: no bay takes anybody in who has no business there, and they would only be sent on.
fn as_if_sent(m: &Mill, post: &'static str, d: &mut Docket) {
    let (lot, clips, letter, errand) = (d.lot, d.clips, d.letter, d.errand);
    let before: &[&str] = match post { "strip" => &["weigh", "receive", "hang"], "sorter" => &["weigh", "receive", "hang", "strip"], _ => &["weigh", "receive", "hang", "strip", "sorter"] };
    let letters: &[Letter] = if matches!(post, "strip" | "sorter") { &[Letter::None] } else if letter != Letter::None { &[letter] } else { &[Letter::A, Letter::H, Letter::B, Letter::C] };
    for done in [&[][..], &["interview"], &["interview", "undoer"], &["interview", "header"], &["interview", "header", "undoer", "pull"], &["interview", "header", "drain"], &["interview", "header", "drain", "lamps"], &["interview", "gills", "header", "drain", "lamps", "undoer"]] {
        if done.contains(&post.split('.').next().unwrap_or(post)) { continue; }
        for x in letters {
            for k in 0..24 {
                (d.lot, d.clips, d.letter) = (lot + k, clips, *x);
                for c in before.iter().chain(done) { d.clip(c); }
                if errand != Errand::None || m.works.next_for(d).contains(&post) { return; }
            }
        }
    }
}
