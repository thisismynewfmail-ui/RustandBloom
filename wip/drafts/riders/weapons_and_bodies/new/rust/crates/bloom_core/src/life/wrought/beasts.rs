//! Whoever goes about on another body.
//!
//! She is a person on the stage like anybody: she speaks, sees, remembers, follows whoever has her papers, and is found by her own people. Trunk and legs are those of a service body of that kind (`droid::wrought::borne`), and so all that such a
//! one can do she can. What only she does is here. A **hound** may lay hold of whoever was born, but of nobody that she is fond of: before those she sits down, and stands between if it goes on; and whoever holds something of somebody's out to
//! her is taken to where that person is. A **burden** opens her baskets for whoever has her papers, and for anybody else only by force; she counts, and does not pass a scrap works. A **scout** goes where one points, looks, comes back and says.
//! An **orderly** sees to whoever is worst within her reach, six a day, and goes once through the house at nine.

use super::acts::UNWILLING;
use super::wares::Way;
use super::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::droid::wrought::{borne, Drawn, WHOLE};
use crate::life::beast::is_beast;
use crate::life::hands::Verb;
use crate::life::item::{Skill, BANDAGE};
use crate::life::live::{yaw_of, Bound, Focus, Live, Pace, React, Step};
use crate::life::mind::Goal;
use crate::life::sayso::{Order, Told};
use crate::life::space;
use crate::life::stage::{Being, Noise, Plea, Stage};
use crate::life::tidings::Tone;
use crate::rng::hash01;
use crate::world::chunk::Reader;
use glam::Vec3;

/// Whom she likes better than that she is fond of.
const FOND: f32 = 0.30;

/// What they have in mind from one look to the next, and nobody writes down.
#[derive(Clone, Debug, Default)]
pub(super) struct Out {
    /// of a scout: where she is to look, and whom she has seen there
    at: Vec3,
    seen: Vec<Id>,
    /// of a burden: behind whom she was, when she would not go on; who has hold of her hands, and how far they have got with bending them open, seconds; and until when the lids are up
    waits: Id,
    by: Id,
    bent: f32,
    open: f32,
    /// of a hound: when she last had whoever she goes about with before her
    met: f32,
}

impl Society {
    /// The page about somebody who goes about on another body.
    pub fn on_another_body(&self, id: Id) -> Option<&Wrought> {
        if self.wrought.is_empty() { return None }
        self.made_into(id).filter(|w| w.ware().way == Way::Body)
    }
    /// Is that one of them, and of that sort?
    pub fn is_a(&self, id: Id, kind: &str) -> bool {
        self.on_another_body(id).is_some_and(|w| w.kind == kind)
    }
    /// She has it on: a trunk and legs that are new, and her own arms, if the thing is made of them. (Which body, where there is more than one that it could be, stands in the page: `set`.)
    pub(super) fn is_put_on_another_body(&mut self, id: Id, no: u32) {
        let Some((k, parts, grade, nth)) = self.page(no).map(|w| (w.ware(), w.parts.clone(), w.grade, w.set)) else { return };
        let Goes::Walks(v) = k.goes else { return };
        let q = self.p_mut(id);
        let Some(d) = q.droid.as_deref_mut() else { return };
        let Some((torso, limbs)) = borne::another(v[nth as usize % v.len()], &d.head, &parts, borne::on_her_own_arms(k.id), grade, d.head.seed) else { return };
        let own = |l: &Option<Limb>| l.is_some_and(|l| parts.iter().any(|p| p.seat == l.seat && p.seed == l.seed)) as u8 as f32 * 0.9 + 0.05;
        d.own = [0.05, own(&limbs[0]), own(&limbs[1]), own(&limbs[2]), own(&limbs[3])];
        (d.torso, d.limbs) = (Some(torso), limbs);
        // (whatever she had on was had off her before anybody made anything of her)
        q.wear.items.clear();
        let places = k.num("places") as usize;
        if q.bag.slots.len() < places { q.bag.slots.resize(places, None) }
        // (and what a body was built for one can as soon as one is in it)
        let (hit, heal) = match k.id { "hound" => (0.65, 0.0), "orderly" => (0.0, k.main), _ => (0.0, 0.0) };
        for (s, v) in [(Skill::Fight, hit), (Skill::Medicine, heal)] { q.skills[s as usize] = q.skills[s as usize].max(v) }
        q.refitted();
    }
    /// What of hers is on that body, to be drawn there: her back, and two hands on two lids.
    pub fn hers_on_it(&self, who: Id) -> Vec<Drawn> {
        self.on_another_body(who).map_or(vec![], |w| borne::pieces(&w.drawn(WHOLE)))
    }

