import sys
def sub(s,a,b,n=1):
    assert s.count(a)>=1, 'not found: '+a[:90]
    assert n==0 or s.count(a)==n, '%d times: %s'%(s.count(a),a[:90])
    return s.replace(a,b)
d=sys.argv[1]
p=d+'/doing.rs'; s=open(p).read()
# ---------------------------------------------------------------- what is kept in mind
s=sub(s,'''    /// until when a lamp has looked after whoever that was, and when it is next looked round in all this
    minded: FxHashMap<(Id, Id), f32>,
''','''    /// when there is next something for somebody of the house to do at it, and what somebody has asked of it last: nobody has it do the same twice running
    due: FxHashMap<u32, f64>,
    lately: FxHashMap<u32, &'static str>,
    /// how often each of them has been asked for each thing since the world was opened, and by whom: 0 nobody, 1 the player, 2 anybody else
    used: std::collections::BTreeMap<(&'static str, &'static str, u8), u32>,
    /// until when a lamp has looked after whoever that was, and when it is next looked round in all this
    minded: FxHashMap<(Id, Id), f32>,
''')
s=sub(s,'''    /// And everybody who is in one, with how they feel.
    pub fn seated_heads(''','''    /// How often all of them together have done each thing since the world was opened, as far as anybody was by: which make, what (`Choice::id`), and who asked for it (0 nobody: whoever is in there has thought of it, or it
    /// was due; 1 the player; 2 somebody else).
    pub fn used_so_far(&self) -> Vec<(&'static str, &'static str, u8, u32)> {
        self.heads.busy.used.iter().map(|(k, n)| (k.0, k.1, k.2, *n)).collect()
    }
    /// And everybody who is in one, with how they feel.
    pub fn seated_heads(''')
