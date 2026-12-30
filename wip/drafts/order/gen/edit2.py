import sys
D='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/bloom_core/src/life/mill/'
p=D+'roads.rs'; s=open(p).read()
def rep(a,b):
    global s
    if s.count(a)!=1: sys.exit(f'{s.count(a)}: {a[:100]!r}')
    s=s.replace(a,b)
a=s.index("    /// A job at a table is over. Whatever its score has forgotten to say has been done all the same.")
b=s.index("    // ------------------------------------------------------------- what the dockets say, and who hangs on them")
s=s[:a]+'''    /// What has come in at the flap behind the machine lies on the table from now on, and is not used up: a trunk that is nobody's is set on the chair, an arm off the rope lies beside whatever is made of it, and of a coat there are two colours.
    fn takes_up_what_lies_there(&mut self, l: Place, s: St, t: Tok) {
        let things: Vec<Tok> = self.works.mills.at(l).and_then(|m| m.works.flow.posts[s as usize].run.as_ref()).map_or(vec![], |r| r.things.iter().filter(|x| x.0 >= ASIDE && x.1 != 0).map(|x| x.1).collect());
        for x in things {
            let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(x).is_some_and(|x| x.at == Where::In(s))) else { continue };
            let c = &mut m.works.flow.tok_mut(x).c;
            if !matches!(c.it, It::Part(_) | It::Ware(Ware::Goods(_))) { continue; }
            let it = std::mem::replace(&mut c.it, It::Load(Load::default()));
            let Some(w) = self.table_mut(l, t) else { continue };
            match it {
                It::Part(p) if p.limb.seat == Seat::Torso => if w.chair.is_none() { w.chair = Some(p); },
                It::Part(p) if p.limb.seat.arm() => w.spare.push(p.limb),
                It::Ware(Ware::Goods(v)) => if let Some(g) = v.iter().find_map(|s| s.wear.as_ref()) { w.cloth = [g.a, g.b].map(packed); },
                _ => {}
            }
        }
    }
    /// A job at a table is over. Whatever its score has forgotten to say has been done all the same.
    pub(super) fn is_through_at_the_table(&mut self, l: Place, g: &Graph, s: St) {
        let make = g.posts[s as usize].make;
        if !(stands_a_table(make) || matches!(make, "graft" | "pickup" | "usher")) { return; }
        let Some(m) = self.works.mills.at(l) else { return };
        let option = m.works.did_last(s).to_string();
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref() else { return };
        // (it was cut short: somebody has been had out of it)
        let whole = r.t >= r.long;
        let Some(t) = r.toks.first().copied().filter(|t| m.works.flow.get(*t).is_some_and(|x| x.at == Where::In(s))) else { return };
        self.takes_up_what_lies_there(l, s, t);
        if !whole || option == BY { return; }
        match make {
            // (on the edge she has got up out of the frame, and sits opposite herself)
            "usher" if option == "again" => if self.table(l, t).is_some_and(|w| w.step != 0) { self.gets_up_again(l, t); },
            "usher" => if self.table(l, t).is_none() { self.sits_opposite(l, t, 0); },
            "pickup" => self.is_put_behind_its_door(l, t),
            "crossing" if option == "home" => {}
            _ => {
                let failed = self.works.mills.at(l).and_then(|m| m.works.docket(t)).is_some_and(|d| d.once & once::AGAIN != 0);
                if !failed { self.is_as_far_as(l, g, s, t); }
            }
        }
    }

    // ------------------------------------------------------------- how it is asked

    /// What a machine at which a table stands has to be told: who asks her, and the name of whoever has signed, for whatever writes one.
    pub(super) fn numbers_for_a_table(&self, l: Place, s: St, d: &Docket, who: Id, j: &mut Job) {
        let Some(m) = self.works.mills.at(l) else { return };
        if let Some(c) = m.task(s).and_then(|t| t.call.as_ref()).or(m.counter.first().filter(|_| d.what == What::Frame)) { self.numbers_for_the_counter(l, c, j); }
        // (whoever is only let by stands there for as many beats as that takes)
        if j.option == 255 { j.much = bloom_mill::works_great::BYS as f32; return; }
        if d.what != What::Work { return; }
        let Some(o) = m.orders.iter().find(|o| o.no == d.order && d.order != 0) else { return };
        let here = made_of(d).is_some_and(|x| plan_roads::stop_of(m.names[0].get(s as usize).map_or("", String::as_str)).is_some_and(|r| r.0 == x.road && r.1 == asks_at(x.road).0));
        if here && who != 0 && o.wish.as_ref().is_some_and(|w| w.myself) { j.asked = if self.stands_before_it(l, s, o.by) { 1 } else { 2 }; }
        for (a, b) in j.word.iter_mut().zip(self.people.get(o.by as usize).filter(|_| o.by != 0).map_or("", |q| q.given.as_str()).bytes().filter(|b| b.is_ascii_alphabetic() || *b == b' ')) { *a = b; }
    }
    /// Whoever has signed for them stands before the machine. (Of somebody of the town it is known that they had meant to come, and one in twenty stands there and cannot say it: then it is said for them.)
    fn stands_before_it(&self, l: Place, s: St, by: Id) -> bool {
        if by == PLAYER { return self.works.mills.watched == Some(l) && self.works.mills.eye.zip(self.room_of(l, s)).is_some_and(|(e, room)| (glam::Vec3::from(room.translation) - e).length() < 9.0); }
        by != 0 && self.p(by).alive() && crate::rng::hash01(self.seed, &[by as i64, s as i64, 0xA51]) > 0.05
    }
    /// One stroke before it is time the box on the nearest wall has rung for whoever wants to ask them themselves. The road waits for them, for two minutes; and if they do not come somebody says that they were going to. True: it does not begin yet.
    pub(super) fn waits_for_whoever_asks(&mut self, l: Place, g: &Graph, s: St, v: &[Offer]) -> bool {
        let Some((road, stop)) = plan_roads::stop_of(g.posts[s as usize].id) else { return false };
        if asks_at(road).0 != stop { return false; }
        let Some(t) = v.first().and_then(|o| o.toks.first()).copied() else { return false };
        let Some((order, some)) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map(|d| (d.order, d.some)) else { return false };
        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return false };
        let Some(o) = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).filter(|o| some && o.by == PLAYER && o.wish.as_ref().is_some_and(|w| w.myself)).cloned() else { return false };
        if self.stands_before_it(l, s, o.by) { return false; }
        let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|x| x.no == order)).and_then(|o| o.wish.as_mut()) else { return false };
        if w.waits == 0 { w.waits = now; }
        now < w.waits + WAITS
    }
    /// She is at the last box before the one at which she is asked, and whoever has signed wants to do that themselves: they are told now, and not before.
    pub(super) fn rings_for_whoever_asks(&mut self, l: Place, order: u32) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(o) = m.orders.iter().find(|o| o.no == order).filter(|o| o.by == PLAYER && o.wish.as_ref().is_some_and(|w| w.myself && !w.rung)) else { return };
        let Some(t) = o.things.iter().find(|t| (Come::Begun..Come::Tried).contains(&t.come)) else { return };
        let Some(made) = Made::by_id(&t.kind) else { return };
        let (stop, shop) = asks_at(made.road);
        let at = match t.come { Come::Making(n) => n, _ => 0 };
        // (whoever is awake in it is asked; and of all that is made of her it is the last that she becomes herself)
        if at + 1 < stop || at > stop || o.things.last().is_none_or(|x| x.kind != t.kind) { return; }
        let who = m.page(o.lot).map_or(0, |p| p.who);
        if let Some(w) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|x| x.no == order)).and_then(|o| o.wish.as_mut()) { w.rung = true; }
        let them = if who != 0 { super::desk::pronouns(self.p(who)) } else { ["they", "them", "their"] };
        self.works.word.push((Tone::Word, format!("They are ready for you at {shop}. {} has been told that you are coming.", crate::life::handle::capital(them[0]))));
    }

'''+s[b:]
rep('''    /// It is lifted off the table. With everybody who still sits there, or by itself; the table is made ready for whatever comes next.''','''    /// Whoever is in what lies there finished: on another body, that is.
    pub(super) fn inside(&self) -> Id {
        match self.done.as_deref() { Some(It::Soul(id)) => *id, _ => 0 }
    }
    /// It is lifted off the table. With everybody who still sits there, or by itself; the table is made ready for whatever comes next.''')