    /// Is she fond of them?
    fn is_fond_of(&self, her: Id, of: Id) -> bool {
        self.p(her).tie(of).is_some_and(|t| t.like > FOND)
    }
    /// A hound is a guard, and may lay hold of whoever was born: but of nobody who is not grown, and of nobody that she is fond of.
    pub(in crate::life) fn is_hers_to_hold(&self, a: Id, b: Id) -> bool {
        !is_beast(b) && self.is_a(a, "hound") && !self.too_young(b) && !self.is_fond_of(a, b)
    }
    /// And whoever is one goes for nobody whom she is fond of, made or born.
    pub(in crate::life) fn would_sooner_not(&self, a: Id, b: Id) -> bool {
        self.is_a(a, "hound") && !is_beast(b) && (self.is_fond_of(a, b) || self.too_young(b))
    }
    /// Whose thing that is, that somebody holds out: whoever it belongs to, or whose arm it was, or whose name is on the back of it.
    fn whose_is_that(&self, s: &Stack, by: Id) -> Option<Id> {
        let no = self.page(s.no()).map(|w| if w.who != 0 { w.who } else { w.of });
        [s.owner, s.lump.as_ref().map_or(0, |l| if l.limb.soul != 0 { l.limb.soul } else { l.limb.first }), no.unwrap_or(0)].into_iter().find(|i| *i != 0 && *i != by && (*i as usize) < self.people.len() && self.p(*i).alive())
    }
    /// How many times quicker somebody's wounds knit, for whoever sits beside them.
    pub(in crate::life) fn knits(&self, who: Id) -> f32 {
        if self.wrought.is_empty() { return 1.0 }
        let home = self.p(who).home.map(|h| (h.town, h.lot));
        let there = self.wrought.values().filter(|w| w.who != 0 && w.kind == "orderly").any(|w| {
            let q = self.p(w.who);
            q.wakeful() && (q.follows == who || q.droid.as_ref().is_some_and(|d| d.owner == who) || home.is_some() && q.home.map(|h| (h.town, h.lot)) == home)
        });
        if there { ware("orderly").map_or(1.0, |w| w.num("knits")) } else { 1.0 }
    }
    /// By night whoever goes on all fours is across a door: that of the house, or, one night in nine, one that she knows better. Nobody has told her to, and so she tells herself.
    pub(in crate::life) fn lies_across_a_door(&self, id: Id) -> Option<Told> {
        if self.wrought.is_empty() || (5.5..21.5).contains(&self.clock.hour()) { return None }
        let w = self.on_another_body(id).filter(|w| w.kind == "hound")?;
        let q = self.p(id);
        if q.follows != 0 || !q.wakeful() || q.droid.as_ref().is_none_or(|d| d.charge < 0.3 || d.price.is_some()) { return None }
        // (from one evening to the next morning is one night)
        let night = (self.clock.t / DAY - 0.25).floor() as i64;
        let door = |i: Id| self.p(i).home.map(|h| (h.town, h.lot)).filter(|l| self.land.stands(*l));
        let old = (w.by != 0 && self.p(w.by).alive() && hash01(self.seed, &[id as i64, night, 0x01DD]) < 1.0 / w.ware().num("old door")).then(|| door(w.by)).flatten().filter(|l| l.0 == q.town);
        let l = old.or_else(|| door(self.holder(id))).or_else(|| door(id))?;
        Some(Told { by: id, what: Order::Stay, when: self.clock.t, at: self.entry(l), words: String::new(), tries: 0 })
    }
    /// Is there somebody by them, in the dark, who would hear it coming?
    pub(in crate::life) fn is_minded_at_night(&self, who: Id) -> bool {
        !self.wrought.is_empty() && self.wrought.values().any(|w| w.who != 0 && w.kind == "hound" && self.p(w.who).wakeful() && (self.p(w.who).follows == who || self.holder(w.who) == who))
    }
    /// How many times as much comes home with somebody who has twenty-four places walking behind them.
    pub(in crate::life) fn comes_home_with_more(&self, who: Id) -> f32 {
        let there = !self.wrought.is_empty() && self.wrought.values().any(|w| w.who != 0 && w.kind == "burden" && self.p(w.who).wakeful() && self.holder(w.who) == who);
        if there { 1.6 } else { 1.0 }
    }
    /// How much sooner somebody takes that one along who was made for it.
    pub(in crate::life) fn is_for_going_along(&self, id: Id, g: Goal) -> f32 {
        match (self.on_another_body(id).map_or("", |w| w.ware().id), g) {
            ("hound", _) => 0.35,
            ("burden", Goal::Shop | Goal::Forage | Goal::Trade) => 0.60,
            ("scout", Goal::Stroll | Goal::Forage | Goal::Mourn) => 0.35,
            ("orderly", Goal::Heal | Goal::Visit) => 0.40,
            _ => 0.0,
        }
    }
    /// At nine she goes once through the house, and whoever wants it is seen to: also where nobody looks on.
    pub(super) fn they_go_through_their_houses(&mut self) {
        let v: Vec<(u32, Id)> = self.wrought.values().filter(|w| w.who != 0 && w.kind == "orderly" && self.p(w.who).wakeful()).map(|w| (w.no, w.who)).collect();
        for (no, id) in v {
            let Some(home) = self.p(id).home.map(|h| (h.town, h.lot)) else { continue };
            let k = ware("orderly").map_or(0.0, |w| w.main);
            let ill: Vec<Id> = self.towns[home.0 as usize].folk.iter().copied().filter(|i| *i != id && !self.live.contains(i) && self.p(*i).alive() && !self.p(*i).made() && self.p(*i).home.is_some_and(|h| (h.town, h.lot) == home) && self.p(*i).body.plight() > 0.08).take(6).collect();
            for i in ill {
                if !self.may_dress(no, id) { break }
                self.mend(i, id, k);
            }
        }
    }
    /// She has dressed somebody, or would like to. Six a day, and after that she wants bandages: is there one to be had?
    pub(super) fn may_dress(&mut self, no: u32, of: Id) -> bool {
        let day = (self.clock.t / DAY).floor() as i32;
        let Some(w) = self.page_mut(no) else { return false };
        let most = w.ware().num("dressings") as u8;
        if w.today.0 != day { w.today = (day, 0) }
        if w.today.1 < most {
            w.today.1 += 1;
            return true;
        }
        self.p_mut(of).bag.take(BANDAGE, 1) > 0
    }
}