s=sub(s,'''        let turn = { let n = self.heads.busy.uses.entry(q.id).or_insert(0); *n += 1; *n };
''','''        let turn = { let n = self.heads.busy.uses.entry(q.id).or_insert(0); *n += 1; *n };
        *self.heads.busy.used.entry((make, w.what, w.by.min(2) as u8)).or_insert(0) += 1;
        if w.by > PLAYER { self.heads.busy.lately.insert(q.id, w.what); }
''')
# ---------------------------------------------------------------- the door of a shop stands open: nobody has to come down to it
s=sub(s,'''                if matches!(how, "answer" | "night" | "friend") && n > 0 { w.after.push(After::Knocks(l, self.stands_at(by))) }
''','''                // (where the door stands open to anybody nobody has to leave the counter for it)
                let open = house.is_some_and(|l| ARCHES[self.soc.arch(l) as usize].cat != Cat::Home && self.soc.keeps_open(l, now));
                if matches!(how, "answer" | "night" | "friend") && n > 0 && !open { w.after.push(After::Knocks(l, self.stands_at(by))) }
''')
s=sub(s,'''use crate::anim::laid;
use crate::droid::Berth;
''','''use crate::anim::laid;
use crate::civ::arch::{Cat, ARCHES};
use crate::droid::Berth;
''')
# ---------------------------------------------------------------- what somebody puts to it
a=s.index("    /// What somebody would put to it who has nothing in particular to ask. (Whoever works there has.)\n"); b=s.index("        let much = if what == \"price\" { a.hold.iter().find(|h| **h != 0)")
s=s[:a]+'''    /// What somebody would put to it who has nothing in particular to ask. (Whoever works there has.) It is never what has been asked of it last, if there is anything else.
    pub(super) fn would_put(&mut self, a: &mut Live, q: &Prop) -> (&'static str, f32, Option<Vec3>) {
        let (id, l) = (a.id, self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32));
        let (grown, role) = (self.soc.p(id).adult(&self.soc.clock), self.soc.p(id).role);
        let works = l.is_some_and(|l| self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&id)));
        let stranger = self.soc.land.town_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).is_some_and(|t| t.place != self.soc.p(id).town);
        let k = self.heads.busy.asked.get(&(q.id, id)).map_or(0, |v| v.1) as usize;
        let was = self.heads.busy.lately.get(&q.id).copied().unwrap_or("");
        let what = match q.kind {
            p::HEAD_CRADLE => {
                let desk = matches!(role, Role::Clerk | Role::Librarian | Role::Banker | Role::Scribe | Role::Scholar) || role.law();
                other_than(was, if works { &["file", "find", "sum", "staff"] } else if desk { &["find", "find", "find", "staff", "sum"] } else if stranger { &["find", "find", "way", "sum"] } else { &["sum", "way", "staff", "find"] }, &mut a.rng)
            }
            p::HEAD_TILL => if works { "count" } else if a.hold.iter().any(|h| *h != 0) { "price" } else { "naught" },
            p::HEAD_KIOSK => other_than(was, if stranger { &["map", "map", "hour", "always"] } else { &["map", "hour", "always", "hour"] }, &mut a.rng),
            p::HEAD_BELL => {
                let lives = |i: Id| self.soc.p(i).home.map(|h| (h.town, h.lot)) == l && l.is_some();
                let theirs = grown && (lives(id) || works);
                let guest = grown && lives(id) && self.near(q.pos.into(), 6.0).any(|s| s.kind == Being::Person && !s.head && s.id != id && !lives(s.id) && self.soc.p(s.id).adult(&self.soc.clock));
                if guest && k == 0 { "guest" } else if theirs && self.how_the_glass_stands(q.id) >= head_bell::RUN_DOWN { "wind" } else if theirs { other_than(was, &["wind", "dust", "look"], &mut a.rng) } else if !grown { "look" } else { other_than(was, &["look", "look", "look", "tap"], &mut a.rng) }
            }
            p::DOOR_NICHE => "answer",
            p::FORTUNE_BOX => if grown { "tell" } else { "small" },
            p::WAKING_FRAME => if !works && !matches!(role, Role::Mechanic | Role::Engineer | Role::Scientist) { "study" } else if k == 0 && was != "test" { "test" } else { let no = self.somebody_says_no(q); other_than(was, if no { &["again", "again", "study", "test"] } else { &["study", "test"] }, &mut a.rng) },
            p::HEAD_SHELF if works || role.law() => "read",
            _ => "look",
        };
'''+s[b:]
s=sub(s,'''    /// Stand before it, ask it that, and wait until one has it. True when that is over.
''','''    /// Somebody is sent over to it, to have it do that: up to it, the thing itself, and back to where they were, if that is where they are to be.
    fn goes_and_has_it_do(&mut self, who: Id, q: &Prop, what: &'static str) {
        let to = self.before(q);
        let Some(a) = self.get_mut(who) else { return };
        let (at, eye) = (a.pos, a.pos + dir_of(a.yaw) * 2.0);
        let back = matches!(a.plan.front(), Some(Step::Stay(Stay::Bench | Stay::Serve | Stay::Study | Stay::Teach)));
        a.halt();
        (a.act, a.tgt, a.t, a.sub, a.hold) = (Act::None, None, 0.0, 0.0, [0; 2]);
        if back {
            a.plan.push_front(Step::Face(eye));
            a.plan.push_front(Step::Go { to: at, ok: 0.5, pace: Pace::Walk });
        }
        a.plan.push_front(Step::Ask { prop: q.id, at: q.pos.into(), what, of: Vec3::ZERO });
        a.plan.push_front(Step::Go { to, ok: 0.7, pace: Pace::Walk });
    }
    /// Stand before it, ask it that, and wait until one has it. True when that is over.
''')
s=sub(s,'''            long = if what == "wake" { self.wakes_whoever_is_in(a, &q) } else { self.asks_for(a.id, &q, what, 0.0, (of != Vec3::ZERO).then_some(of)).unwrap_or(0.0) };
''','''            // (what does that cost? What they are about to pay; or what they have in their hand)
            let much = if what == "price" { a.plan.iter().find_map(|s| match s { Step::Pay { price, .. } => Some(*price), _ => None }).unwrap_or_else(|| a.hold.iter().find(|h| **h != 0).map_or(1.0, |h| item::def(*h).value * 1.3)) } else { 0.0 };
            long = if what == "wake" { self.wakes_whoever_is_in(a, &q) } else { self.asks_for(a.id, &q, what, much, (of != Vec3::ZERO).then_some(of)).unwrap_or(0.0) };
''')
# ---------------------------------------------------------------- at the till
s=sub(s,'''        if further.is_none() {
            let Some(q) = self.the_thing(prop, at) else { return true };
            // (whoever has been sent has somebody else's money with them)
''','''        if further.is_none() {
            let Some(q) = self.the_thing(prop, at) else { return true };
            // (some want to know first what that comes to: whoever has not much, or looks at every coin)
            if !self.heads.busy.asked.contains_key(&(prop, a.id)) {
                let p = self.soc.p(a.id);
                let careful = 0.12 + if p.coins < price * 4.0 { 0.25 } else { 0.0 } + if p.has_tag("thrifty") || p.has_tag("sceptical") { 0.2 } else { 0.0 };
                self.heads.busy.asked.insert((prop, a.id), ("price", 0, self.time));
                if hash01(self.soc.seed, &[a.id as i64, prop as i64, self.soc.clock.t as i64, 0x9A1C]) < careful {
                    a.plan.push_front(Step::Ask { prop, at, what: "price", of: Vec3::ZERO });
                    return false;
                }
            }
            // (whoever has been sent has somebody else's money with them)
''')
s=sub(s,'''    /// What a customer does about it who has been served: over to the till, and pays.
    pub(super) fn steps_to_the_till(&mut self, at: Vec3, price: f32) -> Vec<Step> {
        let Some(q) = self.till_by(at) else { return vec![] };
''','''    /// The till at which one pays for what one has had there: the one by the counter, or, if there is none so near, one further off on the same floor of the same house.
    fn where_one_pays(&self, at: Vec3) -> Option<Prop> {
        let lot = |q: Vec3| self.soc.land.lot_at(q.x.floor() as i32, q.z.floor() as i32);
        self.till_by(at).or_else(|| {
            let l = lot(at)?;
            let far = |q: &Prop| (Vec3::from(q.pos) - at).length();
            self.about(at, 20.0, 2.5, |q| q.kind == p::HEAD_TILL).into_iter().filter(|q| lot(q.pos.into()) == Some(l) && self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful())).min_by(|a, b| far(a).total_cmp(&far(b)))
        })
    }
    /// Where it costs something to come in, one pays at the till, if there is somebody in it.
    pub(super) fn steps_to_come_in(&mut self, l: Place, to: Vec3) -> Vec<Step> {
        let fee = super::trade::fee(self.soc.arch(l));
        if fee <= 0.0 { return vec![] }
        self.steps_to_the_till(to, fee)
    }
    /// What a customer does about it who has been served: over to the till, and pays.
    pub(super) fn steps_to_the_till(&mut self, at: Vec3, price: f32) -> Vec<Step> {
        let Some(q) = self.where_one_pays(at) else { return vec![] };
''')
# ---------------------------------------------------------------- at the door, and among the files
s=sub(s,'''    // ------------------------------------------------------------------------------------ what they think of by themselves

    /// Once a second: whom is there to look after''','''    /// And whoever comes to a house that is open to everybody, and has somebody in the box beside its door: some of them ring first, and ask who is there. (Strangers, and whoever knows whoever is in the box; and nobody who has
    /// something on their heels.)
    pub(super) fn some_ring_first(&mut self, a: &Live, e: &super::mind::Errand, l: Place) -> Vec<Step> {
        let id = a.id;
        let theirs = self.soc.p(id).post.is_some_and(|w| (w.town, w.lot) == l) || self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&id));
        if theirs || e.haste || ARCHES[self.soc.arch(l) as usize].cat == Cat::Home || !self.soc.p(id).adult(&self.soc.clock) || !self.soc.attended(l) {
            return vec![];
        }
        let v = self.steps_to_the_bell(a, l);
        let Some(Step::Ask { prop, .. }) = v.last() else { return vec![] };
        let knows = self.whoever_is_in(*prop).first().and_then(|w| self.soc.p(id).tie(w.1)).map_or(0.0, |t| t.known);
        let sees = matches!(e.goal, super::mind::Goal::Visit | super::mind::Goal::Chat | super::mind::Goal::Court);
        let likely = 0.18 + 0.4 * knows + if self.soc.p(id).town != l.0 { 0.25 } else { 0.0 } + if sees { 0.5 } else { 0.0 };
        if hash01(self.soc.seed, &[id as i64, *prop as i64, e.set_out as i64, 0xB311]) < likely { v } else { vec![] }
    }
    /// Whoever comes to a house in which somebody keeps the files may want to know something first: where a book stands, whether somebody is still in town, what the house takes in a week. Most of those who come to read or to learn; a
    /// stranger; and of the others whoever is curious.
    pub(super) fn steps_to_the_files(&mut self, a: &mut Live, e: &super::mind::Errand, l: Place, to: Vec3) -> Vec<Step> {
        use super::mind::Goal;
        let p = self.soc.p(a.id);
        let theirs = self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&a.id)) || p.home.is_some_and(|h| (h.town, h.lot) == l);
        if theirs || e.haste || !p.adult(&self.soc.clock) || matches!(e.goal, Goal::Work | Goal::Sleep | Goal::Relieve | Goal::Wash | Goal::Report | Goal::Steal | Goal::Hide | Goal::Guard | Goal::Captive) {
            return vec![];
        }
        let likely = if matches!(e.goal, Goal::Read | Goal::Learn) { 0.6 } else { 0.14 } + if p.town != l.0 { 0.3 } else { 0.0 } + if p.has_tag("curious") || p.has_tag("bookish") { 0.15 } else { 0.0 };
        if hash01(self.soc.seed, &[a.id as i64, l.1 as i64, e.set_out as i64, 0xF11E]) >= likely {
            return vec![];
        }
        let far = |q: &Prop| (Vec3::from(q.pos) - to).length();
        let Some(q) = self.about(to, 16.0, 2.5, |q| q.kind == p::HEAD_CRADLE).into_iter().filter(|q| self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l) && self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful())).min_by(|a, b| far(a).total_cmp(&far(b))) else { return vec![] };
        let what = if self.soc.p(a.id).town != l.0 || matches!(e.goal, Goal::Read | Goal::Learn) { "find" } else { self.would_put(a, &q).0 };
        vec![Step::Go { to: self.before(&q), ok: 0.7, pace: Pace::Walk }, Step::Ask { prop: q.id, at: q.pos.into(), what, of: Vec3::ZERO }]
    }

    // ------------------------------------------------------------------------------------ what they think of by themselves

    /// Once a second: whom is there to look after''')
