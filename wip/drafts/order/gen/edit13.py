import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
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
edit(W+'pickup.rs',[
 ("""    /// Somebody is to be taken out of what they are: it lies in one's bag, or stands beside one.""",
  """    /// One of the halves in one's bag is laid on the counter, whichever that is: one that fits; one that is worth nothing any more, because nobody has come for a fortnight; or half of something else.
    pub fn lays_a_half_down(&mut self, l: Place, lot: u32) -> Result<String, String> {
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        if let Some(o) = m.orders.iter().find(|o| o.what == Errand::Made && o.by == PLAYER && o.lot == lot && lot != 0).map(|o| o.no) { return self.fetches_there(l, o); }
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        let Some(s) = self.soc.plan_at(l).and_then(|g| g.find("pickup")) else { return Err("There are no little doors here.".into()) };
        if m.counter.iter().any(|c| c.by == PLAYER) || m.task(s).is_some_and(|t| t.call.as_ref().is_some_and(|c| c.by == PLAYER)) { return Err("One thing after the other. The arm has only the one hand.".into()); }
        let been = m.page(lot).is_some_and(|t| t.by == PLAYER && t.steps.iter().any(|s| matches!(s.1, Step::Ready(..))) && !t.steps.iter().any(|s| matches!(s.1, Step::Fetched(_))));
        let still = been && m.works.flow.kept(s).any(|(_, t)| t.c.docket.lot == lot && t.c.docket.what == What::Ware && t.c.docket.errand == Errand::None);
        let now = self.soc.clock.t;
        if let Some(m) = self.soc.works.mills.at_mut(l) {
            m.counter.push(Call { by: PLAYER, asks: if been { Asks::Late } else { Asks::Wrong }, tok: 0, order: 0, since: now });
            m.works.flow.nudge(s);
        }
        Ok(match (been, still) {
            (true, true) => "You are late. It is not behind its door any more: it stands in the window, until four, for whoever would like to have it.".into(),
            (true, false) => "You are late. It is not behind its door any more, and it is not in the window either.".into(),
            _ => "The arm lays it to one half after the other, and gives it back. That is half of something else.".into(),
        })
    }
    /// Somebody is to be taken out of what they are: it lies in one's bag, or stands beside one."""),
])
edit(W+'roads.rs',[
 ("""        let seed = hash(self.seed, &[id as i64, 0xB0D1E5]) as u32;
        let Some((class, model)) = models.get(seed as usize % models.len().max(1)).and_then(|m| book::by_id(m)) else { return };
        let gear = book::model(class, model);
        let part = |s: Seat, k: u32| Limb { first: id, ..Limb::new(class, model, s, seed.wrapping_mul(31).wrapping_add(k)) };
        let arm = |s: Seat| own.iter().find(|l| l.seat == s).copied();
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return };
        d.torso = Some(part(Seat::Torso, 1));
        d.limbs = if class == Class::Misc { [arm(Seat::ArmL), arm(Seat::ArmR), None, None] } else { [arm(Seat::ArmL), arm(Seat::ArmR), gear.gear.legs().then(|| part(Seat::LegL, 4)), gear.gear.legs().then(|| part(Seat::LegR, 5))] };
        d.own = [0.4; 5];
        self.p_mut(id).refitted();
""","""        let seed = hash(self.seed, &[id as i64, 0xB0D1E5]) as u32;
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return };
        let Some((torso, limbs)) = another_body(id, models, own, seed) else { return };
        (d.torso, d.limbs, d.own) = (Some(torso), limbs, [0.4; 5]);
        self.p_mut(id).refitted();
"""),
 ("""/// How somebody takes what is asked of them, as a machine is told it (`station::Job::temper`).""",
  """/// The trunk of one of those models, and what hangs on it: arms of their own, and its own legs, if it goes on any.
pub(super) fn another_body(id: Id, models: &[&str], own: &[Limb], seed: u32) -> Option<(Limb, [Option<Limb>; 4])> {
    let (class, model) = models.get(seed as usize % models.len().max(1)).and_then(|m| book::by_id(m))?;
    let legs = class != Class::Misc && book::model(class, model).gear.legs();
    let part = |s: Seat, k: u32| Limb { first: id, ..Limb::new(class, model, s, seed.wrapping_mul(31).wrapping_add(k)) };
    let arm = |s: Seat| own.iter().find(|l| l.seat == s).copied();
    Some((part(Seat::Torso, 1), [arm(Seat::ArmL), arm(Seat::ArmR), legs.then(|| part(Seat::LegL, 4)), legs.then(|| part(Seat::LegR, 5))]))
}
/// How somebody takes what is asked of them, as a machine is told it (`station::Job::temper`)."""),
])
edit(W+'wishes.rs',[
 ("""    ("roadster", "I can't ride. Does that matter?"),""","""    ("roadster", "I never learnt to ride a bicycle. Does that matter?"),"""),
 ("""    // ------------------------------------------------------------- signed

    /// It is signed:""","""    /// And of whatever goes about on a body of its own: they, as they would stand there.
    pub fn as_they_would_stand(&self, id: Id, kind: &str) -> Option<Droid> {
        let Goes::Walks(models) = ware(kind)?.goes else { return None };
        let d = self.people.get(id as usize).filter(|_| id != 0)?.droid.as_deref()?;
        let (torso, limbs) = super::roads::another_body(id, models, &taken_for(ware(kind)?, d), hash(self.seed, &[id as i64, 0xB0D1E5]) as u32)?;
        Some(Droid { torso: Some(torso), limbs, own: [0.4; 5], ..d.clone() })
    }

    // ------------------------------------------------------------- signed

    /// It is signed:"""),
])
edit('bloom_godot/src/works_pages.rs',[
 ("""            let part = if let Brought::Slot(i) = what { st.soc.p(PLAYER).bag.slots.get(i).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_deref()).copied() } else { None };
            let mut d = st.soc.people.get(s.who as usize).filter(|_| s.who != 0).and_then(|q| q.droid.as_deref()).map_or_else(VarDictionary::new, |b| { let mut d = head_dict(b); d.set("tall", b.tall()); d });""",
  """            let part = part_of(st, what);
            let mut d = match st.soc.people.get(s.who as usize).filter(|_| s.who != 0).and_then(|q| q.droid.as_deref()) {
                Some(b) => { let mut d = head_dict(b); d.set("tall", b.tall()); d }
                None => part.map_or_else(VarDictionary::new, part_dict),
            };
            let works = house(st, l).and_then(|h| h.get("name")).map_or(String::new(), |n| n.to_string());"""),
 ("""                let takes: PackedInt32Array = r.takes.iter().map(|f| *f as i32).collect::<Vec<_>>().into();""",
  """                let takes: PackedInt32Array = r.takes.iter().map(|f| *f as i32).collect::<Vec<_>>().into();
                // (where one can say which of several it is to be: the irons at the end of a helve)
                let shapes: PackedStringArray = match r.ware.goes { Goes::Thing(v) if v.len() > 1 => v.iter().map(|k| GString::from(item::def(*k).name.split(' ').next_back().unwrap_or(""))).collect::<Vec<_>>().into(), _ => PackedStringArray::new() };"""),
 (""""over" => &over, "look" => look,""",""""over" => &over, "look" => look, "shapes" => &shapes,"""),
 ("""                "id" => s.who as i64, "name" => s.name.as_str(), "why" => s.why.as_deref().unwrap_or(""), "clerk" =>""",
  """                "id" => s.who as i64, "name" => s.name.as_str(), "works" => works.as_str(), "house" => plan::look(st.soc.works.mills.at(l).map_or(0, |m| m.house)) as i64, "on" => s.who != 0 && st.soc.p(s.who).wakeful(), "why" => s.why.as_deref().unwrap_or(""), "clerk" =>"""),
 ("""    /// What it comes to as it stands on the sheet: `who` or `slot`,""",
  """    /// What would come of them, large, for the plate that goes round: something in the hand or on somebody (`look`, to be asked for with `works_turns`), somebody on another body (`doll`, as `works_doll` has it, and how `tall`), or whatever has a
    /// picture in a slot (`thing`). Asked when something else is pointed at.
    #[func]
    fn works_would_be(&self, lot: Vector2i, who: i64, slot: i64, kind: GString, shape: i64) -> VarDictionary {
        let (l, kind) = (lot_of(lot), kind.to_string());
        let what = if who > 0 { Brought::Who(who as Id) } else { Brought::Slot(slot.max(0) as usize) };
        self.stage(|st| {
            let (Some(w), Some(s)) = (wares::ware(&kind), st.stuff_there(what)) else { return VarDictionary::new() };
            if let Some(d) = st.soc.as_they_would_stand(s.who, w.id) { return vdict! { "doll" => figure_of(st, s.who, &d).as_str(), "tall" => d.tall() }; }
            let part = part_of(st, what);
            let q = st.soc.as_it_would_be(l, &s, part.as_ref(), w.id, shape.clamp(0, 9) as u8);
            if crate::goods::has_a_shape(w) { return q.map_or_else(VarDictionary::new, |q| vdict! { "look" => crate::goods::note(&q) }); }
            let print = q.and_then(|q| q.parts.first().map(wrought::print_of)).unwrap_or(0);
            wrought::looks_like(w, print, st.soc.would_come_out(s.who, w.id), 0).map_or_else(VarDictionary::new, |s| vdict! { "thing" => &stack_dict(&s) })
        })
        .unwrap_or_default()
    }
    /// One of them in the round, as soon as it has been put together: `mesh`, and the box it fills (`lo`, `hi`). Until then nothing: ask again.
    #[func]
    fn works_turns(&self, look: i64) -> VarDictionary {
        let Some((q, _)) = crate::goods::seen(look).and_then(|d| crate::parts::good(&d)) else { return VarDictionary::new() };
        vdict! { "mesh" => &q.mesh, "lo" => conv::v3(q.lo), "hi" => conv::v3(q.hi) }
    }
    /// What it comes to as it stands on the sheet: `who` or `slot`,"""),
 ("""    /// One's half is laid on the counter, for that order; or (`look`) the door is only to be opened. `word`, or what is `said`.""",
  """    /// One of the halves in one's bag is laid on the counter, whichever that is, by its number. `word`, or what is `said`.
    #[func]
    fn works_half(&self, lot: Vector2i, no: i64) -> VarDictionary {
        answer(self.stage(|st| st.lays_a_half_down(lot_of(lot), no.max(0) as u32)))
    }
    /// One's half is laid on the counter, for that order; or (`look`) the door is only to be opened. `word`, or what is `said`."""),
 ("""            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! {
                "house" => m.house as i64, "orders" => &orders,""",
  """            // (halves that nothing lies behind any more, or that belong to something else)
            let live: Vec<u32> = m.orders.iter().filter(|o| o.what == bloom_mill::works::Errand::Made && o.by == PLAYER).map(|o| o.lot).collect();
            let old: VarArray = halves.iter().filter(|n| !live.contains(n)).filter_map(|n| m.page(*n).map(|t| (n, t))).map(|(n, t)| vdict! { "lot" => *n as i64, "name" => t.name.as_str(), "words" => t.steps.last().map_or("", |s| s.1.word()) }.to_variant()).collect();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! {
                "house" => plan::look(m.house) as i64, "old" => &old, "orders" => &orders,"""),
 ("""/// What stands on the green sheet, as the page has it.""","""/// The limb, or whatever hangs together, that lies in that place of one's bag.
fn part_of(st: &Stage, what: Brought) -> Option<Lump> {
    let Brought::Slot(i) = what else { return None };
    st.soc.p(PLAYER).bag.slots.get(i)?.as_ref()?.lump.as_deref().copied()
}
/// What stands on the green sheet, as the page has it."""),
 ("use bloom_core::droid::Droid;","use bloom_core::droid::{Droid, Lump};"),
 ("use bloom_core::life::item::Stack;","use bloom_core::life::item::{self, Stack};"),
 ("use bloom_core::life::stage::Stage;","use bloom_core::life::stage::Stage;\nuse bloom_core::life::wrought::wares::{self, Goes as Leaves};\nuse bloom_core::life::wrought;"),
])
print('ok')