impl Stage {
    /// Whoever is there on another body sees to what she is for. (Twice a second.)
    pub(super) fn they_go_about(&mut self) {
        let v: Vec<(u32, Id, &'static str)> = self.live.iter().flatten().filter_map(|a| self.soc.on_another_body(a.id).map(|w| (w.no, a.id, w.ware().id))).filter(|q| self.soc.p(q.1).wakeful()).collect();
        for (no, id, kind) in v.iter().copied() {
            // (nobody is as cheerful as they were, in there)
            let m = &mut self.soc.p_mut(id).mood;
            m.sadness = m.sadness.max(0.30);
            match kind {
                "hound" => self.a_hound_looks_about(no, id),
                "burden" => self.a_burden_minds_the_way(no, id),
                "scout" => self.a_scout_is_out(id),
                "orderly" => self.an_orderly_looks_round(no, id),
                _ => {}
            }
        }
        self.they_are_known_in_the_street();
        // ---- and now and then one of them has something to say
        if self.unsaid.hush > 0.0 || self.you.in_talk { return }
        let now = self.soc.clock.t;
        for (no, id, _) in v {
            let Some((by, at)) = self.goes_with(id) else { continue };
            let will = self.soc.will(no, by);
            if (at - self.you.pos).length() > 12.0 || will < UNWILLING || whereis::chance(self.soc.seed, no, now, 0x5A1E) > 0.004 * (0.4 + will) || self.get(id).is_none_or(|a| a.say.is_some() || a.busy_with_you || a.react.urgent()) { continue }
            let how = self.how_it_is_there(no, by, at);
            let Some(text) = self.soc.what_it_says(no, None, by, &how) else { continue };
            self.unsaid.hush = 14.0;
            self.her_line(no, id, by, text, 0.45);
            return;
        }
    }
    /// Whom she goes about with, and where they are.
    fn goes_with(&self, id: Id) -> Option<(Id, Vec3)> {
        let q = self.soc.p(id);
        let by = if q.follows != 0 { q.follows } else { q.droid.as_ref().map_or(0, |d| d.owner) };
        let at = if by == PLAYER { self.you.here.then_some(self.you.pos)? } else { self.get(by)?.pos };
        Some((by, at))
    }
    fn her_line(&mut self, no: u32, id: Id, to: Id, text: String, loud: f32) {
        if !self.unsaid.told(id ^ 0xB0D7_0000 ^ no << 4, self.time, 5.0) { return }
        let at = self.get(id).map_or(self.you.pos, |a| a.eye());
        self.speak_from(id, to, at, text, loud);
    }
    /// What is there to be asked of her, by the player, that nobody else could do? The likeliest first.
    pub(in crate::life) fn what_she_is_for(&self, id: Id) -> Vec<Verb> {
        let Some(w) = self.soc.on_another_body(id).filter(|_| self.soc.p(id).wakeful() && !self.soc.too_young(PLAYER)) else { return vec![] };
        let mine = self.soc.holder(id) == PLAYER || self.soc.p(id).follows == PLAYER;
        match w.ware().id {
            "burden" => vec![Verb::Baskets],
            "scout" if mine => vec![Verb::Point],
            "hound" if mine && self.soc.p(PLAYER).bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).is_some_and(|s| self.soc.whose_is_that(s, PLAYER).is_some()) => vec![Verb::Shown],
            _ => vec![],
        }
    }
    /// The player points: at whatever they are looking at, for whoever hangs in the air and goes about with them; or they hold out what they have in their hand, to whoever goes on all fours. What there is to say
    /// to that; nothing, if there is nobody by them who would know what is meant.
    pub fn points(&mut self) -> Option<String> {
        if !self.you.here || self.soc.wrought.is_empty() { return None }
        let mut v: Vec<(f32, Id, Verb)> = self.near(self.you.pos, 18.0).filter(|s| s.kind == Being::Person && !s.down).map(|s| ((s.pos - self.you.pos).length(), s.id)).filter_map(|(d, id)| {
            let k = self.what_she_is_for(id).into_iter().find(|k| matches!(k, Verb::Point | Verb::Shown))?;
            Some((d, id, k))
        }).collect();
        // (what one has in one's hand is meant before what one is looking at)
        v.sort_by(|a, b| (b.2 == Verb::Shown).cmp(&(a.2 == Verb::Shown)).then(a.0.total_cmp(&b.0)));
        let (_, id, k) = v.first().copied()?;
        Some(if k == Verb::Shown { self.is_shown_something(id) } else { self.is_sent_to_look(id) })
    }
    /// Who there is that one could point for just now, and which it would be: for whoever draws the keys.
    pub fn could_point(&self) -> Option<(Id, bool)> {
        if !self.you.here || self.soc.wrought.is_empty() { return None }
        let of = |k: Verb| self.near(self.you.pos, 18.0).filter(|s| s.kind == Being::Person && !s.down).map(|s| s.id).find(|id| self.what_she_is_for(*id).contains(&k));
        of(Verb::Shown).map(|i| (i, true)).or_else(|| of(Verb::Point).map(|i| (i, false)))
    }

    // ------------------------------------------------------------- the hound