rep('''use super::wishes::Come;''','''use super::wishes::{asks_at, Come};''')
rep('''use bloom_mill::station;
use bloom_mill::works::{Docket, Errand, What, ASIDE};''','''use bloom_mill::station::{Job, Temper};
use bloom_mill::works::{once, Docket, Errand, Offer, What, ASIDE};''')
rep('''use crate::life::society::Society;
use crate::life::works::Leave;''','''use crate::life::society::Society;
use crate::life::tidings::Tone;
use crate::life::works::Leave;''')
rep('''use bloom_mill::flow::{Graph, St, Tok, Where};''','''use bloom_mill::flow::{Graph, Ms, St, Tok, Where};''')
rep('''/// So many of somebody's own arms go into it.''','''/// For so long a road waits for whoever has said that they will ask somebody themselves.
const WAITS: Ms = 120_000;

/// So many of somebody's own arms go into it.''')
rep('''            // (of whoever is worn on somebody else's back only the plates are taken: what was under them stays where it is, and is bare)''','''            // (of whoever is worn on somebody else's shins only the plates are taken: what was under them stays where it is, and is bare)''')
rep('''    fn is_as_far_as(&mut self, kind: &str, stop: u8) {
        let Some(t) = TAKEN.iter().find(|t| t.0 == kind) else { return };
        for (at, fields) in t.1 { if *at >= self.step && *at < stop { for f in *fields { self.takes(*f, kind == "shellback"); } } }
        self.step = self.step.max(stop);
    }''','''    /// `kept`: an arm of theirs is wanted for something else as well, and stays as it is.
    fn is_as_far_as(&mut self, kind: &str, stop: u8, kept: bool) {
        let Some(t) = TAKEN.iter().find(|t| t.0 == kind) else { return };
        let plates = kind == "shellback";
        for (at, fields) in t.1 { if *at >= self.step && *at < stop { for f in *fields { if !(plates && kept && matches!(f, 9 | 10)) { self.takes(*f, plates); } } } }
        self.step = self.step.max(stop);
    }''')
