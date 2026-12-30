import sys
D='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/bloom_core/src/life/mill/'
def edit(name, pairs):
    p=D+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('deeds.rs',[
 ("match l { Letter::W | Letter::None => Letter::K as u8, l => l as u8 }","match l { Letter::W | Letter::M | Letter::None => Letter::K as u8, l => l as u8 }"),
 ("/// The letter as she shows it on her arch, where there are eight of them: whoever is to be sold as they are is kept.","/// The letter as she shows it on her arch, where there are eight of them: whoever is to be sold as they are is kept, and so is whoever is to become something."),
])
edit('routes.rs',[
 ("use super::{key, place_of, Arrival, Bulk, Cargo, Dial, Id, It, Lever, Load, Mill, Order, Place, Spot, Step, Ware, GATE};","use super::great_house::named;\nuse super::{key, place_of, Arrival, Bulk, Cargo, Dial, Id, It, Lever, Load, Mill, Order, Place, Spot, Step, Ware, GATE};"),
 ("""        let n = m.gate.iter().filter(|a| a.who != 0).position(|a| a.who == id).unwrap_or(0);
        let room = self.the_house_stands(l)?;
        let (x, z) = WAITS[(m.house == 1) as usize];""","""        let n = m.gate.iter().filter(|a| a.who != 0).position(|a| a.who == id).unwrap_or(0);
        if bloom_mill::plan::is_great(m.house) {
            // (before whichever of the two scales it is, four in a row, one behind the other)
            let lane = m.gate.iter().find(|a| a.who == id).is_some_and(|a| a.lane);
            let n = m.gate.iter().filter(|a| a.who != 0 && a.lane == lane).position(|a| a.who == id).unwrap_or(0);
            let room = self.room_of(l, self.works.mills.plans.get(&l)?.find(if lane { "weigh.b" } else { "weigh.a" })?)?;
            let at = Vec3::new(-1.3 + (n % 4) as f32 * 0.85, 0.0, 2.6 + (n / 4 % 4) as f32 * 0.8);
            return Some((room.transform_point3(at), yaw_of(room.transform_vector3(Vec3::NEG_Z))));
        }
        let room = self.the_house_stands(l)?;
        let (x, z) = WAITS[(m.house & 1) as usize];"""),
 ("""            if g.find_way("receive.weigh").is_some_and(|t| m.works.flow.first(g, t).is_some()) { return false; }
            let Some(a) = m.gate.first().cloned() else { return false };""","""            if g.find_way("receive.weigh").is_some_and(|t| m.works.flow.first(g, t).is_some()) { return false; }
            // (a great house has scales by the door, and others in the lane)
            let great = g.gears.is_some();
            let Some(k) = (if great { self.is_next_at_the_scales(l, g, s) } else { Some(0) }) else { return false };
            let Some(a) = m.gate.get(k).cloned() else { return false };"""),
 ("""                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(0); if let Some(n) = m.page_of(a.who).map(|t| t.no) { m.writes(n, now, Step::Missing); } }
                continue;""","""                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); if let Some(n) = m.page_of(a.who).map(|t| t.no) { m.writes(n, now, Step::Missing); } }
                continue;"""),
 ("""else if let Some(x) = a.what.first() { It::Part(*x) } else { if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(0); } continue };""","""else if let Some(x) = a.what.first() { It::Part(*x) } else { if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); } continue };"""),
 ("""            let mut d = Docket { letter: a.letter, clips: a.clips, what: if flat { What::Cube } else { What::default() }, ..Docket::default() };""","""            let mut d = Docket { letter: a.letter, clips: a.clips, what: if flat { What::Cube } else { What::default() }, order: a.order, how: a.how.clone(), more: a.more.clone(), ..Docket::default() };"""),
 ("""            if d.what == What::Cube {
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(0); }""","""            if d.what == What::Cube {
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); }"""),
 ("""            // (whoever stands on their own feet goes past the four behind the wall first, who take off them what they have with them)
            let way = match d.what {""","""            if great && matches!(d.what, What::Head | What::Limb | What::Trunk) {
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); }
                self.goes_past_the_scales(l, g, it, &a);
                continue;
            }
            // (whoever stands on their own feet goes past the four behind the wall first, who take off them what they have with them)
            let way = if great { if g.posts[s as usize].id == "weigh.b" { "slot.b" } else { "slot.a" } } else { match d.what {"""),
 ("""if a.who != 0 && d.goes_through_the_row() && g.find_way("weigh.porter").is_some() => "weigh.porter", _ => "weigh.receive" };""","""if a.who != 0 && d.goes_through_the_row() && g.find_way("weigh.porter").is_some() => "weigh.porter", _ => "weigh.receive" } };"""),
 ("""            if !m.works.flow.room(g, t) { return false; }
            m.gate.remove(0);
            let now = m.works.flow.now;""","""            if !m.works.flow.room(g, t) || great && !m.works.flow.clear(g, t) { return false; }
            m.gate.remove(k);
            let now = m.works.flow.now;"""),
 ("""        if let Some(s) = g.find("weigh") { self.weighs_somebody(l, g, s); }
        self.the_cart_comes(l, g);""","""        if let Some(s) = g.find("weigh") { self.weighs_somebody(l, g, s); }
        // (to a great house there come lorries: `great_house.rs`)
        if g.gears.is_none() { self.the_cart_comes(l, g); }"""),
 ("    fn a_lorry_comes(&mut self, l: Place, tag: u64, n: u8, read: bool) {","    pub(super) fn a_lorry_comes(&mut self, l: Place, tag: u64, n: u8, read: bool) {"),
 ("    fn falls_on(&mut self, l: Place, t: bloom_mill::flow::Tr, it: It, lot: u32) -> Tok {","    pub(super) fn falls_on(&mut self, l: Place, t: bloom_mill::flow::Tr, it: It, lot: u32) -> Tok {"),
 ("""        let (now, t) = (m.works.flow.now, self.clock.t);
        for o in m.orders.clone() {
            let Some(m) = self.works.mills.at(l) else { return };""","""        let (now, t) = (m.works.flow.now, self.clock.t);
        for o in m.orders.clone() {
            // (what is made of somebody is made of them and of nobody else: `wishes.rs`)
            if o.what == Errand::Made { self.is_still_being_made(l, &o); continue; }
            let Some(m) = self.works.mills.at(l) else { return };"""),
 ("""                Errand::Rebuild => self.finds_the_parts(l, g, &o),
                Errand::Store if o.part.is_some() => self.finds_a_part(l, g, &o),""","""                // (whoever is taken out of a thing in a great house is put together at Pickup's word, and out of a trunk that hangs there: `pickup.rs`)
                Errand::Rebuild if g.gears.is_some() => {}
                Errand::Rebuild => self.finds_the_parts(l, g, &o),
                Errand::Store if o.part.is_some() && g.gears.is_some() => self.finds_a_part_in_the_store(l, &o),
                Errand::Store if o.part.is_some() => self.finds_a_part(l, g, &o),"""),
 ("""        if o.lot != 0 { let who = m.page(o.lot)?.who; return m.token_of(who); }
        let wall = g.st("vault");""","""        if o.lot != 0 { let who = m.page(o.lot)?.who; return m.token_of(who); }"""),
 ("""        let v: Vec<(Tok, f32)> = match o.what {
            // (somebody whole, in the pages of a book""","""        // (in a great house nobody is put away: whoever is only a head rides on the river)
        if g.gears.is_some() && o.what != Errand::Book { return self.whoever_rides_best(l, &good); }
        let wall = named(g, "vault")?;
        let v: Vec<(Tok, f32)> = match o.what {
            // (somebody whole, in the pages of a book"""),
 ("""        let tally = g.st("tally");
        if m.asks.is_empty()""","""        let Some(tally) = named(g, "tally") else { return };
        if m.asks.is_empty()"""),
 ("""        let heads = m.works.flow.kept(g.st("vault")).count();
        let want = [(Errand::Rebuild, 1),""","""        let great = g.gears.is_some();
        let heads = if great { m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Head && matches!(t.at, Where::On(_))).count() } else { m.works.flow.kept(g.st("vault")).count() };
        let want = [(Errand::Rebuild, 1),"""),
 ("""        if want[0] && x < 0.42 {
            self.orders_there""","""        if want[0] && x < 0.42 && !great {
            self.orders_there"""),
 ("""                // (somebody is never used up)
                let v: Vec<Id> = c.all().collect();""","""                // (what was on a table that is cleared: `roads.rs`)
                if let It::Work(w) = c.it { self.is_cleared_away(l, *w, &c.docket); return; }
                // (somebody is never used up)
                let v: Vec<Id> = c.all().collect();"""),
 ("""                    It::Load(b) => if let Some(m) = self.works.mills.at_mut(l) { m.tank[b.of as usize] += b.grams as u64; },
                    It::Block(v) => if let""","""                    It::Load(b) | It::Ware(Ware::Weighed(b)) => if let Some(m) = self.works.mills.at_mut(l) { m.tank[b.of as usize] += b.grams as u64; },
                    It::Block(v) => if let"""),
 ("""        let (order, lot) = (c.docket.order, c.docket.lot);
        if let It::Soul(id) = c.it { if self.is_up_again(l, id, &c.docket) { return; } }""","""        let (order, lot) = (c.docket.order, c.docket.lot);
        // (what comes by the pipe is weighed, and let into the tanks)
        let c = match c.it {
            It::Ware(Ware::Weighed(b)) => { if let Some(m) = self.works.mills.at_mut(l) { m.tank[b.of as usize] += b.grams as u64; } return; }
            It::Work(w) => { self.is_cleared_away(l, *w, &c.docket); return; }
            it => Cargo { it, ..c },
        };
        if let It::Soul(id) = c.it { if self.is_up_again(l, id, &c.docket) { return; } }"""),
 ("""        let Some(g) = self.plan_at(l) else { self.pressed(l, &x); return };
        let s = g.st("hopper");""","""        let Some(g) = self.plan_at(l) else { self.pressed(l, &x); return };
        let Some(s) = named(&g, "hopper") else { return };"""),
 ("""        let lot = lot.unwrap_or_else(|| self.opens_a_page(l, id, 0, "", 0.0));
        let (wall, crop) = (g.st("vault"), g.st("hopper"));""","""        let lot = lot.unwrap_or_else(|| self.opens_a_page(l, id, 0, "", 0.0));
        // (a great house has no wall for them: into a cup with them, and as long as there is none free they stand in the hall)
        if g.gears.is_some() {
            if self.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none() && d.pressed.is_none()) && self.is_let_onto_the_river(l, &g, id, lot) { return; }
            let now = self.clock.t;
            self.stands_in_the_hall(l, Arrival { who: id, at: now, ..Arrival::default() });
            return;
        }
        let (wall, crop) = (g.st("vault"), g.st("hopper"));"""),
 ("""        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let s = g.st("vault");""","""        let now = self.clock.t;
        let Some(s) = g.find("vault") else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);"""),
 ("""        // (two in one block: the other one goes where that goes)
        for o in c.all().filter(|o| *o != id).collect::<Vec<_>>() { self.is_out_of_it(o); }""","""        // (two in one block: the other one goes where that goes)
        for o in c.all().filter(|o| *o != id).collect::<Vec<_>>() { self.is_out_of_it(o); }
        // (and what she sat opposite is cleared away: a table that stands there empty is wanted by the next)
        if let It::Work(w) = c.it.clone() { self.is_cleared_away(l, super::roads::Table { who: 0, ..*w }, &c.docket); }"""),
 ("""        let what = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(What::Load, |d| d.what);
        let it = match (what, trunk, head) {""","""        let what = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(What::Load, |d| d.what);
        // (at a table it is only she who is not there any more: what is being made of her is made to the end, and nobody is in it)
        if what == What::Work {
            if let Some(w) = self.table_mut(l, t) { w.who = 0; }
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.some = false; m.minds.retain(|i| i.who != id); }
            return;
        }
        let it = match (what, trunk, head) {"""),
 ("""        // ---- the jaws stand still while whoever chews has their dinner, whoever is in them
        if let Some(j) = g.find("jaws") {""","""        // ---- the jaws stand still while whoever chews has their dinner, whoever is in them
        if let Some(j) = named(g, "jaws") {"""),
 ("""        match (self.house == 1, self.works.rules.full) {""","""        if bloom_mill::plan::is_great(self.house) { return if self.works.rules.full { 9_000_000.0 } else { 1_300_000.0 }; }
        match (self.house == 1, self.works.rules.full) {"""),
 ("""            It::Soul(_) | It::Pair(..) => return no("That is somebody."),
        };""","""            It::Soul(_) | It::Pair(..) => return no("That is somebody."),
            It::Work(_) => return no("It is held by seven ribs, and somebody looks on."),
        };"""),
 ("""            It::Ware(w) => self.soc.into_the_bag(w),
            It::Block(_) => return no(""","""            It::Ware(Ware::Made { .. }) => return no("It is behind a little door, and the door is shut. One hands over one's half, or one buys it."),
            It::Ware(w) => self.soc.into_the_bag(w),
            It::Block(_) => return no("""),
])
p=D+'roads.rs'; s=open(p).read()
a='''    // ------------------------------------------------------------- behind the little doors
'''
b='''    /// A table is cleared: what is left on it, and lies beside it, goes where everything goes there. Whoever sat at it has got up before that; and if she has not she is not cleared away with it.
    pub(super) fn is_cleared_away(&mut self, l: Place, w: Table, d: &Docket) {
        if w.who != 0 && self.p(w.who).alive() && self.works.mills.at(l).is_none_or(|m| m.token_of(w.who).is_none()) {
            let head = self.p(w.who).droid.as_deref().is_none_or(|d| d.torso.is_none());
            let c = super::Cargo { docket: Docket { what: if head { What::Head } else { What::Body }, lot: d.lot, ..Docket::default() }, it: It::Soul(w.who) };
            if let Some(x) = self.p_mut(w.who).droid.as_deref_mut() { x.berth = crate::droid::Berth::Free; }
            self.into_the_store(l, c);
        }
        let mut grams = 0.0;
        // (what has been bored, sawn and beaten is so many kilos of it; what nobody has touched yet is a part like any other)
        for x in &w.parts { grams += x.mass() * 1000.0; }
        for x in w.spare.into_iter().map(Lump::from).chain(w.chair) { self.kept_or_not(l, x); }
        if let Some(m) = self.works.mills.at_mut(l) { m.tank[super::Bulk::Metal as usize] += grams as u64; }
    }

    // ------------------------------------------------------------- behind the little doors
'''
if s.count(a)!=1: sys.exit('roads')
s=s.replace(a,b); open(p,'w').write(s)
print('ok')