    /// Is whoever she goes with about to do something to somebody she is fond of? Then she is before them; and stands between, if it goes on.
    fn a_hound_looks_about(&mut self, no: u32, id: Id) {
        // ---- she is on her way to somebody, and whoever sent her is behind: not out of their sight
        if let Some(by) = self.soc.p(id).told.as_deref().filter(|t| matches!(t.what, Order::Seek(_))).map(|t| t.by) {
            let at = if by == PLAYER { Some(self.you.pos) } else { self.get(by).map(|a| a.pos) };
            let (Some(at), Some(a)) = (at, self.get_mut(id)) else { return };
            if (at - a.pos).length() > 17.0 && matches!(a.plan.front(), Some(Step::Go { .. } | Step::Near { .. })) {
                a.halt();
                a.plan.push_front(Step::Wait(1.4));
                a.plan.push_front(Step::Face(at));
                (a.t, a.sub) = (0.0, 0.0);
            }
            return;
        }
        let Some((by, at)) = self.goes_with(id) else { return };
        let (now, Some(her)) = (self.time, self.get(id).map(|a| a.pos)) else { return };
        // ---- they are back. She would hold out her hand to them, as she always did
        if (her - at).length() < 5.0 {
            let o = self.unsaid.out.entry(id).or_default();
            let away = now - std::mem::replace(&mut o.met, now);
            if away > 240.0 && away < 1e6 && self.soc.is_fond_of(id, by) && self.get(id).is_some_and(|a| a.react.is_none() || matches!(a.react, React::Follow { .. })) {
                if let Some(a) = self.get_mut(id) {
                    a.halt();
                    a.react = React::None;
                    a.plan.push_front(Step::Show { act: Act::None, stance: Stance::Floor, secs: 2.6 });
                    a.plan.push_front(Step::Show { act: Act::Wave, stance: Stance::Stand, secs: 1.3 });
                    a.plan.push_front(Step::Face(at));
                    (a.t, a.sub) = (0.0, 0.0);
                    a.focus = Focus { at: at + Vec3::Y * 1.5, who: by, pull: 1.6, until: now + 5.0 };
                }
                return;
            }
        }
        if self.get(id).is_none_or(|a| matches!(a.react, React::Shield { .. } | React::Down { .. })) { return }
        let aims = self.shade(by).map(|s| (s.eye - Vec3::Y * 0.2, s.arm));
        let hers = self.near(at, 14.0).filter(|s| s.id != by && s.id != id && matches!(s.kind, Being::Person) && !s.kept).filter(|s| self.soc.is_fond_of(id, s.id)).find(|s| {
            let aimed = aims.is_some_and(|(eye, g)| g.is_some_and(|g| g.at(eye, s.middle(0.6))));
            aimed || self.get(by).is_some_and(|a| matches!(a.react, React::Fight { foe, .. } if foe == s.id))
        }).map(|s| s.id);
        let Some(whom) = hers else { return self.lies_down_beside(no, id) };
        if let Some(a) = self.get_mut(id) {
            a.halt();
            a.react = React::Shield { who: whom, from: by, t: 0.0 };
            a.focus = Focus { at: at + Vec3::Y * 1.5, who: by, pull: 1.8, until: now + 6.0 };
        }
        let line = if self.soc.p(whom).male { ware("hound").map_or("", |w| w.says[3]).to_string() } else { "Not her. She used to hold the door for me.".to_string() };
        self.her_line(no, id, by, line, 0.7);
    }
    /// Somebody who came up the road under the same lot is in one room with her, whatever has been made of them. She goes there, and lies down beside it; not a word.
    fn lies_down_beside(&mut self, no: u32, id: Id) {
        let Some(at) = self.soc.page(no).and_then(|w| w.sees).map(Vec3::from) else { return };
        if !self.get(id).is_some_and(|a| a.say.is_none() && !a.busy_with_you && (a.react.is_none() || matches!(a.react, React::Follow { .. }))) || !self.unsaid.told(id ^ 0x5EE5_0000, self.time, 90.0) { return }
        let now = self.time;
        let Some(a) = self.get_mut(id) else { return };
        a.halt();
        a.react = React::None;
        a.plan.push_front(Step::Show { act: Act::None, stance: Stance::Floor, secs: 14.0 });
        a.plan.push_front(Step::Face(at));
        a.plan.push_front(Step::Go { to: at, ok: 0.9, pace: Pace::Walk });
        (a.t, a.sub) = (0.0, 0.0);
        a.focus = Focus { at: at + Vec3::Y * 0.4, who: 0, pull: 1.4, until: now + 9.0 };
    }
    /// Something of somebody's is held out to her. Whose is it, and does she go? What there is to say to whoever holds it.
    pub fn is_shown_something(&mut self, id: Id) -> String {
        let name = self.soc.p(id).given.clone();
        let Some(s) = self.soc.p(PLAYER).bag.slots.get(self.you.slot).cloned().flatten() else { return format!("There is nothing in your hand that {name} could go by.") };
        let Some(whose) = self.soc.whose_is_that(&s, PLAYER) else { return format!("{name} turns it over with one hand. It is nobody's that she could find.") };
        if self.soc.too_young(whose) { return format!("{name} puts her hand on it, and looks at you, and stays where she is.") }
        let no = self.soc.on_another_body(id).map_or(0, |w| w.no);
        if self.soc.is_fond_of(id, whose) && self.soc.will(no, PLAYER) < 0.75 { return format!("{name} knows whose that is. She does not say so.") }
        if self.soc.p(whose).town != self.soc.p(id).town { return format!("{name} goes to the end of the street with it, and comes back. They are not in this town.") }
        if let Err(e) = self.gives_word(PLAYER, id, Order::Seek(whose), "") { return e }
        let (him, he) = if self.soc.p(whose).male { ("his", "He") } else { ("her", "She") };
        let what = if s.lump.is_some() { "arm" } else if s.wear.is_some() { "coat" } else { "thing" };
        let line = format!("That is {him} {what}. {he} went left. This way.").replace("her thing", "hers").replace("his thing", "his");
        self.her_line(no, id, PLAYER, line, 0.6);
        format!("{name} has it. She goes ahead: keep up with her.")
    }
    /// She stands before them. That was what there was to do; and she sits down.
    pub(in crate::life) fn has_found_them(&mut self, a: &mut Live, whom: Id, dt: f32) -> bool {
        if a.t - dt > 0.0 { return a.t > 2.4 }
        let by = self.soc.p(a.id).told.as_deref().map_or(0, |t| t.by);
        let eye = self.shade(whom).map_or(a.pos + Vec3::Y, |s| s.eye);
        a.stance = Stance::Floor;
        a.focus = Focus { at: eye, who: whom, pull: 1.6, until: self.time + 4.0 };
        let given = self.soc.p(whom).given.clone();
        let v = [format!("There. That is {given}."), "Here. It is still warm where they were sitting.".to_string(), format!("{given}. Somebody has something of yours.")];
        let text = v[a.rng.below(v.len())].clone();
        self.speak(a, if by != 0 { by } else { whom }, text, 0.7);
        self.is_back_with(a, by);
        false
    }
    /// She has done what she was sent for, and goes about with them again.
    fn is_back_with(&mut self, a: &mut Live, by: Id) {
        if let Some(no) = self.soc.on_another_body(a.id).map(|w| w.no) { self.soc.is_used(no, by); }
        let (now, at) = (self.soc.clock.t, a.pos.into());
        let q = self.soc.p_mut(a.id);
        (q.follows, q.told) = (by, (by > PLAYER).then(|| Box::new(Told { by, what: Order::Along, when: now, at, words: String::new(), tries: 0 })));
    }
    /// Somebody lies across the door, and the player is asleep behind it: is there a strange step out there just now? Whoever goes past on their own two feet, and does not belong to the house, nor is known in it.
    pub(in crate::life) fn a_strange_step(&self) -> Option<(Id, Id)> {
        let c = self.you.pos;
        let far = ware("hound").map_or(0.0, |w| w.num("wakes"));
        let her = self.soc.wrought.values().filter(|w| w.who != 0 && w.kind == "hound").map(|w| w.who).find(|i| {
            let q = self.soc.p(*i);
            q.wakeful() && (q.follows == PLAYER || self.soc.holder(*i) == PLAYER) && (Vec3::from(self.soc.whereabouts(*i)) - c).length() < 40.0
        })?;
        let t = self.soc.land.town_at(c.x.floor() as i32, c.z.floor() as i32)?.place;
        let (now, house) = (self.soc.clock.t, self.soc.land.lot_at(c.x.floor() as i32, c.z.floor() as i32));
        self.soc.towns[t as usize].folk.iter().copied().filter(|i| *i > PLAYER && *i != her).find(|i| {
            let q = self.soc.p(*i);
            let under_way = self.soc.errands[*i as usize].as_ref().is_some_and(|e| e.set_out <= now && e.arrive > now);
            under_way && !q.role.law() && q.follows != PLAYER && q.partner != PLAYER && (house.is_none() || q.home.map(|h| (h.town, h.lot)) != house) && !self.soc.p(PLAYER).tie(*i).is_some_and(|t| t.like > 0.2) && (Vec3::from(self.soc.whereabouts(*i)) - c).length() < far
        }).map(|i| (her, i))
    }
    /// And so the night is over. What she says to that.
    pub(in crate::life) fn is_woken_by_her(&mut self, her: Id, who: Id) {
        let q = self.soc.p(who);
        let whom = if self.soc.p(PLAYER).tie(who).is_some_and(|t| t.known > 0.05) { q.given.clone() } else { crate::life::say::art(q.stranger(&self.soc.clock)) };
        let name = self.soc.p(her).given.clone();
        self.toast(Tone::Warn, format!("{name} wakes you. There is a step outside: {whom}."));
        let line = BY_NIGHT[(whereis::chance(self.soc.seed, who, self.soc.clock.t, 0x01DE) * BY_NIGHT.len() as f32) as usize % BY_NIGHT.len()];
        let at = self.you.pos + Vec3::Y * 0.8;
        self.speak_from(her, PLAYER, at, line.to_string(), 0.4);
    }

