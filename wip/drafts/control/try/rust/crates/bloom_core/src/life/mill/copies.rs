//! Somebody is made a second time, in there: whoever has been fetched off the wall for it sits in the left cradle, and what the station does at its cues is done to the two of them by the
//! functions that have it in hand everywhere (`life::double`). When it is over there are two on the ring of cups: she goes back to where she hung, and the other one goes up to whoever has
//! paid for it; unless it said "moved" on the form.

use super::look::{Piece, Plate, Seen, TO_BE};
use super::{Cargo, Id, It, Lever, Place, Step};
use crate::civ::own::mill::numbers;
use crate::droid::{Class, Lump};
use crate::life::clockwork;
use crate::life::double::{Copying, Form, Kind, Run};
use crate::life::handle::capital;
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::twins;
use crate::rng::{hash, Rng};
use bloom_mill::flow::{Graph, St, Tok, Where};
use bloom_mill::plan;
use bloom_mill::score::Deed;
use bloom_mill::station::Job;
use bloom_mill::works::{Docket, Errand, Offer, What};
use glam::Vec3;

impl Society {
    /// Which copy it is that somebody is being used for, at the station of a works.
    pub(super) fn copy_of(&self, l: Place, of: Id) -> Option<u32> {
        // (it is over before they are out of it: and there may be something else that is done to the two of them then)
        self.works.copies.iter().rev().find(|c| c.lot == l && (c.run == Run::Works || c.run == Run::Over && c.station) && (c.form.of == of || c.copy == of && of != 0)).map(|c| c.no)
    }
    /// What there will be at the station that is not there yet, for whoever draws it: the head that is being made there.
    pub(super) fn what_is_to_be(&self, l: Place, post: &str, first: Option<Tok>) -> Option<(u8, Piece)> {
        if post != "copyist" { return None; }
        let of = self.works.mills.at(l)?.works.flow.get(first?)?.c.who()?;
        let head = self.head_to_be(self.copying(self.copy_of(l, of)?)?)?;
        Some((TO_BE, Piece { tok: 0, what: What::Head, is: Seen::Part(Lump::from(head)), plate: Plate::default(), to: None }))
    }
    /// It is over, and whoever has the lever has an idea of their own; or somebody has asked for it (`Copying::is_to_be_turned`). The light goes out, the table goes round once and a half, or twice,
    /// with both of them on it, and the tickets are hung up as they please. True: that has begun, and nobody goes anywhere yet.
    pub(super) fn turns_them_round(&mut self, l: Place, g: &Graph, s: St) -> bool {
        if g.posts[s as usize].id != "copyist" { return false; }
        let Some(m) = self.works.mills.at(l) else { return false };
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref().filter(|r| r.t >= r.long) else { return false };
        if r.toks.len() != 2 { return false; }
        let hand = m.task(s).map_or(0, |t| t.hands);
        let there = self.who_sits_there(l, s);
        let [of, id] = there[..] else { return false };
        let Some(no) = self.copy_of(l, of).filter(|no| self.copying(*no).is_some_and(|c| c.copy == id && c.is_to_be_turned())) else { return false };
        if ![of, id].iter().all(|i| self.p(*i).alive() && self.p(*i).wakeful()) { return false; }
        self.is_being_turned(no);
        let Some(r) = self.works.mills.at_mut(l).and_then(|m| { m.tasks.retain(|t| t.0 != s); m.works.flow.finish(s) }) else { return false };
        self.works.mills.going.remove(&(l, s));
        self.has_begun(l, g, s, Offer { option: "turn", toks: r.toks, owes: r.owes, weight: 1.0, ..Offer::default() }, hand);
        true
    }
    /// Whoever has had it done stands before it: both of them look at him, and nobody goes anywhere before he has chosen, or has had half a minute for it. True: they stay.
    pub(super) fn wait_to_be_chosen(&mut self, l: Place, g: &Graph, s: St) -> bool {
        if g.posts[s as usize].id != "copyist" || !self.is_looked_at(l, s) { return false; }
        let there = self.who_sits_there(l, s);
        let Some(no) = there.first().and_then(|i| self.copy_of(l, *i)).filter(|no| self.copying(*no).is_some_and(|c| c.who_looks() == there && c.run == Run::Over && c.who == PLAYER && c.stays == 0.0)) else { return false };
        self.look_at_whoever_it_is(no, true);
        true
    }
    /// He has chosen, or has gone away, or has had his time: whoever is still in it is let go of.
    pub(in crate::life) fn are_let_go_of(&mut self, no: u32) {
        let Some((l, both, since)) = self.copying(no).map(|c| (c.lot, c.who_looks(), c.stays)) else { return };
        let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find("copyist")) else { return };
        let there = self.who_sits_there(l, s);
        if there == both && self.is_looked_at(l, s) && self.clock.t - since < 30.0 * self.pace as f64 { return; }
        self.look_at_whoever_it_is(no, false);
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.cut_short(s); }
    }
    /// Does somebody stand before that station who has come in from the street?
    fn is_looked_at(&self, l: Place, s: St) -> bool {
        self.works.mills.watched == Some(l) && self.works.mills.eye.zip(self.room_of(l, s)).is_some_and(|(e, r)| r.transform_point3(Vec3::new(0.0, 1.5, 1.2)).distance(e) < 7.0)
    }
    /// Who is still in it, in the order in which its score knows them.
    fn who_sits_there(&self, l: Place, s: St) -> Vec<Id> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        m.works.flow.posts[s as usize].run.as_ref().map_or(vec![], |r| r.toks.iter().filter_map(|t| m.works.flow.get(*t).filter(|x| x.at == Where::In(s))?.c.who()).collect())
    }
    /// Nobody has its lever for good, it runs by itself. But whoever has nothing in hand just then, and stands on that floor, comes over and minds it as long as somebody sits in it, and goes about it as they are:
    /// from the next bench first, and then from any other. (Out of sight nobody has to walk.)
    pub(super) fn who_minds_it(&mut self, l: Place, s: St) -> Id {
        let (Some(m), Some(at)) = (self.works.mills.at(l), self.lever_of(l, "copyist").map(|x| x.0)) else { return 0 };
        let now = self.clock.t;
        let free = |h: &super::Hand| {
            let q = self.p(h.id);
            let near = !self.live.contains(&h.id) || { let v = Vec3::from(q.at) - at; v.y.abs() < 3.0 && v.length() < 30.0 };
            q.alive() && q.wakeful() && h.ways.rests <= now && q.droid.as_deref().is_some_and(|d| d.able().hands > 0 && d.charge > 0.03) && !m.tasks.iter().any(|t| t.1.hands == h.id) && near
        };
        let next = |h: &super::Hand| ["graft", "rebuild", "pegs"].iter().position(|p| *p == h.post).unwrap_or(9);
        let who = m.crew.iter().filter(|h| free(h)).min_by_key(|h| (next(h), h.id)).map_or(0, |h| h.id);
        if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(who)).filter(|_| who != 0) { h.at = Some(s); }
        who
    }
    /// They sit in the left cradle, awake; what is on the wire is read off now. Says what is to be played, which is not always what is written on the form.
    pub(super) fn is_in_the_cradle(&mut self, l: Place, t: Tok, option: &str, hand: Id) -> Option<&'static str> {
        let (who, order) = self.works.mills.at(l).and_then(|m| m.works.flow.get(t)).and_then(|t| Some((t.c.who()?, t.c.docket.order)))?;
        let kind = Kind::by_id(option)?;
        if self.copy_of(l, who).is_some() { return None; }
        let o = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).cloned().unwrap_or_default();
        let form = o.form.map_or_else(Form::default, |f| *f);
        self.is_off_the_slip(l, order);
        let no = self.copying_for(l, o.by, Form { of: who, kind, ..form }, o.paid, Run::Works);
        Some(self.a_station_has_her(no, hand))
    }
    /// How far it is to go, whether it is to be as she was, and how each of the eleven feels: as one number, that the station can read.
    pub(super) fn numbers_for_the_copyist(&self, l: Place, who: Id, j: &mut Job) {
        let Some(c) = self.copy_of(l, who).and_then(|no| self.copying(no)) else { return };
        let (stop, was, feels) = c.for_the_station();
        let f = feels.iter().rev().fold(0u32, |n, f| n * 3 + (f.signum() + 1) as u32);
        j.much = (4 + (stop.clamp(1, 4) as u32 - 1) + 4 * was as u32 + 8 * f) as f32;
        j.kind = c.form.into.map_or(j.mind.class, |l| l.class as u8);
        // (it is played as whoever minds it would have it played)
        if c.hands > PLAYER { j.cruel = c.cruel; }
    }
    /// One of its cues.
    pub(super) fn at_the_copyist(&mut self, l: Place, s: St, d: Deed) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(r) = m.works.flow.posts[s as usize].run.as_ref() else { return };
        // (whoever has been moved is the only one there by the end of it: the old one has gone down the mouth, and is nobody any more in these books)
        let Some((of, lot, order)) = r.toks.iter().filter_map(|t| m.works.flow.get(*t)).find_map(|t| Some((t.c.who()?, t.c.docket.lot, t.c.docket.order))) else { return };
        let (first, t, long) = (r.toks[0], r.t as f32 / 1000.0, r.long as f32 / 1000.0);
        let Some(no) = self.copy_of(l, of) else { return };
        // ---- how far it has got, for whoever looks on from the desk; and whether somebody there has the lever up
        if self.a_station_gets_on(no, t, long) { if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.posts[s as usize].halt = true; } }
        self.double_does(no, &d);
        // ---- from there on there is somebody. It is dark there
        let id = self.copying(no).map_or(0, |c| c.copy);
        if d == Deed::Begin && id != 0 {
            let by = self.copying(no).map_or(0, |c| c.who);
            let own = self.opens_a_page(l, id, by, "was made there", 0.0);
            let mut d = Docket { lot: own, order, errand: Errand::Store, begun: true, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            d.what = What::Head;
            for c in ["strip", "sorter", "headline", "exam", "quiet", "wipe"] { d.clip(c); }
            let now = self.clock.t;
            let Some(m) = self.works.mills.at_mut(l) else { return };
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            let t = m.works.flow.born(s, None, Cargo { docket: d, it: It::Soul(id) });
            m.writes(lot, now, Step::Copied(id));
            self.is_there_now(l, t);
        }
        self.reads_again(l, first);
    }
    /// The lever on the page is the lever at the station: it stands still in that moment, and goes on from there. (Unless somebody down there has a hand on it as well.)
    pub(in crate::life) fn halts_the_copyist(&mut self, no: u32, stop: bool) {
        let Some(l) = self.copying(no).filter(|c| c.run == Run::Works).map(|c| c.lot) else { return };
        let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find("copyist")) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.works.flow.posts[s as usize].halt = stop || m.stopped.iter().any(|k| k.0 == Lever::Station(s));
    }
    /// How far it is down there at this moment, seconds, how long it takes, and whether it stands. (The books hear of that only at its cues.) None: it is not a station that does it, or it has not begun.
    pub fn copy_clock(&self, c: &Copying) -> Option<(f32, f32, bool)> {
        if c.run != Run::Works { return None; }
        let (m, g) = (self.works.mills.at(c.lot)?, self.works.mills.plans.get(&c.lot)?);
        let q = &m.works.flow.posts[g.find("copyist")? as usize];
        let r = q.run.as_ref()?;
        Some((r.t as f32 / 1000.0, r.long as f32 / 1000.0, q.halt || q.stuck))
    }
    /// Somebody has taken the other one out of there before it had opened its eyes: there is nobody over there any more, and nothing goes on.
    pub(super) fn is_one_short(&mut self, l: Place, g: &Graph, id: Id) {
        if !self.works.copies.iter().any(|c| c.lot == l && c.run == Run::Works && c.copy == id && c.opened <= 0.0) { return; }
        if let (Some(s), Some(m)) = (g.find("copyist"), self.works.mills.at_mut(l)) { m.works.flow.cut_short(s); }
    }
    /// It is over; or somebody has had one of them out of it in the middle.
    pub(super) fn is_out_of_the_cradle(&mut self, l: Place, s: St, whole: bool) {
        let Some(m) = self.works.mills.at(l) else { return };
        let there: Vec<Id> = m.works.flow.posts[s as usize].run.as_ref().map_or(vec![], |r| r.toks.iter().filter_map(|t| m.works.flow.get(*t)?.c.who()).collect());
        // (the last thing that is done there says that it is over: from then on it is, and still nobody has told the two of them where to)
        let theirs = |c: &&crate::life::double::Copying| c.lot == l && c.station && matches!(c.run, Run::Works | Run::Over);
        let v = &self.works.copies;
        let sits = |c: &&crate::life::double::Copying| there.contains(&c.form.of) || c.copy != 0 && there.contains(&c.copy);
        let Some((no, over)) = v.iter().rev().filter(theirs).find(sits).or_else(|| v.iter().rev().filter(theirs).find(|c| c.run == Run::Works || there.is_empty())).map(|c| (c.no, c.run == Run::Over)) else { return };
        if !whole && !over {
            // (whoever has paid for it has the half of it under their arm: they have had what they have had, and she goes up again)
            if self.has_it_already(no) { self.is_content_with_half(no); if !self.goes_up_again(l, no) { self.is_all_that_was_wanted(l, s, no); } return; }
            self.is_to_be_done_again(l, no);
            if let Some(x) = self.double_is_broken_off(no) { self.kept_or_not(l, x); }
            return;
        }
        if !over { self.double_is_done(no); }
        // (whoever has brought one of their own has both of them: `brought`)
        if self.goes_up_again(l, no) { self.nobody_else_comes_up(l, s, no); return; }
        self.is_all_that_was_wanted(l, s, no);
    }
    /// Whoever has had it done has taken up with their own hands whoever was still there, and there is nobody else who would come up. Then it is over now, and not in the hall; and what she came on can be called for
    /// at the counter.
    fn nobody_else_comes_up(&mut self, l: Place, s: St, no: u32) {
        let Some(c) = self.copying(no).filter(|c| c.run == Run::Over && c.station) else { return };
        let both = if c.out { [0, c.copy] } else { [c.form.of, c.copy] };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if both.iter().any(|i| *i != 0 && m.token_of(*i).is_some()) { return; }
        let order = m.task(s).map_or(0, |t| t.order);
        m.orders.retain(|o| o.no != order || order == 0);
        self.they_have_come_up(no);
    }
    /// Of some there is nobody who would come up: it was a voice in a box. That order has been carried out.
    fn is_all_that_was_wanted(&mut self, l: Place, s: St, no: u32) {
        if self.copying(no).is_none_or(|c| c.copy != 0) { return; }
        self.works.copies.retain(|c| c.no != no);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let order = m.task(s).map_or(0, |t| t.order);
        m.orders.retain(|o| o.no != order || order == 0);
    }
    /// Whose voice it is that calls in the press hall and in the lift: hers who had it taken off her for a machine (`Kind::Voice`), and who hangs on the wall there. As long as she does it is hers.
    pub fn whose_voice_it_is(&self, l: Place) -> Option<Id> {
        let (m, g) = (self.works.mills.at(l)?, self.works.mills.plans.get(&l)?);
        // (in a great house it is she who hands things over at the little doors, and knows where everybody is)
        let Some(wall) = g.find("vault") else { return g.find("pickup").map(|s| m.runs_it(s)).filter(|i| *i != 0) };
        m.works.flow.kept(wall).filter_map(|(_, t)| t.c.who()).filter(|i| self.p(*i).made()).min_by_key(|i| hash(self.seed, &[*i as i64, 0x501C]))
    }
    /// The house has had one of its own made a second time: the other one is for sale, with a ticket on it that says so.
    pub(super) fn the_house_has_two(&mut self, l: Place, id: Id) {
        self.works.copies.retain(|c| !(c.lot == l && c.copy == id));
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(0, |t| t.no);
        let mut d = Docket { lot, ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        self.into_the_store(l, Cargo { docket: d, it: It::Soul(id) });
    }
    /// The other one has come up: it goes to whoever has paid for it. (False, if it was broken off, and nobody knows of it any more: then it is handed over the counter like anybody else.)
    pub(super) fn the_other_one_is_up(&mut self, l: Place, id: Id) -> bool {
        let Some(no) = self.works.copies.iter().rev().find(|c| c.lot == l && c.copy == id).map(|c| c.no) else { return false };
        self.double_goes_home(no);
        self.works.copies.retain(|c| c.no != no);
        true
    }
}

