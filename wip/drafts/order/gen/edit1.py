# the first round of small changes in the files that are there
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

edit('pickup.rs',[
 ("self.drop_there(s, at + Vec3::Y * 0.6);","self.drop_at(s, at + Vec3::Y * 0.6, Vec3::ZERO);"),
 ("self.drop_there(s, at + Vec3::Y * 0.3);","self.drop_at(s, at + Vec3::Y * 0.3, Vec3::ZERO);"),
])
edit('mod.rs',[
 ("""    /// which of somebody's things each of the things of the score is (`station::Job::things`), as it was when it began
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<belongings::Held>,
}""","""    /// which of somebody's things each of the things of the score is (`station::Job::things`), as it was when it began
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<belongings::Held>,
    /// at the little doors: whoever has come, and for what (`pickup.rs`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<pickup::Call>,
}"""),
 ("""    #[serde(default)]
    pub asked: (f64, f64),
}
/// What somebody can turn there""","""    #[serde(default)]
    pub asked: (f64, f64),
    /// who stands before the little doors, and waits for the arm; and on which day the blind has last come down at four (`pickup.rs`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counter: Vec<pickup::Call>,
    #[serde(default, skip_serializing_if = "is_no_day")]
    pub four: i64,
}
fn is_no_day(n: &i64) -> bool {
    *n == 0
}
/// What somebody can turn there"""),
 ("""dials: [None; 3], due: 0, asked: (0.0, 0.0),
        }""","""dials: [None; 3], due: 0, asked: (0.0, 0.0),
            counter: vec![], four: 0,
        }"""),
 ("""    /// where the player has been, and when
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub been: Vec<(Place, f64)>,""","""    /// where the player has been, and when
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub been: Vec<(Place, f64)>,
    /// what has been handed over at Pickup, and is put into somebody's hands at the next step; and for what the box on the wall is to ring: which works, which order, which number
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<pickup::Handed>,
    #[serde(skip)]
    pub rings: Vec<(Place, u32, u32)>,"""),
 ("""        for (a, b) in &mut self.promised { re(a); re(b); }""","""        for (a, b) in &mut self.promised { re(a); re(b); }
        for h in &mut self.handed { re(&mut h.to); }"""),
 ("""        for (_, t) in &mut self.tasks { re(&mut t.hands); }""","""        for (_, t) in &mut self.tasks { re(&mut t.hands); if let Some(c) = &mut t.call { re(&mut c.by); } }
        for c in &mut self.counter { re(&mut c.by); }"""),
])
edit('fitted.rs',[
 ("""#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum As {""","""#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum As {"""),
 ("""    pub(super) fn is_built(&mut self, l: Place, house: u8) {
""","""    pub(super) fn is_built(&mut self, l: Place, house: u8) {
        if plan::is_great(house) { return self.a_great_one_is_built(l, house); }
"""),
 ("""    pub(in crate::life) fn is_full_of_people(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
""","""    pub(in crate::life) fn is_full_of_people(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
        if g.gears.is_some() { return self.a_great_one_is_full(l); }
"""),
 ("""    pub(in crate::life) fn stands_ready(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
""","""    pub(in crate::life) fn stands_ready(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
        // (a great house stands ready at any hour: its wheels have never stood still)
        if g.gears.is_some() { return; }
"""),
 ("    fn somebody_with_a_past(&mut self,","    pub(super) fn somebody_with_a_past(&mut self,"),
 ("    fn what_came_off(&mut self,","    pub(super) fn what_came_off(&mut self,"),
 ("    fn whoever_runs_it(&mut self,","    pub(super) fn whoever_runs_it(&mut self,"),
])
edit('run.rs',[
 ("""    static ALL: [OnceLock<Vec<OnceLock<Option<Bones>>>>; 2] = [const { OnceLock::new() }; 2];
    let h = house.min(1);""","""    static ALL: [OnceLock<Vec<OnceLock<Option<Bones>>>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let h = house.min(plan::HOUSES - 1);"""),
 ("""    static BOTH: [OnceLock<Arc<Graph>>; 2] = [const { OnceLock::new() }; 2];
    let h = house.min(1);
    BOTH[h as usize]""","""    static ALL: [OnceLock<Arc<Graph>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let h = house.min(plan::HOUSES - 1);
    ALL[h as usize]"""),
 ("""    pub ends: Vec<Option<(How, Vec3, f32)>>,
    /// of a thing that is put down on the belt behind the row""","""    pub ends: Vec<Option<(How, Vec3, f32)>>,
    /// when a head comes off, if one does: in a great house that falls on a beat of the wall (`Works::slow`)
    pub hinge: Option<Ms>,
    /// of a thing that is put down on the belt behind the row"""),
 ("""        g.deeds.sort_by_key(|d| d.0);
        g.deeds.truncate(250);""","""        g.deeds.sort_by_key(|d| d.0);
        g.deeds.truncate(250);
        g.hinge = g.deeds.iter().find(|d| matches!(d.1, Deed::Off(Part::Head, _))).map(|d| d.0);"""),
 ("""        if let Some(s) = g.find(match what { What::Frame => "hang", What::Head => "vault", _ => "yard" }) { self.works.keep(s, t, None); }""","""        if let Some(s) = named(g, match what { What::Frame => "hang", What::Head | What::Table | What::Work | What::Ware => "vault", _ => "yard" }) { self.works.keep(s, t, None); }"""),
 ("""        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return };
        let full = self.works.mills.at_full_stretch(l, self.clock.t);
        if let Some(m) = self.works.mills.at_mut(l) { m.works.rules.full = full; }
        self.comes_in(l, g);""","""        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return };
        let full = self.works.mills.at_full_stretch(l, self.clock.t);
        if let Some(m) = self.works.mills.at_mut(l) { m.works.rules.full = full; }
        if g.gears.is_some() { self.comes_into_a_great_one(l, g); }
        self.comes_in(l, g);"""),
 ("""        if post.id == "weigh" && self.weighs_somebody(l, g, s) { return; }
        if post.id == "tally" { self.somebody_asks(l, g, s); return; }""","""        if post.make == "weigh" && self.weighs_somebody(l, g, s) { return; }
        if post.make == "tally" { self.somebody_asks(l, g, s); return; }
        if post.make == "pickup" && self.sees_to_whoever_has_come(l, g, s) { return; }"""),
 ("""        let Some(m) = self.works.mills.at(l) else { return };
        let mut v = m.works.offers(g, s);
        self.what_there_is_to_be_said(l, g, s, &mut v);""","""        let Some(m) = self.works.mills.at(l) else { return };
        let mut v = m.works.offers(g, s);
        // (somebody has said that they will ask her themselves, and is on their way)
        if g.gears.is_some() && self.waits_for_whoever_asks(l, g, s, &v) { return; }
        self.what_there_is_to_be_said(l, g, s, &mut v);"""),
 ("""        let Some(b) = bones(house, s) else { return };
        let Some(n) = b.make.option(o.option) else { return };""","""        let Some(b) = bones(house, s) else { return };
        // (let by, on the beat of the house, and nothing is done to them: in a great one that is a job like any other)
        let by = g.gears.is_some() && o.option == bloom_mill::works_great::BY;
        let Some(n) = b.make.option(o.option).or(by.then_some(255)) else { return };"""),
 ("""        if post.id == "sorter" {
            if let Some((d, who)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(*o.toks.first()?)).map(|t| (t.c.docket.clone(), t.c.who().unwrap_or(0))) {
                letter = if d.letter == Letter::None { self.which_letter(l, &d, who, o.option) } else { d.letter };""","""        if post.make == "sorter" && !by {
            if let Some((d, who)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(*o.toks.first()?)).map(|t| (t.c.docket.clone(), t.c.who().unwrap_or(0))) {
                // (in a great house one in five of them is to become something, and she says into what: an M)
                let what = if g.gears.is_some() && d.letter == Letter::None { self.is_to_become(l, &d) } else { None };
                if let (Some(w), Some(t)) = (what, o.toks.first()) { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(*t).c.docket.how = w.into(); } }
                letter = if what.is_some() { Letter::M } else if d.letter == Letter::None { self.which_letter(l, &d, who, o.option) } else { d.letter };"""),
 ("""                if o.option == "plead" { letter = self.after_all(l, &d, who, letter); }""","""                if o.option == "plead" && letter != Letter::M { letter = self.after_all(l, &d, who, letter); }"""),
 ("""        let mut near: Vec<(u16, Tok)> = if post.id != "hopper" { vec![] }""","""        let mut near: Vec<(u16, Tok)> = if post.make != "hopper" { vec![] }"""),
 ("""        let t = Task { option: o.option.into(), job, hands: hand, slow, order, letter, near: near.into_iter().map(|n| n.1).collect(), goods: goods.clone() };
        let p = Arc::new(Going::of(b, &t));
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (one job in some hundreds sticks: more of them when everything has to be quick)
        let jam = (m.works.dice(m.works.jobs, 0x7A3) < 0.0015 + 0.004 * m.works.rules.haste && !matches!(post.id, "weigh" | "tally" | "vault")).then_some(p.long / 2);""","""        let mut t = Task { option: o.option.into(), job, hands: hand, slow, order, letter, near: near.into_iter().map(|n| n.1).collect(), goods: goods.clone(), call: None };
        let p = Arc::new(if g.gears.is_some() { self.on_the_beat(l, g, s, b, &mut t, &o) } else { Going::of(b, &t) });
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (one job in some hundreds sticks: more of them when everything has to be quick)
        let odds = if g.gears.is_some() { m.works.sticks(g, s) } else { 0.0015 + 0.004 * m.works.rules.haste };
        let jam = (!by && m.works.dice(m.works.jobs, 0x7A3) < odds && !matches!(post.make, "weigh" | "tally" | "vault" | "pickup")).then_some(p.long / 2);"""),
 ("""    /// Of those behind the Intake: the things that it is about, one by one, so that the score knows how large they are""","""    /// In a great house everything falls on the beat: a job there is as much longer as its row, or its road, has time for it (`Works::slow`), and whoever is only let by stands there for eight beats.
    fn on_the_beat(&mut self, l: Place, g: &Graph, s: St, b: &Bones, t: &mut Task, o: &Offer) -> Going {
        use bloom_mill::works_great::{BY, BYS};
        let Some(m) = self.works.mills.at(l) else { return Going::default() };
        let beat = m.works.flow.pulse.beat() as Ms;
        // (a table that is let by stands there for as long as the stroke lasts, and is looked at; a machine that knows nothing of that does nothing for eight beats)
        if o.option == BY && !bloom_mill::works_great::stands_a_table(g.posts[s as usize].make) { return Going { long: beat * BYS, ..Going::default() }; }
        t.slow = 1.0;
        let plain = Going::of(b, t);
        let alone = if matches!(g.posts[s as usize].runs, Runs::Nobody) || t.hands != 0 || m.unseen() { 1.0 } else { 1.15 };
        t.slow = m.works.slow(g, s, plain.long as f32 / 1000.0, plain.hinge.map(|h| h as f32 / 1000.0)) * alone;
        if (t.slow - 1.0).abs() < 1e-3 { plain } else { Going::of(b, t) }
    }
    /// Of those behind the Intake: the things that it is about, one by one, so that the score knows how large they are"""),
 ("""            // (half a metre each way; whoever is in it has their face on the front)
            What::Cube => (Part::Torso.bit() | if d.some { Part::Head.bit() } else { 0 }, 1.0),""","""            // (half a metre each way; whoever is in it has their face on the front)
            What::Cube => (Part::Torso.bit() | if d.some { Part::Head.bit() } else { 0 }, 1.0),
            // (at a table there are two of them, and what is asked is asked of both)
            What::Work => (d.has, (d.cm as f32 / 100.0).clamp(0.4, 3.2)),"""),
 ("""        if let Some(p) = self.where_it_goes(l, s, o) { j.at = p; }
        self.numbers_for(l, o, &d, who, b, &mut j);
        j""","""        if let Some(p) = self.where_it_goes(l, s, o) { j.at = p; }
        self.numbers_for(l, o, &d, who, b, &mut j);
        if m.works.flow.gangs.is_empty() { return j; }
        // ---- in a great house: on which beat it begins, how she takes such things, and who asks her
        (j.beat, j.temper) = (m.works.flow.pulse.last(m.works.flow.now).0, if who != 0 { super::roads::as_a_number(super::victims::manner(q, m.inside(who))) } else { 0 });
        if let Some(v) = o.much { j.much = v; }
        self.numbers_for_a_table(l, s, &d, who, &mut j);
        j"""),
 ("""    fn lets_go(&mut self, l: Place, g: &Graph, s: St) {
        self.is_done_at_last(l, g, s);""","""    fn lets_go(&mut self, l: Place, g: &Graph, s: St) {
        self.is_done_at_last(l, g, s);
        let great = g.gears.is_some();
        if great { self.is_through_at_the_table(l, g, s); }"""),
 ("""        for x in left { self.leaves_there(l, x); }
        for t in &there { self.is_there_now(l, *t); }""","""        if great { self.everybody_has_their_own(l); }
        for x in left { self.leaves_there(l, x); }
        for t in &there { self.is_there_now(l, *t); }"""),
 ("""                    None if head => (a.transform_point3(Vec3::new(0.0, 1.45, -1.0)), look(a)),""","""                    None if head => (a.transform_point3(Vec3::new(0.0, 1.45, -1.0)), look(a)),
                    // (her head is in the cup at the end of the table; and at Pickup, whatever it is, it lies behind its door)
                    None if matches!(t.c.docket.what, What::Work | What::Ware) => (a.transform_point3(Vec3::new(-0.75, 1.35, 0.0)), look(a)),"""),
 ("""        let hung = |rail: Vec3| if head { rail } else {""","""        let table = matches!(t.c.docket.what, What::Work | What::Ware);
        let hung = |rail: Vec3| if head { rail } else if table { rail - Vec3::Y * 1.6 } else {"""),
 ("""use super::deeds::as_she_shows;
""","""use super::deeds::as_she_shows;
use super::great_house::named;
"""),
])
print('done')
