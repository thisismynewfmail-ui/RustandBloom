# the four who stand at home: four pieces of furniture, a place for a head in each, and what is done with them
import sys
ROOT=sys.argv[1]+'/'; R='rust/crates/bloom_core/src/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed(R+'world/props.rs',
 ("""    DESK_SLIP "slip off a desk" Read(0.1), true false [3.6 1.6 13.0] 0.1 0.0 ["worksslip"] {MODERN 0 4} goods::slips::slip;
}""","""    DESK_SLIP "slip off a desk" Read(0.1), true false [3.6 1.6 13.0] 0.1 0.0 ["worksslip"] {MODERN 0 4} goods::slips::slip;
    // ---- whoever goes home with people, out of the great works: nobody finds one of these in a house by chance (`life/wrought/home.rs`)
    DOORWARD "doorward" Ring, false false [20.0 29.0 15.0] 180.0 0.1 ["madeathome"] {MODERN 0 4} goods::heads::doorward;
    NIGHT_WATCH "night watch" Read(0.05), false true [19.0 66.0 18.0] 150.0 0.0 ["madeathome"] {MODERN 0 4} goods::heads::night_watch;
    JOURNEYMAN "journeyman" Bench(ST_WORKBENCH), false true [51.0 54.0 24.0] 220.0 0.0 ["madeathome"] {MODERN 0 4} goods::heads::journeyman;
    WIRELESS "wireless" Read(0.2), false true [24.0 22.0 13.5] 160.0 0.3 ["madeathome"] {MODERN 0 4} goods::heads::wireless;
}"""),
)
p=ROOT+'rust/crates/bloom_core/ledger/furniture.txt'; t=open(p).read()
if 'night watch' not in t: open(p,'w').write(t+('' if t.endswith('\n') else '\n')+'doorward\nnight watch\njourneyman\nwireless\n')
ed(R+'world/goods/heads.rs',
 ("""pub const FORTUNE: [Seat; 1] = [seat(0.0, 33.0, 0.6)];
""","""pub const FORTUNE: [Seat; 1] = [seat(0.0, 33.0, 0.6)];
pub const DOORWARD: [Seat; 1] = [seat(1.28, 6.56, -0.48)];
pub const NIGHT_WATCH: [Seat; 1] = [seat(0.0, 46.4, 0.0)];
pub const JOURNEYMAN: [Seat; 1] = [seat(0.0, 34.08, 4.16)];
pub const WIRELESS: [Seat; 1] = [seat(3.2, 3.14, 0.32)];
"""),
 ("""/// Nobody meant this for a machine. A mound of rust""","""/// Beside a front door at home: the board it hangs on, a sill, and the two sides of the box. The flap, the hood, and whose hand comes out of the door for a handle are not here.
pub fn doorward(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    stand(m, [0.04, 0.005, 0.182], [0.570, 0.850, 0.022], w.iron);
    stand(m, [0.04, 0.075, 0.012], [0.548, 0.018, 0.326], w.case);
    for x in [-0.222f32, 0.302] { stand(m, [x, 0.135, 0.042], [0.018, 0.608, 0.258], w.case); }
}
/// Where two paths meet: a foot, a post, three rings round it. The roof goes round with whoever is under it.
pub fn night_watch(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    round(m, [0.0, 0.0, 0.0], 0.205, 0.016, w.iron);
    round(m, [0.0, 0.016, 0.0], 0.066, 0.085, w.iron);
    stand(m, [0.0, 0.06, 0.0], [0.060, 1.24, 0.060], w.bone);
    for y in [0.385f32, 0.785, 1.135] { round(m, [0.0, y, 0.0], 0.050, 0.030, w.iron); }
}
/// A bench with nobody at it as yet: a board, four legs, two rails.
pub fn journeyman(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let wood: Of = if s.culture == 3 { w.iron } else { ("hide", hx(0x8A6A54)) };
    stand(m, [0.0, 0.808, -0.010], [1.550, 0.048, 0.662], wood);
    for x in [-0.68f32, 0.68] { for z in [-0.27f32, 0.25] { stand(m, [x, 0.0, z], [0.062, 0.810, 0.062], wood); } }
    for z in [-0.27f32, 0.25] { stand(m, [0.0, 0.172, z], [1.320, 0.052, 0.038], wood); }
}
/// A cabinet such as everybody has, seen from behind: a floor, two sides, a back. What is in the arch at the front of it is not here.
pub fn wireless(m: &mut M, s: &Look, _: f32) {
    let w = dress(s);
    let wood: Of = if s.culture == 3 { w.iron } else { ("hide", hx(0x8A6A54)) };
    stand(m, [0.0, 0.032, 0.0], [0.704, 0.014, 0.400], wood);
    stand(m, [0.0, 0.034, 0.198], [0.690, 0.630, 0.008], wood);
    for x in [-0.351f32, 0.351] { stand(m, [x, 0.034, 0.0], [0.013, 0.630, 0.400], wood); }
}

/// Nobody meant this for a machine. A mound of rust"""),
)
ed(R+'world/berths.rs',
 ("""        p::HEAD_HEAP => &heads::HEAP,
        _ => &[],""","""        p::HEAD_HEAP => &heads::HEAP,
        p::DOORWARD => &heads::DOORWARD,
        p::NIGHT_WATCH => &heads::NIGHT_WATCH,
        p::JOURNEYMAN => &heads::JOURNEYMAN,
        p::WIRELESS => &heads::WIRELESS,
        _ => &[],"""),
 ("""        p::HEAD_KIOSK => Trade::Answer,
""","""        p::HEAD_KIOSK | p::WIRELESS => Trade::Answer,
"""),
 ("""        p::DOOR_NICHE => Trade::Door,
""","""        p::DOOR_NICHE | p::DOORWARD => Trade::Door,
"""),
 ("""        p::HEAD_SHELF | p::WAKING_FRAME | p::HEAD_HEAP => Trade::Wait,
""","""        p::HEAD_SHELF | p::WAKING_FRAME | p::HEAD_HEAP | p::NIGHT_WATCH | p::JOURNEYMAN => Trade::Wait,
"""),
 ("""        p::HEAD_HEAP => "heap",
        _ => return None,""","""        p::HEAD_HEAP => "heap",
        p::DOORWARD => "doorward",
        p::NIGHT_WATCH => "nightwatch",
        p::JOURNEYMAN => "journeyman",
        p::WIRELESS => "wireless",
        _ => return None,"""),
 ("""p::DOOR_NICHE, p::FORTUNE_BOX, p::HEAD_HEAP].into_iter().find(|k| make_of(*k) == Some(make))
}""","""p::DOOR_NICHE, p::FORTUNE_BOX, p::HEAD_HEAP, p::DOORWARD, p::NIGHT_WATCH, p::JOURNEYMAN, p::WIRELESS].into_iter().find(|k| make_of(*k) == Some(make))
}
/// Is that a box beside a door, with somebody in it who says who is in?
pub fn is_by_a_door(kind: u16) -> bool {
    matches!(kind, p::DOOR_NICHE | p::DOORWARD)
}"""),
)
L=R+'life/'
ed(L+'porter.rs',
 ("""            p::HEAD_SHELF => vec![Verb::Store],
            _ => super::closely::disguise(q),""","""            p::HEAD_SHELF => vec![Verb::Store],
            k if super::wrought::home::AT_HOME.contains(&k) => self.with_whoever_stands_there(q),
            _ => super::closely::disguise(q),"""),
 ("""        let awake = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()).map(|v| v.1);
        let what = match (q.kind, v) {""","""        if super::wrought::home::AT_HOME.contains(&q.kind) { return self.asks_whoever_stands_there(v, q) }
        let awake = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()).map(|v| v.1);
        let what = match (q.kind, v) {"""),
 ("""self.about(at, 3.2, 3.0, |q| q.kind == p::DOOR_NICHE)""","""self.about(at, 3.2, 3.0, |q| berths::is_by_a_door(q.kind))"""),
)
ed(L+'doing.rs',
 ("""                p::DOOR_NICHE => if self.soc.told_to_lie(a.id).is_some() { -1.0 }""","""                p::DOOR_NICHE | p::DOORWARD => if self.soc.told_to_lie(a.id).is_some() { -1.0 }"""),
 ("""                if quiet && by == PLAYER && how == "answer" { w.after.push(After::Reads(""","""                if q.kind == p::DOORWARD { self.has_been_at_the_door(id, by, q) }
                if quiet && by == PLAYER && how == "answer" { w.after.push(After::Reads("""),
 ("""            p::DOOR_NICHE => "answer",
            p::FORTUNE_BOX => if grown""","""            p::DOOR_NICHE | p::DOORWARD => "answer",
            p::FORTUNE_BOX => if grown"""),
 ("""            if q.kind == p::DOOR_NICHE && self.is_about(prop)""","""            if berths::is_by_a_door(q.kind) && self.is_about(prop)"""),
 ("""p::HEAD_KIOSK => Act::Explain, p::DOOR_NICHE => Act::Open,""","""p::HEAD_KIOSK => Act::Explain, p::DOOR_NICHE | p::DOORWARD => Act::Open,"""),
 ("""self.about(door, 4.5, 3.5, |q| q.kind == p::DOOR_NICHE)""","""self.about(door, 4.5, 3.5, |q| berths::is_by_a_door(q.kind))"""),
 ("""p::HEAD_CRADLE => 0.8, p::DOOR_NICHE => 0.8, _ => return };""","""p::HEAD_CRADLE => 0.8, p::DOOR_NICHE | p::DOORWARD => 0.8, _ => return };"""),
 ("""        if q.kind != p::DOOR_NICHE && (home""","""        if !berths::is_by_a_door(q.kind) && (home"""),
 ("""p::DOOR_NICHE => knows(&*self, *w), _ => true };""","""p::DOOR_NICHE | p::DOORWARD => knows(&*self, *w), _ => true };"""),
 ("""p::FORTUNE_BOX | p::DOOR_NICHE | p::HEAD_HEAP => 6.0,""","""p::FORTUNE_BOX | p::DOOR_NICHE | p::DOORWARD | p::HEAD_HEAP => 6.0,"""),
 ("""            p::DOOR_NICHE => if l.is_some_and(|l| p.home""","""            p::DOOR_NICHE | p::DOORWARD => if l.is_some_and(|l| p.home"""),
)
ed(L+'handle.rs',
 ("""                self.hear(sound, at, 0.4);
                self.at_bench = None;
                Then::OpenBench(b)
""","""                self.hear(sound, at, 0.4);
                // (at hers one is lent a hand: `wrought::home`)
                self.at_bench = (q.kind == p::JOURNEYMAN).then(|| (q.pos[0].floor() as i32, (q.pos[1] + 0.5).floor() as i32, q.pos[2].floor() as i32));
                Then::OpenBench(b)
"""),
)
ed(L+'stage.rs', ("""    fn door_near(&self, at: Vec3, r: i32)""","""    pub(super) fn door_near(&self, at: Vec3, r: i32)"""))
ed(L+'hands.rs',
 ("""    Baskets, Point, Shown }""","""    Baskets, Point, Shown,
    // whoever stands at home with somebody (`wrought::home`): who has been, and one of eleven days
    Been, Dial }"""),
 ("""Verb::Shown => "Hold out what you have",
""","""Verb::Shown => "Hold out what you have",
            Verb::Been => "Ask who has been", Verb::Dial => "Turn the dial",
"""),
 ("""                let k = self.me().skill(Skill::Stealth);
                let own = 0.35 + 0.6 * k;""","""                if self.holds_on_to_the_hand(PLAYER, c) {
                    return Then::Say("Something has you by the wrist. It is a hand, and it comes out of the door.".into());
                }
                let k = self.me().skill(Skill::Stealth);
                let own = 0.35 + 0.6 * k;"""),
)
ed(L+'owners.rs',
 ("""        let w = self.works.wants.get(&id).filter(|w| w.aim == Aim::Lift)?;""","""        let w = self.works.wants.get(&id).filter(|w| w.aim == Aim::Lift)?;
        // (nobody goes in where there is somebody beside the door who does not sleep: `wrought::home`)
        if self.p(w.whom).home.is_some_and(|h| self.has_a_doorward((h.town, h.lot))) { return None }"""),
)
ed(L+'society.rs',
 ("""&& !self.is_minded_at_night(*i)).map(|i| (far(sel""","""&& !self.is_minded_at_night(*i) && !self.is_watched_over(self.whereabouts(*i))).map(|i| (far(sel"""),
)
W=L+'wrought/'
ed(W+'mod.rs',
 ("""pub(in crate::life) mod beasts;
""","""pub(in crate::life) mod beasts;
pub mod home;
#[cfg(test)]
mod stood;
"""),
 ("""    pub bench: Vec<(u16, f32)>,
""","""    pub bench: Vec<(u16, f32)>,
    /// and since when she has been at what lies uppermost
    #[serde(skip_serializing_if = "never")]
    pub since: f64,
    /// of whoever keeps a door: the last who came
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub came: Vec<home::Came>,
"""),
 ("""points: m.points, bench: vec![], free:""","""points: m.points, bench: vec![], since: 0.0, came: vec![], free:"""),
)
ed(W+'acts.rs',
 ("""    pub(super) out: FxHashMap<Id, super::beasts::Out>,
""","""    pub(super) out: FxHashMap<Id, super::beasts::Out>,
    /// whose hand has the player's at a door: which piece of furniture, where, and until when; and how often one of them has been asked (`home`)
    pub(super) held: (u32, Vec3, f32),
    pub(super) rounds: FxHashMap<u32, usize>,
"""),
)
ed(W+'whereis.rs',
 ("""        self.soc.they_go_through_their_houses();
""","""        self.soc.they_go_through_their_houses();
        self.soc.the_names_are_heard();
"""),
 ("""        if turn % 10 == 4 { self.they_go_about() }
""","""        if turn % 10 == 4 { self.they_go_about() }
        if turn % 10 == 6 { self.they_stand_there() }
        if turn % 5 == 2 { self.it_is_held() }
        if slept || turn % 200 == 151 { self.soc.they_work_on() }
"""),
)
ed(W+'words.rs',
 ("""        "post" => [Any, Any, Any, Out, Any],
""","""        "post" => [Any, Any, Any, Out, Any],
        "doorward" => [Never, Never, Day, Never, Never],
        "nightwatch" => [Never, Dawn, Never, Never, Never],
        "journeyman" => [Never, Never, Never, Any, Never],
        "wireless" => [Never, Never, Any, Never, Never],
"""),
)
B='rust/crates/bloom_godot/src/'
ed(B+'play.rs',
 ("""    /// What the four squares of the lap would make: a recipe index or -1.
    #[func]""","""    /// Is there somebody at that bench who would go on with something? Their name; and what comes of it when something is left to them.
    #[func]
    fn goes_on(&self) -> GString {
        GString::from(&self.stage(|st| st.would_go_on_with_it().and_then(|no| st.soc.soul_of(no)).map(|w| st.soc.p(w).given.clone())).flatten().unwrap_or_default())
    }
    #[func]
    fn leave_it(&self, index: i64) -> GString {
        GString::from(&self.stage(|st| st.is_left_to_her(index.max(0) as usize).unwrap_or_else(|e| e)).unwrap_or_default())
    }
    /// What the four squares of the lap would make: a recipe index or -1.
    #[func]"""),
)