# ---------------------------------------------------------------- whose it is sees to it
s=sub(s,'''            self.somebody_stops_at_it(prop, at);
            match trade {''','''            self.somebody_stops_at_it(prop, at);
            self.somebody_sees_to_it(prop, at);
            match trade {''')
s=sub(s,'''        let Some(who) = who.filter(|w| self.has_not_thought_of(id, *w, 60.0)) else { return };
        let Some(q) = self.the_thing(prop, at) else { return };
        let to = self.before(&q);
        if let Some(a) = self.get_mut(who) {
            a.halt();
            (a.act, a.tgt, a.t) = (Act::None, None, 0.0);
            a.plan.push_front(Step::Ask { prop, at: q.pos.into(), what: "wind", of: Vec3::ZERO });
            a.plan.push_front(Step::Go { to, ok: 0.8, pace: Pace::Walk });
        }
    }
''','''        let Some(who) = who.filter(|w| self.has_not_thought_of(id, *w, 60.0)) else { return };
        let Some(q) = self.the_thing(prop, at) else { return };
        self.goes_and_has_it_do(who, &q, "wind");
    }
    /// Whoever works or lives where such a thing stands has something to do about it now and then: looks something up or files it, counts what is in the drawer, tries a face in the frame, takes a cloth to the glass, goes over those on
    /// a rack, turns over what lies in a heap. One of them, once in an hour or two, whoever is nearest and can be spared; and whoever has been at their bench goes back to it. (It is looked at once a second for those that are
    /// near, and what is not due yet costs nothing.)
    fn somebody_sees_to_it(&mut self, prop: u32, at: Vec3) {
        let now = self.soc.clock.t;
        if self.heads.busy.due.get(&prop).is_some_and(|t| now < *t) || self.is_about(prop).is_some() {
            return;
        }
        let Some(q) = self.the_thing(prop, at) else { return };
        // (how often, in hours, and from how far off)
        let (every, far) = match q.kind { p::HEAD_CRADLE => (0.8, 12.0), p::WAKING_FRAME => (1.2, 12.0), p::HEAD_BELL => (3.0, 11.0), p::HEAD_HEAP => (1.6, 18.0), p::HEAD_SHELF => (2.2, 11.0), p::HEAD_TILL => (3.0, 9.0), _ => return };
        let dice = hash01(self.soc.seed, &[prop as i64, now as i64, 0xD0E]) as f64;
        // (whoever has only just come near does not find all of them being seen to at once)
        if !self.heads.busy.due.contains_key(&prop) {
            self.heads.busy.due.insert(prop, now + every * (0.1 + 0.8 * dice) * crate::time::HOUR);
            return;
        }
        let foot = Vec3::from(q.pos);
        let l = self.soc.land.lot_at(foot.x.floor() as i32, foot.z.floor() as i32);
        // (nobody counts out the till in the middle of the day)
        let shuts = l.is_some_and(|l| self.soc.keeps_open(l, now) && !self.soc.keeps_open(l, now + 1.2 * crate::time::HOUR));
        if q.kind == p::HEAD_TILL && !shuts { return }
        let theirs = |s: &Self, w: Id| match l {
            Some(l) => s.soc.p(w).home.is_some_and(|h| (h.town, h.lot) == l) || s.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&w)),
            // (what lies on ground that is nobody's is anybody's to go through)
            None => matches!(s.soc.p(w).role, Role::Beggar | Role::Wanderer | Role::Mechanic | Role::Labourer | Role::Trader | Role::Caretaker) || s.soc.p(w).has_tag("curious"),
        };
        let mut v: Vec<(f32, Id)> = self.near(foot, far).filter(|s| s.kind == Being::Person && !s.head && !s.down && (s.pos.y - foot.y).abs() < 2.5).map(|s| ((s.pos - foot).length(), s.id)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let who = v.into_iter().map(|v| v.1).find(|w| self.soc.p(*w).adult(&self.soc.clock) && theirs(self, *w) && self.get(*w).is_some_and(|a| a.hands > 0 && self.can_be_spared(a)));
        let Some(who) = who.filter(|_| !self.somebody_is_on_their_way(prop)) else { return };
        // (they may not get there: then it is somebody's an hour later)
        self.heads.busy.due.insert(prop, now + every * (0.6 + 0.8 * dice) * crate::time::HOUR);
        let to = self.before(&q);
        let Some(mut a) = self.at.get(&who).copied().and_then(|i| self.live[i].take()) else { return };
        let what = self.would_put(&mut a, &q).0;
        let gets_there = self.within_reach(&a, to, 0.8, 700);
        let i = self.at[&who];
        self.live[i] = Some(a);
        if gets_there { self.goes_and_has_it_do(who, &q, what) }
    }
    /// Whoever has a moment; and whoever is at their work, if there is nobody before them who waits for something.
    fn can_be_spared(&self, a: &Live) -> bool {
        if self.has_a_moment(a) { return true }
        let q = self.soc.p(a.id);
        let free = a.lay.is_none() && a.ride.is_none() && !a.anchored && !a.posed && a.bound == Bound::Free && a.react.is_none() && a.chat.is_none() && a.say.is_none() && !a.busy_with_you;
        // (in a scrap works everybody has a lever, and nobody else to hold it)
        let at_work = matches!(a.plan.front(), Some(Step::Stay(Stay::Bench | Stay::Serve | Stay::Patrol))) && q.post.is_none_or(|w| self.soc.arch((w.town, w.lot)) != crate::civ::arch::RECYCLER);
        let waits = |s: &Shade| s.id == PLAYER || self.get(s.id).is_some_and(|b| b.plan.iter().take(3).any(|x| matches!(x, Step::Order { of, .. } if *of == a.id)));
        free && at_work && q.plight.is_none() && q.role != Role::Stock && !self.near(a.pos, 2.6).any(|s| s.id != a.id && waits(s))
    }
    /// Is somebody about to go up to it?
    fn somebody_is_on_their_way(&self, prop: u32) -> bool {
        self.live.iter().flatten().any(|o| o.plan.iter().take(4).any(|s| matches!(s, Step::Handle { id, .. } | Step::Ask { prop: id, .. } | Step::Pay { prop: id, .. } if *id == prop)))
    }
''')
s=sub(s,'''        let Some(q) = self.the_thing(prop, at) else { return };
        self.heads.busy.woken.insert(id, day);
        let to = self.before(&q);
        if let Some(a) = self.get_mut(who) {
            a.halt();
            (a.act, a.tgt) = (Act::None, None);
            a.plan.push_front(Step::Ask { prop, at: q.pos.into(), what: "wake", of: Vec3::ZERO });
            a.plan.push_front(Step::Go { to, ok: 0.8, pace: Pace::Walk });
            a.t = 0.0;
        }
    }
''','''        let Some(q) = self.the_thing(prop, at) else { return };
        self.heads.busy.woken.insert(id, day);
        self.goes_and_has_it_do(who, &q, "wake");
    }
''')
# ---------------------------------------------------------------- whoever comes past
s=sub(s,'''        let far = match q.kind { p::HEAD_KIOSK => 7.0, p::FORTUNE_BOX | p::DOOR_NICHE => 6.0, p::HEAD_BELL | p::HEAD_CRADLE | p::WAKING_FRAME | p::HEAD_SHELF => 5.0, _ => return };
''','''        let far = match q.kind { p::HEAD_KIOSK | p::HEAD_CRADLE => 7.0, p::FORTUNE_BOX | p::DOOR_NICHE | p::HEAD_HEAP => 6.0, p::HEAD_BELL | p::WAKING_FRAME | p::HEAD_SHELF => 5.0, p::HEAD_TILL => 3.5, _ => return };
''')
s=sub(s,'''            p::HEAD_CRADLE => 0.25,
            p::WAKING_FRAME => if staff { 0.45 } else { 0.15 },
''','''            p::HEAD_CRADLE => if new_here(self) { 0.5 } else if staff { 0.4 } else { 0.25 },
            // (whoever has something in their hand asks what it is worth. And one lets those pay who have come for that)
            p::HEAD_TILL => if !p.adult(&self.soc.clock) || staff || self.heads.busy.asked.contains_key(&(q.id, who)) { 0.0 } else if self.get(who).is_some_and(|a| a.hold.iter().any(|h| *h != 0)) { 0.3 } else { 0.06 },
            p::HEAD_HEAP => if !p.adult(&self.soc.clock) { 0.0 } else if p.has_tag("curious") || p.has_tag("goth") || matches!(p.role, Role::Beggar | Role::Wanderer | Role::Mechanic | Role::Labourer) { 0.4 } else { 0.1 },
            p::WAKING_FRAME => if staff { 0.45 } else { 0.15 },
''')
s=sub(s,'''                if dice < self.would_stop(who, &q) && !self.live.iter().flatten().any(|o| o.plan.iter().any(|s| matches!(s, Step::Handle { id, .. } | Step::Ask { prop: id, .. } if *id == prop))) {
''','''                if dice < self.would_stop(who, &q) && !self.somebody_is_on_their_way(prop) {
''')
s=sub(s,'''        if l.is_some_and(|l| self.soc.arch(l) == crate::civ::arch::RECYCLER) && !self.soc.comes_for_one(who) {
            return 0.0;
        }
        let new_here''','''        // (a heap in the yard is looked into in passing)
        if q.kind != p::HEAD_HEAP && l.is_some_and(|l| self.soc.arch(l) == crate::civ::arch::RECYCLER) && !self.soc.comes_for_one(who) {
            return 0.0;
        }
        let new_here''')