/// So long the same thing is not called again in the same place, seconds.
const CALLED: f32 = 25.0;
/// What is called once in an hour of the clock on the wall, and not again until the next.
const BY_NUMBER: i64 = 1 << 40;
impl Stage {
    /// A voice without anybody, in two boxes on two walls. The one minds other people's hands whenever a press begins, and the other says in the lift which floor it is. Whoever it was taken off hears it, if she is
    /// near enough, and now and then she says something to that.
    pub(in crate::life) fn the_box_calls(&mut self) {
        let Some(l) = self.soc.works.mills.watched else { return };
        let (Some(m), Some(g), Some(room)) = (self.soc.works.mills.at(l), self.soc.works.mills.plans.get(&l), self.soc.the_house_there(l)) else { return };
        let (you, mut calls) = (self.you.pos, vec![]);
        for (s, _) in g.posts.iter().enumerate().filter(|(_, p)| matches!(p.make, "jaws" | "shredder" | "cuber" | "mangle")) {
            if m.works.flow.posts[s].run.as_ref().is_none_or(|r| r.t > 1500) { continue; }
            let Some(at) = self.soc.room_of(l, s as St).map(|r| r.transform_point3(Vec3::new(0.0, 2.4, 1.2))) else { continue };
            if at.distance(you) < 15.0 { calls.push((s as i64, at, "Mind your hands.".to_string())); }
        }
        let q = numbers::house(m.house);
        if let Some(((x0, z0, x1, z1), ..)) = q.cage() {
            // (it has only just come to a stand)
            let now = m.works.flow.now as f64 / 1000.0;
            let (y, goes, _) = q.caged(now);
            let (p, mid) = (room.inverse().transform_point3(you), Vec3::new((x0 + x1 + 1) as f32 * 0.5, y, (z0 + z1 + 1) as f32 * 0.5));
            if goes == 0.0 && q.caged(now - 1.4).1 != 0.0 && (p - mid).abs().cmplt(Vec3::new(3.6, 2.4, 3.6)).all() {
                let floor = plan::floor_name((y - 1.0).round() as i8);
                calls.push((1000 + y as i64, room.transform_point3(mid + Vec3::Y * 2.2), format!("{}.", capital(floor))));
            }
        }
        // (and in the hall by the street a number: once an hour, as long as something lies there that somebody has ordered)
        if let Some(at) = g.find("pickup").and_then(|s| self.soc.room_of(l, s)).map(|r| r.transform_point3(Vec3::new(-3.4, 3.3, 2.4))).filter(|at| at.distance(you) < 32.0) {
            let hour = (self.soc.clock.t / 60.0).floor() as i64;
            calls.extend(m.orders.iter().filter(|o| o.lot != 0).filter_map(|o| Some((o, o.things.iter().find(|t| t.come == super::wishes::Come::Ready)?))).nth(hour as usize % 7).or_else(|| m.orders.iter().filter(|o| o.lot != 0).find_map(|o| Some((o, o.things.iter().find(|t| t.come == super::wishes::Come::Ready)?))))
                .map(|(o, t)| (BY_NUMBER | hour, at, format!("Number {}. {}.", o.lot.to_string().chars().map(|c| super::talk::times(c.to_digit(10).unwrap_or(0)).replace("no", "nought")).collect::<Vec<_>>().join(" "), capital(&super::pickup::where_that_is(t.door))))));
        }
        let (t, long) = (self.time, 60.0 / self.soc.pace.max(0.01));
        self.soc.works.called.retain(|c| t - c.1 < if c.0 & BY_NUMBER != 0 { long } else { CALLED } && t >= c.1);
        calls.retain(|c| self.soc.works.called.iter().all(|k| k.0 != c.0));
        if calls.is_empty() { return; }
        let Some(of) = self.soc.whose_voice_it_is(l) else { return };
        let ear = self.get(of).map(|a| a.pos);
        for (key, at, text) in calls {
            self.soc.works.called.push((key, t));
            self.events.push(Event::Call { whose: of, at, text, loud: 0.8 });
            let mut r = Rng::new(hash(self.soc.seed, &[of as i64, key, t as i64, 0x501D]));
            if self.soc.p(of).wakeful() && ear.is_some_and(|e| e.distance(at) < 16.0) && r.chance(0.3) {
                let class = self.soc.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class());
                let said = clockwork::voice(r.pick(twins::of(&twins::MY_VOICE, class)).to_string(), self.soc.p(of), &mut r);
                self.soc.works.aloud.push((of, 0, said, 0.45));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::lives::in_there;
    use super::*;
    use crate::droid::Berth;
    use crate::life::bay::tests::both;
    use crate::life::made::Draft;
    use crate::life::person::{Deed as Did, Role};

    /// Somebody has come all the way down with one of their own, and stands before the machine with her. Who she is, where that is, and which way it looks.
    fn before_it() -> (Stage, Place, Id, Vec3, Vec3) {
        let (mut s, _, y) = both();
        assert!(s.has_a_works(y));
        let mut st = in_there(s, y, "copyist");
        let (lever, face, _) = st.soc.lever_of(y, "copyist").expect("it stands somewhere");
        (st.you.pos, st.you.eye) = (lever, lever + Vec3::Y * 1.6);
        st.me().coins = 5000.0;
        let at = st.step_off(lever, 3, |q| (q - lever).length()).unwrap_or(lever);
        let of = st.soc.make_android(&Draft { years: 4.0, means: 2.0, ..Draft::new(Class::Nandroid, Role::Servant, y.0, 5) }, at.into());
        st.soc.give_android(of, PLAYER);
        st.put_here(of, at);
        st.embody(of);
        assert!(st.whom_to_copy(PLAYER, y).contains(&of));
        (st, y, of, lever, face)
    }
    /// So many seconds, or until that is so: how many it took.
    fn goes(st: &mut Stage, secs: f32, over: impl Fn(&Society) -> bool) -> Option<f32> {
        for k in 0..(secs / 0.2) as usize {
            if over(&st.soc) { return Some(k as f32 * 0.2) }
            st.tick(0.2);
            st.events.clear();
        }
        None
    }
    /// Whoever is left in there comes up by herself, within a day.
    fn comes_up(st: &mut Stage, y: Place, id: Id) {
        let from = st.soc.clock.t;
        while st.soc.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none()) && st.soc.clock.t < from + 1440.0 {
            let t = st.soc.clock.t + 0.5;
            st.soc.clock.t = t;
            st.soc.runs_on(y, t);
            st.soc.the_copyists();
        }
    }

    /// One has come all the way down with one of one's own, and signs at the machine itself: she is in its cradle within two minutes, and nobody has sent her up to the scales. When it is over both of them sit there and look
    /// at one. Whoever is picked up is the answer, and both of them know it; and the other one is let go of, comes up by herself, and has what she came on.
    #[test]
    fn one_hands_her_in_at_the_machine_and_chooses_there() {
        let (mut st, y, of, lever, face) = before_it();
        st.orders_a_copy(PLAYER, y, Form { of, ..Form::default() }).expect("it is signed");
        assert!(matches!(st.soc.p(of).droid.as_deref().map(|d| (d.berth, d.torso.is_some())), Some((Berth::Line(_, t), false)) if t != super::super::GATE), "she is on the cup already");
        let mine = |s: &Society| s.works.copies.iter().find(|c| c.form.of == of).cloned();
        let took = goes(&mut st, 120.0, |s| mine(s).is_some_and(|c| c.run == Run::Works)).expect("nobody begins with her");
        let c = mine(&st.soc).expect("just now");
        eprintln!("she sat in it after {took:.0} seconds, and {} minds it", if c.hands == 0 { "nobody".into() } else { st.soc.p(c.hands).name() });
        goes(&mut st, 260.0, |s| mine(s).is_some_and(|c| c.stays > 0.0)).unwrap_or_else(|| panic!("they do not look at anybody: {:?}", mine(&st.soc)));
        let c = mine(&st.soc).expect("just now");
        let id = c.copy;
        let sit = |s: &Society| [of, id].iter().all(|i| s.p(*i).droid.as_deref().is_some_and(|d| d.berth.line().is_some()));
        goes(&mut st, 12.0, |_| false);
        assert!(sit(&st.soc) && mine(&st.soc).is_some_and(|c| c.run == Run::Over && c.stays > 0.0), "they wait");
        // ---- one picks up the other one
        (st.you.pos, st.you.eye) = (Vec3::from(st.soc.whereabouts(id)) - Vec3::Y, Vec3::from(st.soc.whereabouts(id)) + (face - lever).with_y(0.0).normalize_or(Vec3::X) * -0.6);
        st.lift(PLAYER, id).expect("one can take it out of there");
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == Did::Kind && m.by == PLAYER) && st.soc.p(of).memory.iter().any(|m| m.act == Did::Refused && m.by == PLAYER), "they have both seen it");
        goes(&mut st, 6.0, |_| false);
        assert!(mine(&st.soc).is_some_and(|c| c.stays < 0.0));
        // ---- and she goes up by herself
        comes_up(&mut st, y, of);
        let (a, b) = (st.soc.p(of).droid.as_deref().expect("made"), st.soc.p(id).droid.as_deref().expect("made"));
        assert!(a.torso.is_some() && a.on && a.owner == PLAYER && a.berth == Berth::Free && st.soc.is_in(of, y), "{:?} {:?}", a.berth, mine(&st.soc));
        assert!(b.on && b.owner == PLAYER && b.berth == Berth::Held(PLAYER));
    }

    /// It says "moved" on the form, and there is one who looks at one when it is over, and not two: the old one is dark by then, and has gone where such heads go. She is there for as long as one stands before her, and no
    /// longer than half a minute; and then she comes up on the feet on which the other one went in.
    #[test]
    fn whoever_has_been_moved_looks_at_one_by_herself() {
        let (mut st, y, of, ..) = before_it();
        // (nobody is there in the flesh just then: where she is stands in the books as well)
        st.dismiss(of);
        assert!(st.get(of).is_none());
        let no = st.orders_a_copy(PLAYER, y, Form { of, kind: Kind::Moved, ..Form::default() }).expect("it is signed");
        assert!(matches!(st.soc.p(of).droid.as_deref().map(|d| d.berth), Some(Berth::Line(_, t)) if t != super::super::GATE), "she is on the cup already, and nobody has sent her up to the scales");
        let mine = |s: &Society| s.copying(no).cloned();
        goes(&mut st, 120.0, |s| mine(s).is_some_and(|c| c.run == Run::Works)).expect("nobody begins with her");
        let s = st.soc.works.mills.plans.get(&y).and_then(|g| g.find("copyist")).expect("it stands there");
        // (how it stands there: how far the job is, who is in it and where each of them is, and whether somebody looks on)
        let how = |s_: &Society| {
            let m = s_.works.mills.at(y).expect("a works");
            let p = &m.works.flow.posts[s as usize];
            let run = p.run.as_ref().map(|r| (r.t, r.long, r.over, r.toks.iter().map(|t| m.works.flow.get(*t).map(|x| (*t, x.at, x.c.who()))).collect::<Vec<_>>(), r.owes.clone()));
            format!("{run:?} stuck {} looked at {} there {:?} stays {:?}", p.stuck, s_.is_looked_at(y, s), s_.who_sits_there(y, s), mine(s_).map(|c| (c.run, c.stays, c.out)))
        };
        let mut was = vec![];
        for _ in 0..1600 {
            if mine(&st.soc).is_none_or(|c| c.stays != 0.0) { break; }
            st.tick(0.2);
            st.events.clear();
            if mine(&st.soc).is_some_and(|c| c.out) { was.push(how(&st.soc)); was.dedup(); }
        }
        assert!(mine(&st.soc).is_some_and(|c| c.stays != 0.0), "nobody looks at anybody:\n{}", was.iter().rev().step_by(1).take(60).rev().cloned().collect::<Vec<_>>().join("\n"));
        let c = mine(&st.soc).expect("just now");
        assert!(c.out && c.stays > 0.0 && c.who_looks() == [c.copy], "{c:?}");
        assert_eq!(st.soc.who_sits_there(y, s), [c.copy], "there is nobody beside her");
        assert!(!st.soc.p(of).wakeful() && st.soc.p(c.copy).wakeful());
        // ---- nobody says anything, and nobody takes her: then she goes up by herself
        goes(&mut st, 60.0, |s| mine(s).is_none_or(|c| c.stays < 0.0)).expect("she is let go of");
        comes_up(&mut st, y, c.copy);
        let b = st.soc.p(c.copy).droid.as_deref().expect("made");
        assert!(b.torso.is_some() && b.on && b.owner == PLAYER && st.soc.is_in(c.copy, y), "{:?} {:?}", b.berth, mine(&st.soc));
    }
    /// And if one takes her up there with one's own hands nobody comes up in the hoist: what she was on lies at the counter, and one is told so.
    #[test]
    fn whoever_has_been_moved_can_be_taken_up_there() {
        let (mut st, y, of, lever, face) = before_it();
        st.orders_a_copy(PLAYER, y, Form { of, kind: Kind::Moved, ..Form::default() }).expect("it is signed");
        let mine = |s: &Society| s.works.copies.iter().find(|c| c.form.of == of).cloned();
        goes(&mut st, 460.0, |s| mine(s).is_some_and(|c| c.stays != 0.0)).expect("nobody looks at anybody");
        let c = mine(&st.soc).expect("just now");
        assert!(c.out && c.stays > 0.0 && c.left.is_some(), "{:?} {}", c.run, c.stays);
        (st.you.pos, st.you.eye) = (Vec3::from(st.soc.whereabouts(c.copy)) - Vec3::Y, Vec3::from(st.soc.whereabouts(c.copy)) + (face - lever).with_y(0.0).normalize_or(Vec3::X) * -0.6);
        st.lift(PLAYER, c.copy).expect("one can take her out of there");
        goes(&mut st, 20.0, |s| mine(s).is_none_or(|c| c.left.is_none()));
        assert!(mine(&st.soc).is_none_or(|c| c.left.is_none() && !c.station), "it is not over: {:?}", mine(&st.soc).map(|c| (c.run, c.stays, c.station)));
        let d = st.soc.p(c.copy).droid.as_deref().expect("made");
        assert!(d.berth == Berth::Held(PLAYER) && d.on && d.owner == PLAYER);
        assert!(st.tickets(PLAYER, y).iter().any(|t| t.left <= 0.0), "what she was on lies at the counter");
    }

    /// Whenever a press begins a box on the wall says that one is to mind one's hands, and in the lift another one says which floor it is. It is one voice, and it is hers who hangs on the wall there. It does not
    /// say it twice within the same breath, and where nobody stands it says nothing.
    #[test]
    fn a_voice_out_of_a_box_minds_other_peoples_hands() {
        let (mut s, _, y) = both();
        assert!(s.has_a_works(y));
        s.is_full_of_people(y);
        let of = s.whose_voice_it_is(y).expect("somebody hangs on the wall");
        assert!(s.p(of).made() && s.works.mills.at(y).is_some_and(|m| m.token_of(of).is_some()));
        let cage = numbers::house(s.works.mills.at(y).expect("a works").house).cage();
        let mut st = in_there(s, y, "jaws");
        fn said(st: &mut Stage, secs: f32) -> Vec<(Id, String, f32)> {
            let mut v = vec![];
            for _ in 0..(secs / 0.1) as usize {
                st.tick(0.1);
                let t = st.time;
                v.extend(st.events.drain(..).filter_map(|e| if let Event::Call { whose, text, .. } = e { Some((whose, text, t)) } else { None }));
            }
            v
        }
        let v = said(&mut st, 200.0);
        eprintln!("{v:?}");
        assert!(v.iter().any(|x| x.1 == "Mind your hands.") && v.iter().all(|x| x.0 == of), "{v:?}");
        // ---- and in the lift, if they have one
        if let Some(((x0, z0, x1, z1), ..)) = cage {
            let at = st.soc.the_house_there(y).expect("a house").transform_point3(Vec3::new((x0 + x1 + 1) as f32 * 0.5, 1.0, (z0 + z1 + 1) as f32 * 0.5));
            (st.you.pos, st.you.eye) = (at, at + Vec3::Y * 1.6);
            let v = said(&mut st, 240.0);
            eprintln!("{v:?}");
            let street: Vec<f32> = v.iter().filter(|x| x.1 == "The street.").map(|x| x.2).collect();
            assert!(!street.is_empty() && street.windows(2).all(|w| w[1] - w[0] >= CALLED), "{v:?}");
        }
    }
}
