# whoever goes about on another body: the orders, the verbs, whom she may lay hold of, the night, and the bridge
import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=(R if not f.startswith('godot/') and not f.startswith('docs/') else sys.argv[1]+'/')+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
L='bloom_core/src/life/'
ed(L+'sayso.rs',
 ("""    /// to somebody in the box beside the door: whoever rings is to be told that there is nobody in (`doing`)
    NotIn,
}""","""    /// to somebody in the box beside the door: whoever rings is to be told that there is nobody in (`doing`)
    NotIn,
    /// to somebody who hangs in the air: go and look, where one has pointed, and come back and say (`wrought::beasts`)
    Look,
    /// to somebody who goes on all fours, over a thing of somebody's: go ahead, to wherever they are now
    Seek(Id),
}"""),
 ("""Order::NotIn => "say that there is nobody in" }""","""Order::NotIn => "say that there is nobody in", Order::Look => "go and look", Order::Seek(_) => "look for them" }"""),
 ("""if let Order::Say(w) | Order::Fetch(w) = &mut self.what {""","""if let Order::Say(w) | Order::Fetch(w) | Order::Seek(w) = &mut self.what {"""),
 ("""            None => { let Some(t) = self.wonders_where_they_are(id) else { return false };""","""            None => { let Some(t) = self.lies_across_a_door(id).or_else(|| self.wonders_where_they_are(id)) else { return false };"""),
 ("""                if old > self.waits_for(id) || self.comes_back_for(t.by, id, old) {""","""                if old > self.waits_for(id) || self.comes_back_for(t.by, id, old) || t.by == id && self.lies_across_a_door(id).is_none() {"""),
 ("""            // (whoever is on again is on; and one that has been sent home is on its way)
""","""            // (out of sight of everybody it comes to nothing: there is nobody there to point)
            Order::Look => {
                if t.tries > 0 || old > 1.0 || !self.live.contains(&id) {
                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
                    return None;
                }
                self.tried(id);
                to(self, Goal::Stroll, None, t.at, 0.6, t.by, format!("{by} pointed, and it has gone to look"))
            }
            Order::Seek(w) => {
                if !self.p(w).alive() || old > 2.5 || t.tries >= 12 || self.p(w).town != self.p(id).town {
                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
                    return None;
                }
                self.tried(id);
                let is = self.whereabouts(w);
                to(self, Goal::Stroll, None, is, 0.2, w, format!("it has something of {}'s, and is going to where they are", self.p(w).given))
            }
            // (whoever is on again is on; and one that has been sent home is on its way)
"""),
 ("""        let base = match e.goal {
            Goal::Shop | Goal::Forage => 0.10""","""        let base = self.is_for_going_along(id, e.goal) + match e.goal {
            Goal::Shop | Goal::Forage => 0.10"""),
 ("""            Order::Fill | Order::Food | Order::Say(_) | Order::Fetch(_) if d.go() == Go::Not => gone(),
""","""            Order::Fill | Order::Food | Order::Say(_) | Order::Fetch(_) | Order::Look | Order::Seek(_) if d.go() == Go::Not => gone(),
            Order::Look if !self.soc.is_a(id, "scout") => Err(format!("{name} sees what one sees from there, and no more.")),
            Order::Seek(w) if w == by || w == id || !self.soc.is_a(id, "hound") || self.soc.too_young(w) => Err(format!("{name} would not know how to go about that.")),
"""),
 ("""            Order::Food if d.able().hands == 0 =>""","""            Order::Food if d.able().hands == 0 && !self.soc.is_a(id, "burden") =>"""),
 ("""        let at: [f32; 3] = self.stands_at(id).into();
""","""        let at: [f32; 3] = if o == Order::Look { self.where_to_look(id) } else { None }.unwrap_or_else(|| self.stands_at(id)).into();
"""),
 ("""            return if let Order::Fetch(w) = what { self.asks_them_home(a, w, dt) } else { self.brings_word(a, who, dt) };
""","""            return match what { Order::Fetch(w) => self.asks_them_home(a, w, dt), Order::Look => self.tells_what_she_saw(a, who, dt), Order::Seek(w) => self.has_found_them(a, w, dt), _ => self.brings_word(a, who, dt) };
"""),
 ("""    fn in_their_words(&self, by: Id, id: Id, o: Order, r: &mut Rng) -> String {
        let of = match o { Order::Say(w) | Order::Fetch(w) =>""","""    pub(super) fn in_their_words(&self, by: Id, id: Id, o: Order, r: &mut Rng) -> String {
        let of = match o { Order::Say(w) | Order::Fetch(w) | Order::Seek(w) =>"""),
 ("""            _ => None,
        }
    }
    /// It says what it was given to say, in its own way of putting such things.""","""            // (there and back at a run, and a good look round between the two)
            Order::Look if e.goal == Goal::Stroll => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Run }, Step::Show { act: Act::None, stance: crate::anim::Stance::Stand, secs: super::wrought::wares::ware("scout").map_or(4.0, |w| w.num("looks")) }, Step::Near { who: t.by, gap: 1.6, pace: Pace::Run }, Step::Tells { who: t.by, what: t.what }, Step::Wait(1.0)])),
            Order::Seek(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 5.0, pace: Pace::Brisk }, Step::Near { who: w, gap: 2.4, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
            _ => None,
        }
    }
    /// It says what it was given to say, in its own way of putting such things."""),
 ("""        Order::Say(_) => [
            &["Would you go round""","""        Order::Look => [
            &["Would you have a look over there for me, {name}? You see so much more from up there.", "There, {name}, past the corner. Tell me that it is nothing."],
            &["Over there, {name}. Go and look.", "Up, {name}. What is behind that?"],
            &["What's that? Over there. Go and. You can fly, can't you.", "Have a look, would you. I've not got my glasses."],
            &["There. Go. And count them properly this time.", "Up. And don't hang about."],
        ],
        Order::Seek(_) => [
            &["This is {who}'s, {name}. Do you know where they have got to?", "Would you find {who} for me? Here. This was theirs."],
            &["That's {who}'s. Find them, {name}.", "Here. You know whose that is. Go on."],
            &["It's. Whose is it? {who}'s. You'll know. Off you go.", "Can you do that, with this? People say that you can."],
            &["Find {who}. And stay on them.", "There. You know that coat. {who}."],
        ],
        Order::Say(_) => [
            &["Would you go round"""),
 ("""Order::Food, Order::Say(7), Order::Fetch(7)] {""","""Order::Food, Order::Say(7), Order::Fetch(7), Order::Look, Order::Seek(7)] {"""),
 ("""matches!(o, Order::Say(_) | Order::Fetch(_)) || !l.contains("{who}")""","""matches!(o, Order::Say(_) | Order::Fetch(_) | Order::Seek(_)) || !l.contains("{who}")"""),
)
ed(L+'hands.rs',
 ("""    /// a frame that goes by with nobody in it, and takes along whoever does (`mill::touch`)
    Cling }""","""    /// a frame that goes by with nobody in it, and takes along whoever does (`mill::touch`)
    Cling,
    // whoever goes about on another body (`wrought::beasts`): the two baskets, where to look, and whose that is
    Baskets, Point, Shown }"""),
 ("""Verb::Cling => "Hold on to it",
""","""Verb::Cling => "Hold on to it",
            Verb::Baskets => "Look in the baskets", Verb::Point => "Point, and have it look", Verb::Shown => "Hold out what you have",
"""),
 ("""            Verb::Send => (Act::Point, 1.2),
""","""            Verb::Send | Verb::Point => (Act::Point, 1.2),
            Verb::Baskets | Verb::Shown => (Act::Operate, 0.8),
"""),
 ("""                } else {
                    v.push(Verb::Talk);
                    if q.role == Role::Stock {""","""                } else {
                    v.push(Verb::Talk);
                    v.extend(self.what_she_is_for(*id));
                    if q.role == Role::Stock {"""),
 ("""            Verb::Search => Then::OpenBox(Box_::Person(id)),
""","""            Verb::Search => Then::OpenBox(Box_::Person(id)),
            Verb::Baskets => match self.may_look_in(id) { Ok(()) => Then::OpenBox(Box_::Person(id)), Err(e) => Then::Say(e) },
            Verb::Point => Then::Say(self.is_sent_to_look(id)),
            Verb::Shown => Then::Say(self.is_shown_something(id)),
"""),
 ("""        if [from.0, to.0].contains(&Box_::Me) {
            // (whatever the ticket says,""","""        if let (Box_::Person(id), Box_::Me) = (from.0, to.0) { self.is_lighter(id) }
        if [from.0, to.0].contains(&Box_::Me) {
            // (whatever the ticket says,"""),
)
ed(L+'spark.rs',
 ("""        if p.role.law() || self.p(b).made() {
            return true;
        }
        d.govern < 0.34""","""        // (whoever goes on all fours is a guard, and yet there are those she sits down before: `wrought::beasts`)
        if self.would_sooner_not(a, b) {
            return false;
        }
        if p.role.law() || self.p(b).made() || self.is_hers_to_hold(a, b) {
            return true;
        }
        d.govern < 0.34"""),
)
ed(L+'keep.rs',
 ("""        let slept = self.body_through(hours, 0.0, feels);
        self.let_pass(self.soc.clock.t + slept as f64 * 60.0);
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, Goal::Sleep, slept);""","""        // (with somebody across the door it goes by an hour at a time: she listens, and wakes one for a strange step)
        let (guarded, mut slept, mut strange) = (self.soc.is_minded_at_night(PLAYER), 0.0, None);
        while slept < hours - 0.01 && strange.is_none() {
            let part = if guarded { (hours - slept).min(1.0) } else { hours - slept };
            let got = self.body_through(part, 0.0, feels);
            self.let_pass(self.soc.clock.t + got as f64 * 60.0);
            slept += got;
            if got < part - 0.01 { break }
            strange = self.a_strange_step().filter(|_| guarded && slept < hours - 0.1);
        }
        let ph = self.me().pheno();
        super::mind::spend(self.me(), &ph, Goal::Sleep, slept);"""),
 ("""        if slept < hours - 0.1 {
            self.toast(Tone::Harm, "Something wet wakes you. It is blood, and it is yours.");
        }
        self.gather(with);
        self.muster();
""","""        if slept < hours - 0.1 && strange.is_none() {
            self.toast(Tone::Harm, "Something wet wakes you. It is blood, and it is yours.");
        }
        self.gather(with);
        self.muster();
        if let Some((her, who)) = strange { self.is_woken_by_her(her, who) }
"""),
)
ed(L+'stage.rs',
 ("""        p.body.knit((hours - secs / 3600.0).max(0.0), &ph.med);
        if p.fate.deathless && !p.made() {""","""        p.body.knit((hours - secs / 3600.0).max(0.0) * knits, &ph.med);
        if p.fate.deathless && !p.made() {"""),
 ("""        let goal = if self.soc.p(a.id).made() { self.really(a, goal) } else { goal };
        let p = self.soc.p_mut(a.id);""","""        let goal = if self.soc.p(a.id).made() { self.really(a, goal) } else { goal };
        let knits = self.soc.knits(a.id);
        let p = self.soc.p_mut(a.id);"""),
)
ed(L+'society.rs',
 ("""                self.haul(id, town, hours, k);
                self.people[i].practise(Skill::Endure, hours);""","""                self.haul(id, town, hours * self.comes_home_with_more(id), k);
                self.people[i].practise(Skill::Endure, hours);"""),
 ("""                let _ = labour(role, 0, skill, hours * with, season, &mut f,""","""                let with = with * self.comes_home_with_more(id);
                let _ = labour(role, 0, skill, hours * with, season, &mut f,"""),
 (""" && self.p(*i).expecting.is_none() && self.trek_of(*i).is_none() && !self.is_away(*i)).map(|i| (far(sel""",""" && self.p(*i).expecting.is_none() && self.trek_of(*i).is_none() && !self.is_away(*i) && !self.is_minded_at_night(*i)).map(|i| (far(sel"""),
)
ed('bloom_core/src/droid/mod.rs',
 ("""        let guard = self.torso.map_or(0.0, |t| t.model().can.guard * t.sound());
        let h = &self.head;""","""        // (whoever has been made into another body does with the whole of it what it was built for: a pack animal has no arm that would count, and a hound has more than two)
        let built = self.into.and(self.torso).map_or((0.0, 0.0), |t| (t.model().can.lift * t.sound(), t.model().can.hit * (0.4 + 0.6 * t.sound())));
        let guard = self.torso.map_or(0.0, |t| t.model().can.guard * t.sound());
        let h = &self.head;"""),
 ("""            speed,
            lift,
""","""            speed,
            lift: lift.max(built.0),
"""),
 ("""            hit: best(&|l| l.model().can.hit * (0.4 + 0.6 * l.sound())),
""","""            hit: best(&|l| l.model().can.hit * (0.4 + 0.6 * l.sound())).max(built.1),
"""),
)
W=L+'wrought/'
ed(W+'mod.rs',
 ("""pub mod acts;
""","""pub mod acts;
pub(in crate::life) mod beasts;
#[cfg(test)]
mod walked;
"""),
 ("""        let parts = if w.id == "roadster" && parts.is_empty() { two_arms([Seat::ArmL, Seat::ArmR].map(|s| Limb { seat: s, grade: 3, ..d.head }).to_vec()) } else { parts };
""","""        let mut parts = parts;
        if matches!(w.id, "roadster" | "burden" | "orderly" | "journeyman") && !parts.iter().any(|l| l.seat.arm()) { parts.extend(two_arms([Seat::ArmL, Seat::ArmR].map(|s| Limb { seat: s, grade: 3, ..d.head }).to_vec())) }
"""),
 ("""        if way != Way::Body {
            (d.torso, d.limbs, d.own) = (None, [None; 4], [0.0; 5]);
            d.berth = Berth::Wrought(no);
        }
""","""        if way != Way::Body {
            (d.torso, d.limbs, d.own) = (None, [None; 4], [0.0; 5]);
            d.berth = Berth::Wrought(no);
        } else {
            d.berth = Berth::Free;
        }
"""),
 ("""        d.remember(Past { when: now, what: Change::Wrought, seat: None, limb: None, by: to });
        q.refitted();
        self.noted(id);
""","""        d.remember(Past { when: now, what: Change::Wrought, seat: None, limb: None, by: to });
        q.refitted();
        if way == Way::Body { self.is_put_on_another_body(id, no) }
        self.noted(id);
"""),
 ("""steel: self.is_the_black_house(m.works), set: if w.id == "brolly" { 0 } else { 2 },""","""steel: self.is_the_black_house(m.works), set: match w.id { "brolly" | "burden" => 0, "post" => r.below(crate::droid::wrought::POSTS.len()) as u8, _ => 2 },"""),
 ("""Some(Drawn { kind: w.id, shape: 0, parts, head: Some(head),""","""Some(Drawn { kind: w.id, shape: if w.id == "post" { print as u8 } else { 0 }, parts, head: Some(head),"""),
 ("""awake: w.way == Way::Awake, set: if w.id == "brolly" { 0 } else { 2 }, ..Drawn::default() })""","""awake: w.way == Way::Awake, set: if matches!(w.id, "brolly" | "burden") { 0 } else { 2 }, ..Drawn::default() })"""),
 ("""    #[serde(skip)]
    pub sees: Option<[f32; 3]>,
}
""","""    #[serde(skip)]
    pub sees: Option<[f32; 3]>,
    /// of whoever dresses wounds: on which day it was last, and how many there were of them
    #[serde(skip_serializing_if = "nobody_yet")]
    pub today: (i32, u8),
}
fn nobody_yet(v: &(i32, u8)) -> bool {
    v.1 == 0
}
"""),
 ("""tells: None, sees: None,
        };""","""tells: None, sees: None, today: (0, 0),
        };"""),
 ("""            kind: self.ware().id, shape: 0, parts""","""            kind: self.ware().id, shape: if self.kind == "post" { self.set } else { 0 }, parts"""),
)
ed(W+'given.rs',
 ("""/// Is there anybody yet who knows how to be that?
pub fn can_be_had(w: &Ware) -> bool {
    matches!(w.goes, Goes::Rolls(_))
}""","""/// Is there anybody yet who knows how to be that?
pub fn can_be_had(w: &Ware) -> bool {
    matches!(w.goes, Goes::Rolls(_) | Goes::Walks(_))
}"""),
 ("""                debug_assert!(way == Way::Body);
                let q = self.p_mut(who);
                q.follows = to;
                self.put_android(who, Berth::Free, at.into());
""","""                debug_assert!(way == Way::Body);
                // (of the house from now on, like anybody whom somebody has bought; and whoever plays has them behind them at once)
                self.give_android(who, to);
                self.p_mut(who).follows = if to == PLAYER { to } else { 0 };
                self.put_android(who, Berth::Free, at.into());
"""),
)
ed(W+'acts.rs',
 ("""    pub(super) goes_home: Vec<u32>,
""","""    pub(super) goes_home: Vec<u32>,
    /// what those have in mind who go about on another body (`beasts`)
    pub(super) out: FxHashMap<Id, super::beasts::Out>,
"""),
)
ed(W+'whereis.rs',
 ("""        self.they_go_home();
""","""        self.they_go_home();
        self.soc.they_go_through_their_houses();
"""),
 ("""        if turn % 10 == 9 { self.she_stands_at_the_door() }
""","""        if turn % 10 == 9 { self.she_stands_at_the_door() }
        if turn % 10 == 4 { self.they_go_about() }
"""),
)
ed(W+'words.rs',
 ("""        "longeye" => [Never, Never, Never, Never, Any],
""","""        "longeye" => [Never, Never, Never, Never, Any],
        "hound" => [Any, Never, Never, Never, Indoors],
        "burden" => [Never, Never, Never, Walks, Any],
        "scout" => [Never, Out, Never, Never, Out],
        "orderly" => [Never, Never, Never, Never, Any],
        "post" => [Any, Any, Any, Out, Any],
"""),
)
B='bloom_godot/src/'
ed(B+'gard.rs',
 ("""            Order::NotIn => format!("tell {} to say that there is nobody in", who(w)),
""","""            Order::NotIn => format!("tell {} to say that there is nobody in", who(w)),
            Order::Look => format!("say to {} what there is to be seen from up there", who(w)),
            Order::Seek(o) => format!("find {}", who(o)),
"""),
)
ed(B+'goods.rs',
 ("""filter_map(|d| seen(note(&d))).collect()
}
/// Hang it on them""","""filter_map(|d| seen(note(&d)))
        // (and what is their own, on somebody who goes about on another body: a back, two hands on two lids)
        .chain(soc.borne_by(who).iter().filter_map(|d| seen(note(d)))).collect()
}
/// Hang it on them"""),
)
ed(B+'sim.rs',
 ("""filter(|i| st.soc.p(*i).wear.items.iter().any(|g| g.wrought != 0)).map(|i| (i, crate::goods::worn_by(&st.soc, i))).collect();""","""filter(|i| st.soc.p(*i).wear.items.iter().any(|g| g.wrought != 0) || st.soc.on_another_body(*i).is_some()).map(|i| (i, crate::goods::worn_by(&st.soc, i))).collect();"""),
)
