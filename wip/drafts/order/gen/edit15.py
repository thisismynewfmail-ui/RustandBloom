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
edit(W+'copies.rs',[
 ("""        let t = self.time;
        self.soc.works.called.retain(|c| t - c.1 < CALLED && t >= c.1);
""","""        // (and in the hall by the street a number: once an hour, as long as something lies there that somebody has ordered)
        if let Some(at) = g.find("pickup").and_then(|s| self.soc.room_of(l, s)).map(|r| r.transform_point3(Vec3::new(-3.4, 3.3, 2.4))).filter(|at| at.distance(you) < 32.0) {
            let hour = (self.soc.clock.t / 60.0).floor() as i64;
            calls.extend(m.orders.iter().filter(|o| o.lot != 0).filter_map(|o| Some((o, o.things.iter().find(|t| t.come == super::wishes::Come::Ready)?))).nth(hour as usize % 7).or_else(|| m.orders.iter().filter(|o| o.lot != 0).find_map(|o| Some((o, o.things.iter().find(|t| t.come == super::wishes::Come::Ready)?))))
                .map(|(o, t)| (BY_NUMBER | hour, at, format!("Number {}. {}.", o.lot.to_string().chars().map(|c| super::talk::times(c.to_digit(10).unwrap_or(0)).replace("no", "nought")).collect::<Vec<_>>().join(" "), capital(&super::pickup::where_that_is(t.door))))));
        }
        let (t, long) = (self.time, 60.0 / self.soc.pace.max(0.01));
        self.soc.works.called.retain(|c| t - c.1 < if c.0 & BY_NUMBER != 0 { long } else { CALLED } && t >= c.1);
"""),
 ("""const CALLED: f32 = 25.0;
""","""const CALLED: f32 = 25.0;
/// What is called once in an hour of the clock on the wall, and not again until the next.
const BY_NUMBER: i64 = 1 << 40;
"""),
])
edit(W+'roads.rs',[
 ("""        self.has_come_as_far_as(l, d.order, m.id, if stop > boxes { Come::Tried } else { Come::Making(stop) });
    }
""","""        self.has_come_as_far_as(l, d.order, m.id, if stop > boxes { Come::Tried } else { Come::Making(stop) });
        self.somebody_has_come_along(l, s, d.order, self.table(l, t).map_or(0, |w| w.who));
    }
    /// Whoever has signed for them has come along, and stands at the rail before one of the boxes: they have been seen. It takes a third of the fear off whoever is fond of them; and whoever has reason to be afraid of them has a third more.
    /// (Of the people of the town one in four comes along.)
    fn somebody_has_come_along(&mut self, l: Place, s: St, order: u32, who: Id) {
        if who == 0 || !self.p(who).wakeful() { return; }
        let Some(by) = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).filter(|o| o.wish.as_ref().is_some_and(|w| !w.along)).map(|o| o.by) else { return };
        let there = if by == PLAYER { self.stands_before_it(l, s, by) } else { by != 0 && self.p(by).alive() && crate::rng::hash01(self.seed, &[by as i64, order as i64, 0xA1006]) < 0.25 };
        if !there { return; }
        if let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order)).and_then(|o| o.wish.as_mut()) { w.along = true; }
        let (like, now) = (self.p(who).tie(by).map_or(0.0, |t| t.like), self.clock.t);
        let k = if like >= FOND { 2.0 / 3.0 } else if like < -0.1 { 4.0 / 3.0 } else { return };
        let q = self.p_mut(who);
        q.mood.fear = (q.mood.fear * k).min(1.0);
        q.note(now, if k < 1.0 { "They have come along. I could see them the whole time, up at the rail. I held quite still, so that they should not worry.".into() } else { "They stood up at the rail and looked on. I had hoped that it would be anybody else.".to_string() }, 0.6, vec![by]);
    }
"""),
 ("""impl Society {
    /// What lies on the cloth of such a table, as far as it has got""","""/// So much somebody has to like whoever has come along that it is a help.
const FOND: f32 = 0.30;

impl Society {
    /// What lies on the cloth of such a table, as far as it has got"""),
])
edit(W+'wishes.rs',[
 ("""    /// since when they have been waited for at the place where she is asked, by the clock of the house; and whether the box has rung for them
    pub waits: u64,
    pub rung: bool,
""","""    /// since when they have been waited for at the place where she is asked, by the clock of the house; and whether the box has rung for them
    pub waits: u64,
    pub rung: bool,
    /// they have come along, and she has seen them
    pub along: bool,
"""),
])
edit(W+'pickup.rs',[
 ("""        self.works.mills.handed.push(Handed { no, shape, to: c.by, lot: l });
""","""        self.works.mills.handed.push(Handed { no, shape, to: c.by, lot: l });
        // (somebody of the town says something to it, before they have it in their hand or after)
        if c.by > PLAYER && self.live.contains(&c.by) {
            let v: &[&str] = if who != 0 { &SAID_TO_HER } else { &SAID_OF_IT };
            self.works.aloud.push((c.by, who, v[hash(self.seed, &[c.by as i64, no as i64, 0x5A1D7]) as usize % v.len()].to_string(), 0.5));
        }
"""),
 ("""impl Society {
    /// So many that can speak are about from that works""","""/// What the people of the town say at the counter to whoever they have fetched there; and of what has nobody in it.
const SAID_TO_HER: [&str; 7] = [
    "There you are. It is not far.", "You will want to see where you are going to be. It is by the window.", "Nobody is going to stare at you. I have told them.", "Say something, so that I know it is you.",
    "We shall go round by the river. You always liked that.", "I did not know whether one says good evening. Good evening.", "I had cleared a shelf. Now I think that you had better be in the kitchen, with us.",
];
const SAID_OF_IT: [&str; 6] = ["So that is what is left of it.", "It is lighter than I thought.", "They said that one need not whisper.", "Well. It will be of use.", "It says her name on it. I had not thought of that.", "Is there no bag for it? Then I shall carry it like this."];

impl Society {
    /// So many that can speak are about from that works"""),
 ("""    /// The nearest box on a wall rings, and it is whoever is in it.""","""    /// After six days, or three if there is no patience in them, whoever is in something asks whoever has it to have them taken out of it: once. If nothing comes of it they do not ask again.
    pub(in crate::life) fn asks_to_be_taken_out(&mut self, no: u32, by: Id) -> Option<String> {
        let w = self.soc.page(no).filter(|w| !w.begged && w.who != 0 && by != 0 && w.last.1 == by)?;
        let (who, since) = (w.who, self.soc.clock.t - w.made);
        let q = self.soc.p(who);
        let hasty = q.has_tag("hot-tempered") || q.nature().temper.self_control < -0.2;
        if since < if hasty { 3.0 } else { 6.0 } * DAY || !q.wakeful() { return None; }
        self.soc.page_mut(no)?.begged = true;
        // (where there is no such counter in the world nobody can have heard of it)
        self.soc.works.mills.plans.iter().find(|(_, g)| g.find("pickup").is_some())?;
        let v = ["I have thought about it for some days now. Would you have me taken out of it? They do that where the little doors are. It is twenty coins. I shall only ask the once.",
            "There is something that I should like to ask, and you may say no. They can take one out of it again, where you fetched me. I should be on a plain body, and I should not mind that. That is all. I have asked.",
            "I am told that it can be undone. It costs twenty. I would not say so if I had not thought it over."];
        Some(v[hash(self.soc.seed, &[no as i64, who as i64, 0xA5C]) as usize % v.len()].into())
    }
    /// The nearest box on a wall rings, and it is whoever is in it."""),
])
edit('bloom_core/src/life/wrought/mod.rs',[
 ("""    /// for how many nights nobody has found it
    #[serde(skip_serializing_if = "nought")]
    pub missed: u8,
""","""    /// for how many nights nobody has found it
    #[serde(skip_serializing_if = "nought")]
    pub missed: u8,
    /// whoever is in it has asked once to be taken out of it again (`life/mill/pickup.rs`)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub begged: bool,
"""),
])
edit('bloom_core/src/life/wrought/acts.rs',[
 ("""        let now = self.soc.clock.t;
        self.unsaid.due.retain(|_, d| d.2 > now);
""","""        if let Some((who, by, at, text)) = v.iter().copied().find_map(|(_, no, who, by, at)| self.asks_to_be_taken_out(no, by).map(|t| (who, by, at, t))) {
            self.is_heard(who, by, at, text, 0.5);
            return;
        }
        let now = self.soc.clock.t;
        self.unsaid.due.retain(|_, d| d.2 > now);
"""),
])
print('ok')
