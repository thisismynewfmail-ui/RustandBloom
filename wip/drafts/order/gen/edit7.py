import sys
R='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='bloom_core/src/life/mill/'
edit(W+'wishes.rs',[
 ("""    // ------------------------------------------------------------- signed
""","""    /// What it would look like, made of them, for whoever draws the sheet: a page that is made up for it, and that nobody keeps.
    pub fn as_it_would_be(&self, l: Place, s: &Stuff, part: Option<&Lump>, kind: &str, shape: u8) -> Option<crate::droid::wrought::Drawn> {
        use crate::body::wardrobe::Slot;
        let w = ware(kind)?;
        let packed = |c: crate::color::Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let q = self.people.get(s.who as usize).filter(|_| s.who != 0);
        let (parts, head) = match q.and_then(|q| q.droid.as_deref()) { Some(d) => (taken_for(w, d), Some(d.head)), None => (part?.all().copied().collect(), None) };
        let cloth = q.and_then(|q| q.wear.get(Slot::Jacket).or(q.wear.get(Slot::OuterTop))).map_or([0x4A5A78, 0x2E3440], |g| [packed(g.a), packed(g.b)]);
        let (hair, iris) = self.colours_of(s.who, head.as_ref());
        let feels = if w.awake() && s.who != 0 { self.beads(s.who).iter().take(crate::life::wrought::BEADS as usize).map(|b| (b.feel * 100.0).clamp(-100.0, 100.0) as i8).collect() } else { vec![] };
        let page = crate::life::wrought::Wrought {
            kind: w.id.into(), of: s.who, who: if w.awake() { s.who } else { 0 }, head, parts: parts.into_iter().take(5).collect(), pose: crate::life::wrought::pose_of(w.id), cloth, hair, iris, feels, beads: if w.awake() { (1 << crate::life::wrought::BEADS) - 1 } else { 0 },
            plate: q.map_or(String::new(), |q| q.given.clone()), keeps: true, steel: self.is_the_black_house(l), set: 2, grade: 4, ..Default::default()
        };
        Some(crate::droid::wrought::Drawn { shape, ..page.drawn(crate::droid::wrought::WHOLE) })
    }

    // ------------------------------------------------------------- signed
"""),
])
edit(W+'roads.rs',[
 ("""/// What is made there of a docket: the row of the roads.""","""impl Society {
    /// What lies on the cloth of such a table, as far as it has got: for whoever draws it. (`kind`: what it is to be.)
    pub fn drawn_on_the_cloth(&self, l: Place, w: &Table, kind: &str) -> Option<crate::droid::wrought::Drawn> {
        let k = ware(kind)?;
        let head = self.people.get(w.who as usize).filter(|_| w.who != 0).and_then(|q| q.droid.as_deref()).map(|d| d.head);
        let (hair, iris) = self.colours_of(w.who, head.as_ref());
        let page = crate::life::wrought::Wrought {
            kind: k.id.into(), of: w.of, who: if k.awake() { w.who } else { 0 }, head, parts: w.parts.iter().take(5).copied().collect(), pose: crate::life::wrought::pose_of(k.id), cloth: w.cloth, hair, iris, notes: w.seed,
            beads: if k.awake() { (1 << crate::life::wrought::BEADS) - 1 } else { 0 }, steel: self.is_the_black_house(l), set: 2, grade: 4, ..Default::default()
        };
        Some(page.drawn(w.step))
    }
}

/// What is made there of a docket: the row of the roads."""),
])
edit('bloom_core/src/life/wrought/mod.rs',[
 ("    fn colours_of(&self, id: Id, head: Option<&Limb>) -> (u32, u32) {","    pub(in crate::life) fn colours_of(&self, id: Id, head: Option<&Limb>) -> (u32, u32) {"),
])
# ---- the bridge
edit('bloom_godot/src/works_pages.rs',[
 ("use bloom_core::life::mill::own_hands::{Caller, Counter, Desk, JAM};","use bloom_core::life::mill::own_hands::{Caller, Counter, Desk, JAM};\nuse bloom_core::life::mill::pickup::{self, where_that_is};"),
 ("use bloom_core::life::mill::wall::{By, Card, GROUNDS};","use bloom_core::life::mill::wall::{By, Card, GROUNDS};\nuse bloom_core::life::mill::wishes::{self, as_it_stands, Come, Wished, TICKS};"),
 ("/// What a page calls a thing in the Store: `part:17`, `who:204`, `no:3`.","/// What a page calls a thing in the Store: `part:17`, `who:204`, `no:3`; and what stands in the window of Pickup `made:12`."),
 ("""Goods::Ticket(n) => format!("no:{n}") }
}""","""Goods::Ticket(n) => format!("no:{n}"), Goods::Made(n) => format!("made:{n}") }
}"""),
 ("""Some(match a { "part" => Goods::Part(n), "who" => Goods::Somebody(n), "no" => Goods::Ticket(n), _ => return None })""","""Some(match a { "part" => Goods::Part(n), "who" => Goods::Somebody(n), "no" => Goods::Ticket(n), "made" => Goods::Made(n), _ => return None })"""),
 ("""Still::Built => "built", Still::Went""","""Still::Built => "built", Still::Made => "made", Still::Went"""),
 ("""    let story: PackedStringArray = s.story.iter()""","""    // (in the window: the thing itself, and not whoever is in it)
    if let Goods::Made(no) = q.what { d = good_dict(st, no); }
    let story: PackedStringArray = s.story.iter()"""),
 ("""let names = ["Arms and legs", "Heads", "Whole ones", "Cubes", "Plates", "By the kilo", "Clothes", "Odds and ends"];""","""let names = ["Arms and legs", "Heads", "Whole ones", "Cubes", "Plates", "By the kilo", "Clothes", "Odds and ends", "In the window"];"""),
 ("""            d.extend_dictionary(&vdict! { "house" => m.house as i64, "with" => &with, "newer" => &newer,""","""            // (in a great house they make things; and there nobody is kept who is only kept)
            d.set("makes", plan::is_great(m.house));
            d.extend_dictionary(&vdict! { "house" => m.house as i64, "with" => &with, "newer" => &newer,"""),
 ("""    /// The form is signed. `o`: `who` or `slot`; `how` (`sell trade leave keep`), `new` for a trade; what is ticked (`off days unseen whole keep`), and `why`. Comes back: `word`, or `said coins lot new`.""","""    /// The form is signed. `o`: `who` or `slot`; `how` (`sell trade leave keep make`), `new` for a trade; what is ticked (`off days unseen whole keep`), and `why`; and what stands on the green sheet, for `make` (`works_sum`). Comes back:
    /// `word`, or `said coins lot new`."""),
 ("""        match self.stage(|st| st.gives_there(lot_of(lot), what, how, ticks, why)) {""","""        let green = (t("how") == "make").then(|| wished(&o));
        match self.stage(|st| if let Some(w) = &green { st.signs_the_green_sheet(lot_of(lot), what, w, why) } else { st.gives_there(lot_of(lot), what, how, ticks, why) }) {"""),
 ("""    /// One of the sheets off the pile.
    #[func]
    fn works_dues(""","""    /// The green sheet, for whoever is on the scales (`who`), or for something in the bag (`slot`), as long as nothing is signed: `name`, `why` they cannot become anything, what the clerk would make of them (`clerk`, `clerk_says`), `cut`, in how
    /// many minutes the first cut is made, `round`, what one thing more takes, the `ticks`, the `tabs`, and the `things`: each with `id name card fee takes grade awake arms why says minutes over look`. It is asked for when somebody else is
    /// chosen, or something else of what is over (`more`), and not three times a second.
    #[func]
    fn works_wishes(&self, lot: Vector2i, who: i64, slot: i64, more: PackedStringArray) -> VarDictionary {
        let l = lot_of(lot);
        let what = if who > 0 { Brought::Who(who as Id) } else { Brought::Slot(slot.max(0) as usize) };
        let more: Vec<String> = more.as_slice().iter().map(|s| s.to_string()).collect();
        self.stage(|st| {
            let Some(s) = st.wishes_there(l, what, &more) else { return VarDictionary::new() };
            let part = if let Brought::Slot(i) = what { st.soc.p(PLAYER).bag.slots.get(i).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_deref()).copied() } else { None };
            let mut d = st.soc.people.get(s.who as usize).filter(|_| s.who != 0).and_then(|q| q.droid.as_deref()).map_or_else(VarDictionary::new, |b| { let mut d = head_dict(b); d.set("tall", b.tall()); d });
            let things: VarArray = s.rows.iter().map(|r| {
                let over: VarArray = r.over.iter().map(|o| vdict! { "id" => o.0, "name" => bloom_core::life::wrought::wares::ware(o.0).map_or(o.0, |w| w.name), "fee" => bloom_core::life::wrought::wares::ware(o.0).map_or(0.0, |w| w.fee), "why" => o.1.err().unwrap_or("") }.to_variant()).collect();
                let takes: PackedInt32Array = r.takes.iter().map(|f| *f as i32).collect::<Vec<_>>().into();
                let look = st.soc.as_it_would_be(l, &s.stuff, part.as_ref(), r.ware.id, 0).filter(|_| crate::goods::has_a_shape(r.ware)).map_or(0, |q| crate::goods::note(&q));
                vdict! {
                    "id" => r.ware.id, "name" => r.ware.name, "tab" => wishes::TABS.iter().position(|t| t.0 == r.ware.line).unwrap_or(0) as i64, "card" => r.ware.card, "fee" => r.fee, "takes" => &takes, "grade" => r.grade as i64, "awake" => r.ware.awake(),
                    "arms" => r.could.unwrap_or(0) as i64, "why" => r.could.err().unwrap_or(""), "says" => r.says, "minutes" => r.minutes, "over" => &over, "look" => look,
                    "does" => bloom_core::life::wrought::uses::as_good_as(r.ware, r.grade).as_str(), "is" => r.ware.is, "weapon" => matches!(r.ware.goes, bloom_core::life::wrought::wares::Goes::Arm(_)),
                }.to_variant()
            }).collect();
            let tabs: PackedStringArray = wishes::TABS.iter().map(|t| GString::from(t.1)).collect::<Vec<_>>().into();
            let [they, them, their] = st.soc.people.get(s.who as usize).filter(|_| s.who != 0).map_or(["it", "it", "its"], bloom_core::life::mill::desk::pronouns);
            let words = |t: &str| { let t = t.replace("{them}", them).replace("{their}", their); if let Some(r) = t.strip_prefix("{they}") { format!("{}{}{r}", they[..1].to_uppercase(), &they[1..]) } else { t.replace("{they}", they) } };
            let black = st.soc.works.mills.at(l).is_some_and(|m| plan::look(m.house) == plan::KURO);
            let ticks: VarArray = TICKS.iter().filter(|t| t.0 != "free" || black).map(|t| vdict! { "id" => t.0, "name" => words(t.1).as_str(), "coins" => t.2 }.to_variant()).collect();
            let fields: PackedStringArray = bloom_core::life::wrought::wares::FIELDS.iter().map(|f| GString::from(*f)).collect::<Vec<_>>().into();
            let clerk: PackedStringArray = wishes::CLERK.iter().map(|c| GString::from(&c.replace("her yourself", &format!("{them} yourself")).replace("She has one spine", &format!("{}{} has one spine", they[..1].to_uppercase(), &they[1..])))).collect::<Vec<_>>().into();
            d.extend_dictionary(&vdict! {
                "id" => s.who as i64, "name" => s.name.as_str(), "why" => s.why.as_deref().unwrap_or(""), "clerk" => s.clerk.0, "clerk_says" => s.clerk.1, "says" => &clerk, "any" => wishes::ANY[(s.who % 2) as usize], "cut" => s.cut, "round" => s.round,
                "things" => &things, "tabs" => &tabs, "ticks" => &ticks, "fields" => &fields, "has" => &vdict! { "left" => s.stuff.arms[0], "right" => s.stuff.arms[1], "back" => s.stuff.back, "shins" => s.stuff.shins, "head" => s.who != 0 },
                "coins" => st.soc.p(PLAYER).coins, "hour" => st.soc.clock.hour(), "pace" => st.soc.pace,
            }, true);
            d
        })
        .unwrap_or_default()
    }
    /// What it comes to as it stands on the sheet: `who` or `slot`, `kind shape more plate`, and what is ticked (`off myself keeps bare free`). `word`, why it cannot be; or `all`, what it costs, the `arms` of the house, and what is made, one
    /// after the other (`things`).
    #[func]
    fn works_sum(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let n = |k: &str| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let what = if n("who") > 0 { Brought::Who(n("who") as Id) } else { Brought::Slot(n("slot").max(0) as usize) };
        let w = wished(&o);
        match self.stage(|st| st.comes_to_there(lot_of(lot), what, &w)) {
            Some(Ok(b)) => {
                let things: PackedStringArray = b.things.iter().map(|t| GString::from(&t.0)).collect::<Vec<_>>().into();
                vdict! { "word" => "", "all" => b.all(), "arms" => b.arms as i64, "things" => &things }
            }
            Some(Err(e)) => vdict! { "word" => e.as_str(), "all" => 0.0, "arms" => 0 },
            None => vdict! { "word" => NOWHERE, "all" => 0.0, "arms" => 0 },
        }
    }

    // ------------------------------------------------------------- Pickup

    /// The little doors: what one has ordered there (`orders`: `order lot name what words come door where no minutes days ready half`), the `doors` as they stand (`n lamp what no who coins yours`), how many are about who can speak (`about`, and
    /// how many may be, `most`), and what one has with one that somebody could be taken out of (`within`).
    #[func]
    fn works_orders(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let Some(m) = st.soc.works.mills.at(l) else { return VarDictionary::new() };
            let halves: Vec<u32> = st.tickets_with_one().into_iter().map(|t| t.1).collect();
            let orders: VarArray = st.orders_there_of_yours(l).iter().map(|q| {
                let thing = wishes::Thing { kind: q.kind.clone(), come: q.come, door: q.door, ..Default::default() };
                let mut d = good_dict(st, q.no);
                d.extend_dictionary(&vdict! {
                    "order" => q.order as i64, "lot" => q.lot as i64, "name" => q.name.as_str(), "what" => wishes::a(&q.kind).as_str(), "kind" => q.kind.as_str(), "words" => as_it_stands(&thing).as_str(), "ready" => q.come == Come::Ready, "over" => q.come > Come::Ready,
                    "making" => matches!(q.come, Come::Begun | Come::Making(_) | Come::Tried), "door" => q.door as i64, "where" => if q.come == Come::Ready { where_that_is(q.door) } else { String::new() }.as_str(), "no" => q.no as i64, "minutes" => q.minutes, "days" => q.days,
                    "half" => q.lot == 0 || halves.contains(&q.lot),
                }, true);
                d.to_variant()
            }).collect();
            let doors: VarArray = st.doors_there(l).iter().map(|q| vdict! {
                "n" => q.n as i64, "lamp" => q.lamp as i64, "what" => if q.kind.is_empty() { String::new() } else { wishes::a(&q.kind) }.as_str(), "no" => q.no as i64, "who" => if q.who != 0 { st.soc.p(q.who).given.clone() } else { String::new() }.as_str(), "coins" => q.coins,
                "yours" => q.yours, "where" => where_that_is(q.n).as_str(),
            }.to_variant()).collect();
            let within: VarArray = st.soc.p(PLAYER).bag.iter().filter(|s| st.soc.soul_of(s.no()).is_some()).map(|s| { let mut d = good_dict(st, s.no()); d.set("name", st.soc.soul_of(s.no()).map_or(String::new(), |w| st.soc.p(w).given.clone()).as_str()); d.to_variant() }).collect();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! {
                "house" => m.house as i64, "orders" => &orders, "doors" => &doors, "within" => &within, "about" => (st.soc.shows_at_pickup(l)[3] & 0xFFFF) as i64, "most" => pickup::LICENCE as i64, "coins" => st.soc.p(PLAYER).coins, "hour" => st.soc.clock.hour(),
                "busy" => m.counter.iter().any(|c| c.by == PLAYER) || m.tasks.iter().any(|t| t.1.call.as_ref().is_some_and(|c| c.by == PLAYER)), "out_of_it" => pickup::OUT_OF_IT, "no_half" => pickup::NO_HALF,
            }, true);
            d
        })
        .unwrap_or_default()
    }
    /// One's half is laid on the counter, for that order; or (`look`) the door is only to be opened. `word`, or what is `said`.
    #[func]
    fn works_fetch(&self, lot: Vector2i, order: i64, look: bool) -> VarDictionary {
        answer(self.stage(|st| if look { st.looks_there(lot_of(lot), order.max(0) as u32) } else { st.fetches_there(lot_of(lot), order.max(0) as u32) }))
    }
    /// Whoever is in the thing with that number is taken out of it. `word`, or what is `said`, and what it has cost (`coins`).
    #[func]
    fn works_out_of_it(&self, lot: Vector2i, no: i64) -> VarDictionary {
        match self.stage(|st| st.has_them_taken_out(lot_of(lot), no.max(0) as u32)) {
            Some(Ok(r)) => vdict! { "word" => "", "said" => r.words.as_str(), "coins" => r.coins },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "said" => "", "coins" => 0.0 },
            None => vdict! { "word" => NOWHERE, "said" => "", "coins" => 0.0 },
        }
    }
    /// One of the sheets off the pile.
    #[func]
    fn works_dues("""),
 ("""fn st_of(st: &Stage, l: Place, at: Counter) -> &'static str {""","""/// Something with a number on it, as it lies in a square: under the name that its picture is asked for by (`look`), with what stands on its page.
fn good_dict(st: &Stage, no: u32) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some(s) = st.soc.goods_of(no, 0).first() { crate::goods::tell(&st.soc, s, &mut d); d.set("thing", &stack_dict(s)); } else if let Some(w) = st.soc.page(no) { d.extend_dictionary(&vdict! { "good" => w.ware().id, "no" => no as i64, "grade" => w.grade as i64, "awake" => w.who != 0 }, true); }
    d
}
/// What stands on the green sheet, as the page has it.
fn wished(o: &VarDictionary) -> Wished {
    let on = |k: &str| o.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
    let t = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
    let more = o.get("more").and_then(|v| v.try_to::<PackedStringArray>().ok()).map_or(vec![], |v| v.as_slice().iter().map(|s| s.to_string()).collect());
    Wished { kind: t("kind"), shape: o.get("shape").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0).clamp(0, 9) as u8, more, plate: t("plate"), keeps: on("keeps"), bare: on("bare"), off: on("off"), myself: on("myself"), free: on("free") }
}
fn st_of(st: &Stage, l: Place, at: Counter) -> &'static str {"""),
])
print('ok')