# ---------------------------------------------------------------- with a cloth
s=sub(s,'''    /// Somebody whose work it is has come to it: to look something up''','''    /// The same for whoever goes about with a feather and comes to a glass: there is somebody under it.
    pub(super) fn is_dusted(&mut self, by: Id, prop: u32, secs: f32) {
        if let Some((_, id)) = self.whoever_is_in(prop).first().copied() { self.wiped_where_it_is(by, id, secs) }
    }
    /// Somebody whose work it is has come to it: to look something up''')
s=sub(s,'''            p::HEAD_CRADLE => ["find", "sum", "file", "staff"][a.rng.below(4)],
''','''            p::HEAD_CRADLE => { let was = self.heads.busy.lately.get(&prop).copied().unwrap_or(""); other_than(was, &["find", "sum", "file", "staff"], &mut a.rng) }
''')
s=sub(s,'''/// What comes to somebody who is in one of these when that has happened there''','''/// One of these, and not the one that it was last time.
fn other_than(was: &str, v: &[&'static str], r: &mut Rng) -> &'static str {
    let v: Vec<&'static str> = if v.iter().any(|w| *w != was) { v.iter().copied().filter(|w| *w != was).collect() } else { v.to_vec() };
    v[r.below(v.len())]
}

/// What comes to somebody who is in one of these when that has happened there''')
open(p,'w').write(s)
# ---------------------------------------------------------------- the errands of the day
p=d+'/stage.rs'; s=open(p).read()
s=sub(s,'''                } else {
                    s.push_back(Step::Go { to, ok: 1.6, pace: Pace::Walk });
                    if stay == Stay::Watch || a0 == CASINO {
''','''                } else {
                    // (and where one has to pay to come in one does that first, if there is somebody in the till)
                    if let Some(l) = e.lot.filter(|_| !there) { s.extend(self.steps_to_come_in(l, to)); }
                    s.push_back(Step::Go { to, ok: 1.6, pace: Pace::Walk });
                    if stay == Stay::Watch || a0 == CASINO {
''')
s=sub(s,'''        // whoever has been told where that is by somebody in a post on the corner has it pointed out to them first
        if let Some(l) = e.lot.filter(|_| !there) {
''','''        // somebody keeps the files there, and there is something one would like to know first; and before that there may be somebody in a box beside the door
        if let Some(l) = e.lot.filter(|_| !there) {
            let mut first = self.some_ring_first(a, &e, l);
            first.extend(self.steps_to_the_files(a, &e, l, to));
            for k in first.into_iter().rev() {
                s.push_front(k);
            }
        }
        // whoever has been told where that is by somebody in a post on the corner has it pointed out to them first
        if let Some(l) = e.lot.filter(|_| !there) {
''')
s=sub(s,'''                Reach::Cannot => {
                    // there is no way: think of something else to do
''','''                Reach::Cannot if matches!(a.plan.get(1), Some(Step::Ask { .. } | Step::Pay { .. })) => {
                    // one cannot get at the till, or the box, or whatever it is: then without that. It is not what one has come for
                    a.plan.drain(..2);
                    a.t = 0.0;
                    return Vec3::ZERO;
                }
                Reach::Cannot => {
                    // there is no way: think of something else to do
''')
open(p,'w').write(s)
p=d+'/chores.rs'; s=open(p).read()
s=sub(s,'''            End::Asked => self.has_come_about(a, j.id, j.at, j.secs),
''','''            End::Asked => self.has_come_about(a, j.id, j.at, j.secs),
            // (what stands under a glass has somebody in it, who has it done to them)
            _ if r.act == Act::Dust && j.kind == p::HEAD_BELL => self.is_dusted(a.id, j.id, j.secs),
''')
open(p,'w').write(s)
print('ok')