    // ------------------------------------------------------------- the burden

    /// She does not go nearer than forty metres to a scrap works; and waits there for whoever she was behind, as long as they come back. And if somebody has hold of her hands, she calls.
    fn a_burden_minds_the_way(&mut self, no: u32, id: Id) {
        let k = ware("burden").expect("there is one");
        let Some(at) = self.get(id).map(|a| a.pos) else { return };
        let (now, force, stops) = (self.time, k.num("force"), k.num("stops"));
        self.at_the_lids(no, id, at, now, force);
        let waits = self.unsaid.out.entry(id).or_default().waits;
        if waits == 0 {
            let by = self.soc.p(id).follows;
            if by == 0 || self.soc.a_works_near(at, stops).is_none() { return }
            if let Some(o) = self.unsaid.out.get_mut(&id) { o.waits = by }
            let t = self.soc.clock.t;
            let q = self.soc.p_mut(id);
            (q.follows, q.told) = (0, Some(Box::new(Told { by, what: Order::Stay, when: t, at: at.into(), words: String::new(), tries: 0 })));
            if let Some(a) = self.get_mut(id) { a.halt(); a.plan.clear(); a.react = React::None; }
            self.her_line(no, id, by, "No nearer than this. Whoever wants it over there carries it. I shall be here.".into(), 0.7);
            return;
        }
        // ---- they are back, and going the other way
        let there = if waits == PLAYER { Some(self.you.pos) } else { self.get(waits).map(|a| a.pos) };
        if self.soc.p(id).follows != 0 || there.is_some_and(|p| (p - at).length() < 9.0 && self.soc.a_works_near(p, stops).is_none()) {
            if let Some(o) = self.unsaid.out.get_mut(&id) { o.waits = 0 }
            let q = self.soc.p_mut(id);
            if q.follows == 0 { (q.follows, q.told) = (waits, None) }
            if let Some(a) = self.get_mut(id) { a.plan.clear(); a.react = React::Follow { who: waits }; }
        }
    }
    /// Half a second of somebody bending at her two hands.
    fn at_the_lids(&mut self, no: u32, id: Id, at: Vec3, now: f32, force: f32) {
        let o = self.unsaid.out.entry(id).or_default();
        let (by, up) = (o.by, o.open > now);
        if by == 0 {
            if let Some(w) = self.soc.page_mut(no) { w.set = up as u8 }
            return;
        }
        if (self.you.pos - at).length() > 2.6 {
            (o.by, o.bent) = (0, 0.0);
            let name = self.soc.p(id).given.clone();
            self.toast(Tone::Word, format!("You let go, and {name} shuts them again."));
            return;
        }
        o.bent += 0.5;
        if o.bent >= force {
            (o.by, o.bent, o.open) = (0, 0.0, now + 90.0);
            self.toast(Tone::Harm, "They have given. The lids are up.");
            return;
        }
        if let Some(a) = self.get_mut(id) { a.halt(); a.react = React::Held { by } }
        if self.unsaid.told(id ^ 0xCA11_0000, now, 6.0) {
            self.noises.push(Noise { at: at + Vec3::Y, loud: 26.0, by: id, dire: true, plea: Plea::Help });
            let owner = self.soc.holder(id);
            let whose = if owner > PLAYER { self.soc.p(owner).given.clone() } else { "Help".into() };
            let v = [format!("{whose}! Somebody has got hold of the lids!"), "They are not yours. Let go. Let go of my hands.".to_string(), "Help! In the street! Somebody is at the baskets!".to_string(), "You are bending them the wrong way. They do not go that way.".to_string()];
            self.speak_from(id, by, at + Vec3::Y * 1.2, v[(now / 6.0) as usize % v.len()].clone(), 1.0);
        }
    }
    /// May somebody look into the baskets, as it stands? What there is to be said to them, if they may not.
    pub(in crate::life) fn may_look_in(&mut self, id: Id) -> Result<(), String> {
        let (name, now) = (self.soc.p(id).given.clone(), self.time);
        let Some((no, force)) = self.soc.on_another_body(id).map(|w| (w.no, w.ware().num("force"))) else { return Err(String::new()) };
        let owner = self.soc.holder(id);
        let o = self.unsaid.out.entry(id).or_default();
        if owner == PLAYER || owner == 0 || self.soc.p(id).follows == PLAYER {
            o.open = now + 7.0;
            self.puts_it_on_top(id);
            let (full, says) = (self.soc.p(id).bag.iter().count(), ware("burden").map_or([""; 5], |w| w.says));
            let text = match full { 0 => "They are empty. Both. I have counted them.".to_string(), 23 => says[0].to_string(), 24 => "Twenty-four. There was one that I had asked you for.".to_string(), n if n % 5 == 0 => says[1].to_string(), n => format!("{} are full. The one on the left at the back is mine. There is nothing in it.", crate::life::talk::cap(&crate::life::say::count(n as f32))) };
            if self.unsaid.told(id ^ 0xCA12_0000, now, 45.0) { self.her_line(no, id, PLAYER, text, 0.5) }
            return Ok(());
        }
        if o.open > now { return Ok(()) }
        if o.by == PLAYER { return Err(format!("They give a little. {} seconds more of that, and {name} is calling.", (force - o.bent).ceil())) }
        (o.by, o.bent) = (PLAYER, 0.0);
        Err(format!("Her two hands are shut over the lids. You take hold of one of them, and bend it back. Stay by her: {force:.0} seconds."))
    }
    /// Something has been taken out of the baskets, by whoever may. She says thank you.
    pub(in crate::life) fn is_lighter(&mut self, id: Id) {
        let Some(no) = self.soc.on_another_body(id).filter(|w| w.kind == "burden").map(|w| w.no) else { return };
        if self.soc.holder(id) != PLAYER && self.soc.p(id).follows != PLAYER || !self.unsaid.told(id ^ 0xCA13_0000, self.time, 90.0) { return }
        self.soc.is_used(no, PLAYER);
        self.her_line(no, id, PLAYER, ware("burden").map_or("", |w| w.says[2]).to_string(), 0.45);
    }
    /// If she cares to: what one will be wanting lies on top. Bandages, when one bleeds; and rounds for what one has in one's hand.
    fn puts_it_on_top(&mut self, id: Id) {
        let no = self.soc.on_another_body(id).map_or(0, |w| w.no);
        if self.soc.will(no, PLAYER) <= ware("burden").map_or(0.5, |w| w.num("gives")) { return }
        let me = self.soc.p(PLAYER);
        let rounds = me.bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).and_then(|s| s.arms()).map_or(0, |p| crate::life::item::feed(p.class));
        let bleeds = me.body.bleeding() > 0.01;
        let bag = &mut self.soc.p_mut(id).bag.slots;
        let mut top = 0;
        for want in [if bleeds { BANDAGE } else { 0 }, rounds] {
            if want == 0 { continue }
            if let Some(i) = (top..bag.len()).find(|i| bag[*i].as_ref().is_some_and(|s| s.id == want)) { bag.swap(top, i); top += 1 }
        }
    }

    // ------------------------------------------------------------- the scout

    /// Where she has been told to look, if she has.
    pub(in crate::life) fn where_to_look(&self, id: Id) -> Option<Vec3> {
        self.unsaid.out.get(&id).map(|o| o.at).filter(|p| *p != Vec3::ZERO)
    }
    /// Where the player looks is where they point: as far as one sees that way, and no further than she goes. She sets out; or why not.
    pub fn is_sent_to_look(&mut self, id: Id) -> String {
        let k = ware("scout").expect("there is one");
        let store = self.store.clone();
        let look = self.you.look.normalize_or(Vec3::NEG_Z);
        let mut r = Reader::new(&store);
        let far = space::cast(&mut r, self.you.eye, look, k.main, false).map_or(k.main, |h| h.dist) - 1.0;
        drop(r);
        let at = self.you.eye + look * far.max(2.0);
        let name = self.soc.p(id).given.clone();
        if self.soc.a_works_near(at, 6.0).is_some() { return format!("{name} looks at you, and then at the sky. She does not go and look at that.") }
        match self.goes_to_look(PLAYER, id, at) { Ok(()) => format!("{name} goes to look."), Err(e) => e }
    }
    /// The same for anybody: it costs her a tenth of her cell.
    fn goes_to_look(&mut self, by: Id, id: Id, at: Vec3) -> Result<(), String> {
        let k = ware("scout").expect("there is one");
        let name = self.soc.p(id).given.clone();
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.charge < k.num("cell")) { return Err(format!("{name} has hardly enough in the cell to hang there.")) }
        let o = self.unsaid.out.entry(id).or_default();
        (o.at, o.seen) = (at, vec![]);
        self.gives_word(by, id, Order::Look, "")?;
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.charge = (d.charge - k.num("cell")).max(0.0) }
        Ok(())
    }
    /// She hangs there and looks round: whom there is to be seen from where she is.
    fn a_scout_is_out(&mut self, id: Id) {
        let told = self.soc.p(id).told.as_deref().filter(|t| t.what == Order::Look).map(|t| t.by);
        let Some(at) = self.get(id).map(|a| a.pos) else { return };
        let Some(by) = told else { return self.points_for_her(id, at) };
        if !self.get(id).is_some_and(|a| matches!(a.plan.front(), Some(Step::Show { .. }))) { return }
        let most = ware("scout").map_or(6.0, |w| w.num("tells")) as usize;
        let mut seen = self.unsaid.out.get(&id).map_or(vec![], |o| o.seen.clone());
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let eye = at + Vec3::Y * 1.4;
        for s in self.near(at, 24.0).filter(|s| s.id != id && s.id != by && matches!(s.kind, Being::Person | Being::You | Being::Machine) && !s.kept) {
            if seen.len() < most && !seen.contains(&s.id) && space::sight(&mut r, eye, s.eye) > 0.3 { seen.push(s.id) }
        }
        drop(r);
        self.unsaid.out.entry(id).or_default().seen = seen;
    }
    /// Whoever else has one with them points as well, now and then, when they are out: at the next corner, or at whatever is behind that wall.
    fn points_for_her(&mut self, id: Id, at: Vec3) {
        let by = self.soc.p(id).follows;
        if by <= PLAYER || !self.unsaid.told(id ^ 0x0100_4A00, self.time, 75.0) { return }
        let Some((p, yaw, free)) = self.get(by).map(|a| (a.pos, a.yaw, a.react.is_none() && a.chat.is_none() && a.say.is_none() && !a.anchored && a.bound == Bound::Free)) else { return };
        if !free || (p - at).length() > 12.0 || self.soc.too_young(by) || self.soc.land.lot_at(p.x.floor() as i32, p.z.floor() as i32).is_some() { return }
        let k = whereis::chance(self.soc.seed, id, self.soc.clock.t, by as i64);
        let to = p + crate::life::live::dir_of(yaw + (k - 0.5) * 1.6) * (18.0 + 26.0 * k) + Vec3::Y * 2.0;
        if self.soc.a_works_near(to, 6.0).is_some() || self.goes_to_look(by, id, to).is_err() { return }
        let mut r = Rng::new(hash(self.soc.seed, &[by as i64, id as i64, (self.time * 10.0) as i64]));
        let line = self.in_their_words(by, id, Order::Look, &mut r);
        let (eye, now) = (p + Vec3::Y * 1.5, self.time);
        if let Some(a) = self.get_mut(by) { a.focus = Focus { at: to, who: 0, pull: 1.5, until: now + 2.5 } }
        self.speak_from(by, id, eye, line, 0.6);
    }
    /// She is back, and says it.
    pub(in crate::life) fn tells_what_she_saw(&mut self, a: &mut Live, to: Id, dt: f32) -> bool {
        if a.t - dt > 0.0 { return a.t > 1.6 }
        let seen = self.unsaid.out.get_mut(&a.id).map_or(vec![], |o| { o.at = Vec3::ZERO; std::mem::take(&mut o.seen) });
        let text = self.what_she_saw(a.id, to, &seen);
        if let Some(s) = self.shade(to).copied() { self.turn(a, yaw_of(s.pos - a.pos), dt); a.focus = Focus { at: s.eye, who: to, pull: 1.4, until: self.time + 5.0 } }
        self.speak(a, to, text, 0.6);
        // (whoever is told that there is something large out there does not stand about)
        if to > PLAYER && seen.iter().any(|i| is_beast(*i)) { if let Some(b) = self.get_mut(to) { b.feel("fear", 0.6) } }
        self.is_back_with(a, to);
        false
    }
    /// Up to six of them: by name, whom she knows or whoever she tells it to; the others as one would say what they are.
    fn what_she_saw(&self, id: Id, by: Id, seen: &[Id]) -> String {
        if seen.is_empty() { return "There is nobody there. There is a wall, and I have looked behind it.".into() }
        let clock = self.soc.clock;
        let knows = |i: Id| [id, by].iter().any(|w| self.soc.p(*w).tie(i).is_some_and(|t| t.known > 0.05));
        let mut v: Vec<String> = seen.iter().map(|i| {
            if is_beast(*i) { return "something large".to_string() }
            if *i == PLAYER { return "you know who".to_string() }
            let q = self.soc.p(*i);
            let who = if knows(*i) { q.given.clone() } else { crate::life::say::art(q.stranger(&clock)) };
            let does = self.doing(*i);
            if does.is_empty() { who } else { format!("{who}, {does}") }
        }).collect();
        let last = v.pop().unwrap_or_default();
        let all = if v.is_empty() { last } else { format!("{}; and {last}", v.join("; ")) };
        format!("{}. {}.", crate::life::talk::cap(&crate::life::say::count(seen.len() as f32)), crate::life::talk::cap(&all))
    }

    // ------------------------------------------------------------- the orderly

    /// Whoever is worst within her reach; and whoever has her comes first when it is a near thing. At nine she goes once through the house, and in the morning she says who coughed.
    fn an_orderly_looks_round(&mut self, no: u32, id: Id) {
        let k = ware("orderly").expect("there is one");
        let Some(at) = self.get(id).map(|a| a.pos) else { return };
        let owner = self.soc.holder(id);
        if self.unsaid.told(id ^ 0x0D2E_0000, self.time, 3.0) {
            let bad = |s: &Stage, i: Id| { let b = &s.soc.p(i).body; b.plight().max(if b.bleeding() > 0.01 { 0.2 } else { 0.0 }) };
            let mut v: Vec<(f32, Id)> = self.near(at, k.num("reach")).filter(|s| s.id != id && matches!(s.kind, Being::Person | Being::You)).map(|s| s.id).filter(|i| self.soc.p(*i).alive() && !self.soc.p(*i).made()).map(|i| (bad(self, i), i)).filter(|q| q.0 > 0.10).collect();
            // (whoever she belongs to, when it is a near thing; else whoever is worst)
            v.sort_by(|a, b| (b.1 == owner && b.0 > 0.45, b.0).partial_cmp(&(a.1 == owner && a.0 > 0.45, a.0)).unwrap_or(std::cmp::Ordering::Equal));
            let wounds = |s: &Stage, i: Id| s.soc.p(i).body.wounds.iter().any(|w| !w.bound && w.kind.open());
            if let Some((_, who)) = v.into_iter().find(|q| wounds(self, q.1)) {
                if self.soc.may_dress(no, owner) {
                    self.soc.mend(who, id, k.main);
                    self.soc.is_used(no, who);
                    if who == PLAYER { self.toast(Tone::Word, format!("{} has dressed it.", self.soc.p(id).given.clone())) }
                    let line = k.says[if owner == who { 0 } else { 1 }].to_string();
                    self.her_line(no, id, who, line, 0.5);
                } else if owner == PLAYER && self.unsaid.told(id ^ 0x0D2F_0000, self.time, 120.0) {
                    self.her_line(no, id, owner, "That was the sixth today. I want bandages. You need not look at me: at the bandages.".into(), 0.5);
                }
                return;
            }
        }
        // ---- in the morning, to whoever has her
        let (hour, day) = (self.soc.clock.hour(), (self.soc.clock.t / DAY).floor());
        if (6.0..9.5).contains(&hour) && self.unsaid.told(id ^ 0x0D30_0000, self.time, 3600.0) {
            let Some((by, _)) = self.goes_with(id).filter(|q| (q.1 - at).length() < 7.0) else { return };
            let house = self.soc.p(id).home.map(|h| (h.town, h.lot));
            let ill = self.live.iter().flatten().map(|a| a.id).filter(|i| *i != by && *i != id && !self.soc.p(*i).made() && self.soc.p(*i).home.map(|h| (h.town, h.lot)) == house && house.is_some()).find(|i| self.soc.p(*i).body.plight() > 0.04 || hash01(self.soc.seed, &[*i as i64, day as i64, 0xC0F]) < 0.08);
            let text = match ill { Some(i) => format!("{} coughed. Twice before two, and once after. I have written it down.", self.soc.p(i).given), None => k.says[3].to_string() };
            self.her_line(no, id, by, text, 0.45);
        }
    }

    // ------------------------------------------------------------- in the street

    /// Whoever knew her, and sees her go by on another body or on two wheels, stops and says so; and whoever signed for it speaks of the weather. (Of what is held or worn that is `they_are_known`.)
    fn they_are_known_in_the_street(&mut self) {
        let here = self.you.pos;
        let there: Vec<(u32, Id, Id, Id, Vec3)> = self.soc.wrought.values().filter(|w| w.who != 0 && matches!(w.ware().way, Way::Body | Way::Wheels)).filter_map(|w| {
            let at = self.get(w.who)?.pos;
            Some((w.no, w.who, w.by, self.soc.holder(w.who), at))
        }).filter(|q| (q.4 - here).length() < 34.0).collect();
        for (no, her, signed, by, at) in there {
            let v: Vec<Id> = self.live.iter().flatten().filter(|a| a.id != by && a.id != her && a.react.is_none() && !a.busy_with_you && a.chat.is_none() && a.say.is_none() && !a.anchored && a.ride.is_none() && (a.pos - at).length() < 7.5)
                .filter(|a| a.seen.iter().any(|s| s.id == her && s.sure > 0.4 && s.t < 2.5) && !self.soc.too_young(a.id))
                .filter(|a| a.id == signed || self.soc.p(a.id).tie(her).is_some_and(|t| t.known > 0.45) || self.soc.of_its_house(a.id, her)).map(|a| a.id).collect();
            let Some(id) = v.into_iter().find(|i| self.unsaid.told(i ^ 0x2C18_0000 ^ no << 8, self.time, 1500.0)) else { continue };
            let p = whereis::chance(self.soc.seed, no, self.soc.clock.t, id as i64);
            let given = self.soc.p(her).given.clone();
            let text = if id == signed { words::WEATHER[(p * words::WEATHER.len() as f32) as usize % words::WEATHER.len()].to_string() } else { seen_as(self.soc.page(no).map_or("", |w| w.ware().id), self.soc.p(her).droid.as_deref().is_some_and(|d| matches!(d.class(), crate::droid::Class::Fembot | crate::droid::Class::Nandroid)), p).replace("{her}", &given) };
            let now = self.time;
            let Some(a) = self.get_mut(id) else { continue };
            let eye = a.pos + Vec3::Y * 1.5;
            if id == signed { a.focus = Focus { at: a.pos * 2.0 - at + Vec3::Y * 2.2, who: 0, pull: 1.4, until: now + 3.0 } } else { a.react = React::Gawk { at: at + Vec3::Y, who: her, t: 3.5 } }
            self.speak_from(id, her, eye, text, 0.55);
            return;
        }
    }
}
/// What she says, by night, to whoever lies behind the door.
const BY_NIGHT: [&str; 5] = ["Behind you. Two. One of them is holding his breath.", "There is somebody by the wall. They have stopped, because I have stopped.", "Not one of ours. That is the second time past the door.", "I did not want to wake you. I listened for as long as I could.", "They have tried the handle. They thought that nobody lay here."];
/// What somebody says who knew her, and sees her as she is now.
const SEEN: [&str; 5] = [
    "That is {her}. That is {her}'s face, on that.", "I had been told that {her} was doing well. That she had a position.", "Good day, {her}. One says good day. What else does one say?", "Do not stare. That is {her}, from the corner. She can see you staring.",
    "They have left her the hair. That was good of them.",
];
/// And what is true of one sort of them only.
const SEEN_SO: [(&str, &str); 6] = [
    ("hound", "{her}? Is that you, down there?"), ("hound", "I know those hands. They are flat on the ground, and I know them."), ("burden", "She used to be taller than I am."), ("scout", "Up there. That is {her}. I had not looked up, till she said my name."),
    ("orderly", "{her} has a coat with buttons now. It is not a coat."), ("roadster", "Those are {her}'s hands, round that. She used to wave with them."),
];
/// One of them, that is so of her: by the sort of thing that she is, and whether she is one of those who have hair.
fn seen_as(kind: &str, hair: bool, p: f32) -> &'static str {
    let v: Vec<&str> = SEEN.iter().copied().take(if hair { 5 } else { 4 }).chain(SEEN_SO.iter().filter(|q| q.0 == kind).map(|q| q.1)).collect();
    v[(p * v.len() as f32) as usize % v.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_said_in_the_street_is_short_and_nobodys_but_theirs() {
        let mut seen = std::collections::HashSet::new();
        for l in SEEN.into_iter().chain(SEEN_SO.map(|q| q.1)).chain(BY_NIGHT) { assert!(l.chars().count() < 110 && l.ends_with(['.', '?', '!']) && seen.insert(l), "{l:?}") }
    }
}