rep('''        let stop = plan_roads::stop_of(g.posts[s as usize].id).map_or(d.at, |r| r.1) + 1;
        if let Some(w) = self.table_mut(l, t) { w.is_as_far_as(m.id, stop.min(boxes)); w.step = w.step.max(stop); }''','''        let stop = plan_roads::stop_of(g.posts[s as usize].id).map_or(d.at, |r| r.1) + 1;
        self.takes_up_what_lies_there(l, s, t);
        let kept = d.more.split_whitespace().any(|k| arms_for(k) > 0);
        if let Some(w) = self.table_mut(l, t) { w.is_as_far_as(m.id, stop.min(boxes), kept); w.step = w.step.max(stop); }''')
rep('''    pub(super) fn at_a_table(&mut self, l: Place, g: &Graph, s: St, option: &str, d: Deed, hand: Id, t: Tok) -> bool {
        let make = g.posts[s as usize].make;
        if g.gears.is_none() || !(stands_a_table(make) || matches!(make, "graft" | "pickup")) { return false; }''','''    pub(super) fn at_a_table(&mut self, l: Place, g: &Graph, s: St, option: &str, d: Deed, hand: Id, t: Tok) -> bool {
        let make = g.posts[s as usize].make;
        if g.gears.is_none() || !(stands_a_table(make) || matches!(make, "graft" | "pickup" | "usher")) { return false; }
        // (the potting bench at which heads come out of cups is a potting bench)
        if make == "graft" && self.table(l, t).is_none() { return false; }''')
rep('''fn packed(c: crate::color::Rgb) -> u32 {''','''/// How somebody takes what is asked of them, as a machine is told it (`station::Job::temper`).
pub(super) fn as_a_number(t: Temper) -> u8 {
    use Temper::*;
    [Pleads, Bargains, Fights, Talks, Warns, Proud, Numb].iter().position(|x| *x == t).map_or(0, |i| i as u8 + 1)
}
fn packed(c: crate::color::Rgb) -> u32 {''')
# ---- out of the window, and on to a table again: what is not a trunk sits there as it is
rep('''                What::Work => match self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).map(|t| t.c.it.clone()) {
                    Some(It::Soul(_)) => { self.sits_opposite(l, t, 0); continue }''','''                // (whatever nobody has bought until four goes on to a table as it stood there)
                What::Work if d.errand != Errand::None || d.rounds > 1 => { self.is_nobodys_thing_any_more(l, t); if self.table(l, t).is_some() { continue } It::Work(Box::default()) }
                What::Work => match self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).map(|t| t.c.it.clone()) {
                    Some(It::Soul(_)) => { self.sits_opposite(l, t, 0); continue }''')
rep('''                    if d.how == "chair" { if let Some(w) = self.table_of(l, d.lot).and_then(|t| self.table_mut(l, t)) { (w.chair, w.spare) = (None, vec![]); } }
                    It::Load(Load { of: super::Bulk::Metal, grams: d.grams, lots: if d.lot != 0 { vec![d.lot] } else { vec![] }, hot: false })''','''                    let mut grams = d.grams;
                    if d.how == "chair" {
                        if let Some(w) = self.table_of(l, d.lot).and_then(|t| self.table_mut(l, t)) {
                            grams = (w.chair.as_ref().map_or(0.0, |c| c.mass()) * 1000.0) as u32 + w.spare.iter().map(|x| (x.mass() * 1000.0) as u32).sum::<u32>();
                            (w.chair, w.spare) = (None, vec![]);
                        }
                        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.grams = grams; }
                    }
                    It::Load(Load { of: super::Bulk::Metal, grams, lots: if d.lot != 0 { vec![d.lot] } else { vec![] }, hot: false })''')
open(p,'w').write(s)
p=D+'run.rs'; s=open(p).read()
rep("(j.beat, j.temper) = (m.works.flow.pulse.last(m.works.flow.now).0, if who","(j.beat, j.temper) = (m.works.flow.pulse.last(m.works.flow.now).0 as u32, if who")
rep('''        // (a table that is let by stands there for as long as the stroke lasts, and is looked at; a machine that knows nothing of that does nothing for eight beats)
        if o.option == BY && !bloom_mill::works_great::stands_a_table(g.posts[s as usize].make) { return Going { long: beat * BYS, ..Going::default() }; }''','''        if o.option == BY { return Going { long: beat * BYS, ..Going::default() }; }''')
open(p,'w').write(s)
print('ok')
