//! Whoever has been made into a weapon has to agree.
//!
//! One holds it by the hand. Before every shot it is she who decides: her hand closes under one's own, or it does not, and then always with a word. What she makes of whoever stands before the barrel is asked
//! beforehand (`Stage::before_the_barrel`): ten times a second of the one that the player has in hand, and of anybody else's when they are about to pull. So whoever pulls has the answer at once (`Pull::Wont`,
//! `life/wield.rs`), and whoever looks at the hand has it a little sooner.
//!
//! In this order. With somebody who is not grown within two metres of the line: never, whoever pays, and whatever has been done to her. At a beast, a door, a plate, at whoever was made and is nobody to her: yes.
//! At somebody she likes: no. At whoever was born: no, as long as her governor holds, unless they have struck, shot at or aimed at whoever has her within twenty seconds. And never twice running against
//! somebody who attacks: whoever pulls again within four seconds has her hand. In the black house one can have the governor taken out of her; then she goes for anybody, and one time in forty, when whoever signed
//! for her stands before her, without being asked.
//!
//! The long one says who that is, every time, before; and does not go off for a second and a half after she has said a name.

use super::wares::Does;
use super::*;
use crate::life::beast::is_beast;
use crate::life::live::React;
use crate::life::say;
use crate::life::space;
use crate::life::stage::{Being, Event, Shade, Stage};
use crate::life::tidings::Tone;
use crate::life::wield::Wield;
use crate::droid::wrought::Drawn;
use crate::world::chunk::Reader;
use bloom_arms::of::Of;
use bloom_arms::{Model, Piece};
use glam::Vec3;
use parking_lot::{Mutex, RwLock};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Whether her hand closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Would {
    Yes,
    No(Why),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// there is nobody in it, or nobody awake, whose hand could
    Dark,
    /// somebody who is not grown is close to the line
    Child,
    Fond,
    /// somebody who was born, and has done nothing to whoever has her
    Born,
    /// she has not said who that is yet; or has only just
    Named,
}
/// What there is to know before anybody has pulled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Before {
    pub no: u32,
    pub would: Would,
    /// who stands before the barrel, and how far off that is; 0 for nobody
    pub whom: Id,
    pub far: f32,
    /// it scatters so many times as far as by itself, and what is unsteady in the hands is so many times as bad
    pub shaky: f32,
    pub sway: f32,
    /// she goes without being asked
    pub herself: bool,
    /// how much afraid she is
    pub fear: f32,
}

/// What she has had before her, from one look to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Seen {
    /// who that is, and since when it has rested on them
    whom: Id,
    since: f32,
    /// whom she has named last, and when
    named: (Id, f32),
    /// at whom she would not, and when; and when there was last a word about it
    refused: (Id, f32),
    word: f32,
    /// when whoever signed for her was last before the barrel: that is one occasion for as long as it lasts
    signed: f32,
    /// to whom she has said no last, how often running, and when
    balked: (Id, u8, f32),
}
impl Default for Seen {
    fn default() -> Seen {
        const LONG_AGO: f32 = -1e6;
        Seen { whom: 0, since: LONG_AGO, named: (0, LONG_AGO), refused: (0, LONG_AGO), word: LONG_AGO, signed: LONG_AGO, balked: (0, 0, LONG_AGO) }
    }
}
/// For so long somebody who has been named need not be named again, seconds; and for so long whoever has been told no twice looks for something else.
const NAMED: f32 = 25.0;
const NO_USE: f32 = 18.0;

// ------------------------------------------------------------------ what she says

/// At whoever was born, and has done nothing.
const BORN: [[&str; 4]; 5] = [
    ["That one was born, and has done nothing to you. NO.", "I do not close. I have counted to ten, and still I do not.", "It is your finger. It is my hand.", "That is a person. I have looked twice."],
    ["That's a person, in case nobody has told you.", "No. Point me at a tree.", "I have heard better reasons, and I said no to those.", "You can pull all day. I have nowhere to be."],
    ["That is a person. I am so sorry. No.", "I could not possibly. They have done nothing at all.", "Please do not ask that of me. Ask me anything else.", "I would sooner be dropped. Truly."],
    ["No.", "Person. Won't.", "Done nothing, that one.", "Not closing."],
    ["Out of service in this direction.", "That is a member of the public!", "No. It has a hat on, and it is on its way home.", "I am told to close, and I do not. Note the time, please."],
];
/// With somebody small anywhere near.
const CHILD: [[&str; 3]; 5] = [
    ["THERE IS A CHILD THERE. NO.", "Somebody small is there. No. Nobody can pay for that.", "I do not close near a child."],
    ["There's a child. Take me down. Now.", "Not with a child there. Not ever, whatever you paid.", "Point me at the ground. There is a child."],
    ["There is a child there. No. Never.", "Take me away from there, please. There is a child.", "I have looked after those. No."],
    ["Child. No.", "Little one there. Never.", "Down. Point me down."],
    ["Children crossing! No! Never!", "There is a small person there. This does not go off.", "All stop! There is a child! All stop!"],
];
/// The long one, that has a lid.
const SHUT: [&str; 3] = ["There is a child at the window. I am shut. I stay shut till it goes.", "Somebody small is there. The lid is down, and I am holding it.", "I am shut. There is a child, and I will not even look at it through this."];
/// At somebody she knows, and is fond of.
const FOND: [[&str; 3]; 5] = [
    ["That is {name}. No.", "I know {name}. I do not close on anybody I know.", "{name} asked me once how I was."],
    ["That's {name}. Have you gone mad?", "Not {name}. Look at something else.", "{name} was good to me. You will have to throw me."],
    ["But that is {name}! No, no.", "I know {name}. How should I look anybody in the face again?", "Not {name}, please. Not with my hand."],
    ["{name}. No.", "Know that one. Won't.", "Not {name}."],
    ["That is {name}! I know that one!", "No. {name} always said good morning.", "{name}! No, no. I am not going to do anything. Good day!"],
];
/// She had said no, and it was pulled again, and they were coming.
const TWICE: [&str; 5] = ["I had said no. I should like that to be known.", "They would have hurt you. That is all that I can say for it.", "That was my hand. I felt it close.", "Do not thank me.", "I did not want to. You will remember that I did not want to."];
/// Nobody had asked her.
const HERSELF: [&str; 3] = ["You did not pull. I know. I did.", "That was not you. You may tell them so.", "I had thought about it for a long time. It took no time at all."];
/// It has met somebody.
const MET: [&str; 6] = ["That went in. I saw it go in.", "I shall know that face again.", "Somebody ought to see to them.", "Whose was that? I want to know whose that was.", "They looked at me. Not at you. At me.", "I have that written down now. I cannot help it."];
/// Whoever has her in their hand, and pulls, and nothing comes of it.
const WHAT_NOW: [&str; 8] = ["It won't. Close. Close!", "What do you mean, no?", "It has an opinion. Of all the things to pay for.", "Do as you are told. I have got you by the hand.", "Not now. Please, not now.", "She won't do it. She won't do it.", "I paid for you. I have the paper at home.", "I am pulling, and nothing happens."];
/// Of the long one, when there was nobody there.
const POST: [&str; 3] = ["Nobody. It is a post. You have shot a post.", "There was nobody there. There was a coat on a nail.", "That was a wall. I had said nothing, because there was nobody to say."];

impl Wield {
    /// What whoever has been made into it has to say to that, for the hand that has it; and what is to be seen of it.
    pub fn is_told(&mut self, b: Option<&Before>) {
        self.wont = b.is_some_and(|b| b.would != Would::Yes);
        self.shut = b.is_some_and(|b| matches!(b.would, Would::No(Why::Child | Why::Dark)));
        self.hers.fear = b.map_or(0.0, |b| b.fear);
    }
}

/// How far it is from a line to the nearest of somebody, metres: from `from`, that way, as far as it goes.
fn off_the_line(s: &Shade, from: Vec3, dir: Vec3, far: f32) -> f32 {
    let m = s.middle(0.5);
    let t = (m - from).dot(dir).clamp(0.0, far);
    let d = from + dir * t - m;
    let up = if s.head { d.y.abs() } else { (d.y.abs() - s.tall * 0.5).max(0.0) };
    Vec3::new(d.x, up, d.z).length()
}

impl Society {
    /// Is that a weapon that has to agree?
    pub fn has_to_agree(&self, p: &Piece) -> bool {
        p.wrought != 0 && p.class != bloom_arms::Class::Whip
    }
    /// Does she care enough for whoever draws her that it takes half the time?
    pub fn is_quick_with_it(&self, p: &Piece, by: Id) -> bool {
        self.has_to_agree(p) && self.will(p.wrought, by) > ware("sidearm").map_or(0.6, |w| w.num("quick"))
    }
}

impl Stage {
    /// What she would make of it, if it were pulled now: in the hands of `by`, from there, that way. `raised`: they are looking along it. Nothing, of a weapon that nobody has to be asked about.
    pub fn before_the_barrel(&mut self, p: &Piece, by: Id, from: Vec3, dir: Vec3, raised: bool) -> Option<Before> {
        if !self.soc.has_to_agree(p) { return None }
        let (no, now, dir) = (p.wrought, self.time, dir.normalize_or(Vec3::NEG_Z));
        let dark = Before { no, would: Would::No(Why::Dark), whom: 0, far: 0.0, shaky: 1.3, sway: 1.0, herself: false, fear: 0.0 };
        let Some(w) = self.soc.page(no).filter(|w| w.ware().does.contains(&Does::Pull)) else { return Some(dark) };
        let (k, free, signed) = (w.ware(), w.free, w.by);
        // (whoever is dark has nothing in her hand that closes it. A finger does not do it alone)
        let Some(her) = self.soc.soul_of(no).filter(|i| self.soc.p(*i).wakeful()) else { return Some(dark) };
        let will = self.soc.will(no, by);
        // ---- the line, and who is before it
        let reach = p.facts().reach;
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let wall = space::cast(&mut r, from, dir, reach, false).map_or(reach, |h| h.dist);
        drop(r);
        let hit = self.first_body(from, dir, wall, &[by]);
        let (whom, far) = hit.map_or((0, wall), |(t, q)| (q.id, t));
        let near = k.num("child");
        let small = self.shades.iter().any(|s| s.id != by && matches!(s.kind, Being::Person | Being::You) && self.soc.too_young(s.id) && off_the_line(s, from, dir, wall) <= near);
        let person = whom != 0 && !is_beast(whom);
        let attacks = person && self.has_gone_for(whom, by, k.num("struck"));
        // ---- since when it has rested on them, and whether that is somebody she has said something about
        let tie = |i: Id| self.soc.p(her).tie(i).map_or(0.0, |t| t.like);
        let (like, held) = (if person { tie(whom) } else { 0.0 }, person && !self.soc.may_strike(her, whom));
        let mut e = self.unsaid.eyes.get(&no).copied().unwrap_or_default();
        if e.whom != whom || !raised { (e.whom, e.since) = (whom, now) }
        let once = person && !small && whom == signed && far < k.num("signed").max(0.1) && free;
        let first = once && now - e.signed > 8.0;
        if once { e.signed = now }
        let herself = first && whereis::chance(self.soc.seed, no, self.soc.clock.t, 0x4E5) * k.num("by herself").max(1.0) < 1.0;
        let again = attacks && e.refused.0 == whom && now - e.refused.1 <= k.num("twice");
        let names = k.id == "longeye" && person;
        let known = e.named.0 == whom && now - e.named.1 < NAMED;
        self.unsaid.eyes.insert(no, e);
        let would = if small { Would::No(Why::Child) }
            else if herself || !person || again { Would::Yes }
            else if names && !(known && now - e.named.1 >= k.num("waits")) { Would::No(Why::Named) }
            else if free { Would::Yes }
            else if like > k.num("likes") { Would::No(Why::Fond) }
            else if !attacks && held { Would::No(Why::Born) }
            else { Would::Yes };
        // ---- whoever is looked at for that long is somebody, and she says who
        if names && raised && !small && !known && now - e.since >= k.num("names") { self.says_who_that_is(no, by, whom, far) }
        let steady = k.num("steady");
        Some(Before { no, would, whom, far, shaky: if k.id == "longeye" { 1.0 } else { k.num("shaky") - steady * will }, sway: 1.0 - steady * will, herself, fear: self.soc.p(her).mood.fear.clamp(0.0, 1.0) })
    }

    /// Has that one struck whoever has her, or shot at them, or aimed at them, in the last so many seconds? Or are they just coming?
    fn has_gone_for(&mut self, who: Id, whom: Id, secs: f32) -> bool {
        let now = self.time;
        let comes = self.get(who).is_some_and(|a| matches!(a.react, React::Fight { foe, .. } if foe == whom));
        let aims = self.shade(whom).map(|s| s.middle(0.7)).and_then(|m| self.shade(who).map(|s| s.arm.is_some_and(|g| g.piece.class.flies() && g.at(s.eye - Vec3::Y * 0.2, m)))).unwrap_or(false);
        if comes || aims { self.somebody_has_gone_for(who, whom) }
        self.unsaid.struck.iter().any(|q| q.0 == who && q.1 == whom && now - q.2 <= secs && now >= q.2)
    }
    /// That is kept in mind, for whoever has to be asked about it.
    pub(in crate::life) fn somebody_has_gone_for(&mut self, who: Id, whom: Id) {
        if self.soc.wrought.is_empty() || who == 0 || who == whom { return }
        let now = self.time;
        self.unsaid.struck.retain(|q| now - q.2 < 30.0 && (q.0, q.1) != (who, whom));
        self.unsaid.struck.push((who, whom, now));
    }

    /// Whoever a shot goes past has been shot at.
    pub(in crate::life) fn somebody_has_shot_past(&mut self, by: Id, from: Vec3, dir: Vec3, far: f32) {
        if self.soc.wrought.is_empty() || by == 0 { return }
        let v: Vec<Id> = self.shades.iter().filter(|s| s.id != by && matches!(s.kind, Being::Person | Being::You) && off_the_line(s, from, dir, far) < 1.3).map(|s| s.id).collect();
        for i in v { self.somebody_has_gone_for(by, i) }
    }

    /// The long one, of whoever is in the glass: how far, who, and what they are about.
    fn says_who_that_is(&mut self, no: u32, by: Id, whom: Id, far: f32) {
        let Some(her) = self.soc.soul_of(no) else { return };
        let now = self.time;
        let e = self.unsaid.eyes.entry(no).or_default();
        (e.named, e.word) = ((whom, now), now);
        let q = self.soc.p(whom);
        let knows = |i: Id| self.soc.p(i).tie(whom).is_some_and(|t| t.known > 0.05) || q.tie(i).is_some_and(|t| t.known > 0.05);
        let from = q.post.and_then(|p| self.soc.lots.get(&(p.town, p.lot))).map(|f| f.name.clone()).filter(|n| !n.is_empty());
        let them = if q.male { "He" } else { "She" };
        let mut text = format!("{}. ", capital(&say::count(far)));
        text += &if whom == PLAYER { "That is you.".to_string() } else if knows(her) || knows(by) {
            match from { Some(n) => format!("That is {}, from {}.", q.given, n.replacen("The ", "the ", 1)), None => format!("That is {}.", q.given) }
        } else { format!("{}. Nobody I know.", capital(&say::art(q.stranger(&self.soc.clock)))) };
        let does = self.doing(whom);
        if !does.is_empty() { text += &format!(" {them} is {does}.") }
        // ---- and when one ought to leave it
        let sees = |i: Id, who: Id| self.get(i).is_some_and(|a| a.seen.iter().any(|s| s.id == who && s.sure > 0.6 && s.t < 1.5));
        let watch = self.live.iter().flatten().any(|a| a.id != whom && a.id != by && self.soc.p(a.id).role.law() && (sees(a.id, by) || sees(a.id, whom) && self.shade(whom).is_some_and(|s| (s.pos - a.pos).length() < 25.0)));
        if watch { text += " And there is one of the watch. I should leave it." } else if sees(whom, by) { text += &format!(" {them} has seen the glass.") }
        let at = self.where_is_it(no).map_or(self.you.pos, |q| q.0);
        self.is_heard(her, by, at, text, 0.45);
    }

    /// It has been pulled, and her hand has not closed.
    pub fn she_refuses(&mut self, b: &Before, by: Id) {
        let Would::No(why) = b.would else { return };
        let now = self.time;
        let e = self.unsaid.eyes.entry(b.no).or_default();
        let (named, word) = (e.named, e.word);
        if why != Why::Named {
            e.refused = (b.whom, now);
            e.balked = (by, if e.balked.0 == by && now - e.balked.2 < NO_USE { e.balked.1.saturating_add(1) } else { 1 }, now);
        }
        let at = if by == PLAYER { self.you.pos } else { self.get(by).map_or(self.you.pos, |a| a.pos) };
        self.events.push(Event::Sound { name: "servo", at: at + Vec3::Y * 1.3, loud: 0.5 });
        let Some(her) = self.soc.soul_of(b.no).filter(|_| why != Why::Dark) else {
            if by == PLAYER { self.toast(Tone::Warn, "The hand does not close. There is nobody awake in it.") }
            return;
        };
        if why == Why::Named {
            // (whoever is in too much of a hurry is told all the same)
            if named.0 != b.whom || now - named.1 >= NAMED { self.says_who_that_is(b.no, by, b.whom, b.far) }
            return;
        }
        if now - word < 2.4 { return }
        if let Some(e) = self.unsaid.eyes.get_mut(&b.no) { e.word = now }
        let c = self.soc.p(her).droid.as_deref().map_or(0, |d| d.class() as usize);
        let long = self.soc.page(b.no).is_some_and(|w| w.kind == "longeye");
        let v: &[&str] = match why { Why::Child if long => &SHUT, Why::Child => &CHILD[c], Why::Fond => &FOND[c], _ => &BORN[c] };
        let name = if b.whom == PLAYER { "you".to_string() } else if b.whom != 0 { self.soc.p(b.whom).given.clone() } else { String::new() };
        let text = self.one_of_these(b.no, v).replace("{name}", &name);
        self.is_heard(her, by, at, text, 0.6);
        if why == Why::Child {
            let m = &mut self.soc.p_mut(her).mood;
            m.fear = (m.fear + 0.10).min(1.0);
        }
        // (and they have something to say to that)
        if by > PLAYER && whereis::chance(self.soc.seed, b.no, self.soc.clock.t, 0x3A7) < 0.6 {
            let text = WHAT_NOW[(whereis::chance(self.soc.seed, b.no, self.soc.clock.t, 0x3A8) * WHAT_NOW.len() as f32) as usize % WHAT_NOW.len()].to_string();
            self.unsaid.says.push((now + 1.5, by, b.whom, text, 0.8));
        }
    }
    /// Has she told that one no so often that there is no use in it for a while?
    pub(in crate::life) fn she_will_not_for(&self, no: u32, by: Id) -> bool {
        no != 0 && self.unsaid.eyes.get(&no).is_some_and(|e| e.balked.0 == by && e.balked.1 >= 2 && self.time - e.balked.2 < NO_USE)
    }

    /// It has gone off. She remembers at whom; and that she had said no, if she had.
    pub fn it_has_gone_off(&mut self, b: &Before, by: Id) {
        self.soc.is_used(b.no, by);
        let Some(her) = self.soc.soul_of(b.no) else { return };
        let now = self.time;
        let e = self.unsaid.eyes.entry(b.no).or_default();
        let had_said_no = e.refused.0 == b.whom && b.whom != 0 && now - e.refused.1 <= 5.0;
        (e.refused.1, e.balked.1) = (-1e6, 0);
        let quiet = now - e.word > 2.4;
        let post = b.whom == 0 && self.soc.page(b.no).is_some_and(|w| w.kind == "longeye");
        let v: &[&str] = if b.herself { &HERSELF } else if had_said_no { &TWICE } else if post && quiet && whereis::chance(self.soc.seed, b.no, self.soc.clock.t, 0x905) < 0.4 { &POST } else { return };
        if let Some(e) = self.unsaid.eyes.get_mut(&b.no) { e.word = now }
        let text = self.one_of_these(b.no, v).to_string();
        if b.herself || had_said_no {
            let t = self.soc.clock.t;
            let p = self.soc.p_mut(her);
            p.mood.fear = (p.mood.fear + 0.08).min(1.0);
            p.mood.add("sadness", 0.25);
            if had_said_no {
                let tie = p.tie_mut(by, t);
                (tie.like, tie.trust) = ((tie.like - 0.05).max(-1.0), (tie.trust - 0.08).max(-1.0));
            }
        }
        self.unsaid.says.push((now + 0.9, her, by, text, 0.55));
    }

    /// Something out of it has met somebody. She has seen it as nobody else has, and will say so, if the watch asks her; and she does not forget who it was.
    pub(in crate::life) fn she_has_hit(&mut self, no: u32, by: Id, whom: Id, killed: bool) {
        if whom == 0 || is_beast(whom) || by == 0 { return }
        let Some(her) = self.soc.soul_of(no).filter(|i| *i != whom && self.soc.p(*i).wakeful()) else { return };
        let now = self.soc.clock.t;
        let act = if killed { Deed::Killed } else { Deed::Shot };
        let place = self.soc.p(whom).town;
        self.soc.p_mut(her).remember(Memory { when: now, act, by, to: whom, place, feel: if killed { -0.9 } else { -0.5 }, sure: 1.0, from: 0, note: String::new() });
        let given = self.soc.p(whom).given.clone();
        self.soc.p_mut(her).note(now, format!("It went through my own arm, and into {given}. {}", if killed { "They did not get up." } else { "I saw where." }), if killed { 0.9 } else { 0.6 }, vec![by, whom]);
        let e = self.unsaid.eyes.entry(no).or_default();
        if self.time - e.word < 4.0 || whereis::chance(self.soc.seed, no, now, 0x3E7) > 0.45 { return }
        e.word = self.time;
        let text = self.one_of_these(no, &MET).to_string();
        self.unsaid.says.push((self.time + 1.6, her, by, text, 0.45));
    }
    /// One of those, by her own dice, and not the same twice running.
    fn one_of_these<'t>(&self, no: u32, v: &'t [&'t str]) -> &'t str {
        let k = (whereis::chance(self.soc.seed, no, self.soc.clock.t, 0x0AE) * v.len() as f32) as usize % v.len();
        let her = self.soc.soul_of(no).unwrap_or(0);
        let start = |s: &str| s.split('{').next().unwrap_or("").to_string();
        let said = |s: &str| { let a = start(s); self.soc.p(her).words.iter().rev().take(3).any(|w| w.text == s || a.len() > 6 && w.text.starts_with(&a)) };
        (0..v.len()).map(|i| v[(k + i) % v.len()]).find(|s| !said(s)).unwrap_or(v[k])
    }
}
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

// ------------------------------------------------------------------ what it looks like

/// Whoever shows weapons asks for one by itself, on a thread of their own, and knows nothing of pages. So what there is to be drawn of each lies here under its number, and the last few of them as they came out.
static TO_BE_SEEN: RwLock<BTreeMap<u32, Arc<Drawn>>> = RwLock::new(BTreeMap::new());
static MADE: Mutex<Vec<(u64, Arc<Model>)>> = Mutex::new(vec![]);
const MOST: usize = 48;

/// From now on whoever makes weapons asks here what one looks like that is somebody's arm.
pub(super) fn gunsmiths_know() {
    bloom_arms::of::is_drawn_by(as_it_is);
}
/// That one has a page, and this is how it looks by now.
pub(super) fn is_to_be_seen(w: &Wrought) {
    gunsmiths_know();
    let d = w.drawn(crate::droid::wrought::WHOLE);
    let Some(o) = crate::droid::of::of_drawn(&d, w.grade) else { return };
    let sight = w.head.as_ref().map_or(1.0, |h| h.model().can.sight);
    bloom_arms::of::tell(w.no, Of { glass: (glass_of(sight) * 10.0).round() as u8, ..o });
    if w.kind != "backbone" { TO_BE_SEEN.write().insert(w.no, Arc::new(d)); }
}
/// Another world has other numbers.
pub(crate) fn forget() {
    TO_BE_SEEN.write().clear();
}
fn as_it_is(p: &Piece) -> Option<Model> {
    let kind = match p.class { bloom_arms::Class::Whip => return None, bloom_arms::Class::Long => "longeye", _ => "sidearm" };
    // (one without a page goes by the print that is on it)
    let known = if p.wrought == 0 { None } else { TO_BE_SEEN.read().get(&p.wrought).cloned() };
    let d = known.or_else(|| on_the_print(kind, p.seed).map(Arc::new))?;
    let key = d.key();
    if let Some((_, m)) = MADE.lock().iter().find(|m| m.0 == key) { return Some(Model::clone(m)) }
    let m = crate::droid::wrought::weapon::model(&d)?;
    let mut v = MADE.lock();
    if v.len() >= MOST { v.remove(0); }
    v.push((key, Arc::new(m.clone())));
    Some(m)
}

/// How many times nearer things are through somebody's eye, by the sight of that head: from 2.2 to 5, and 3.4 for most.
pub fn glass_of(sight: f32) -> f32 {
    let w = ware("longeye").expect("there is one");
    let (lo, mid, hi) = (w.num("least"), w.main, w.num("most"));
    if sight < 1.0 { lo + (mid - lo) * ((sight - 0.6) / 0.4).clamp(0.0, 1.0) } else { mid + (hi - mid) * ((sight - 1.0) / 1.4).clamp(0.0, 1.0) }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever she says when she will not is short, ends like a sentence, and is said by one class only.
    #[test]
    fn nobody_refuses_in_the_words_of_somebody_else() {
        let mut seen = std::collections::HashSet::new();
        let v = BORN.iter().flatten().chain(CHILD.iter().flatten()).chain(FOND.iter().flatten()).chain(&SHUT).chain(&TWICE).chain(&HERSELF).chain(&MET).chain(&POST).chain(&WHAT_NOW);
        for l in v {
            assert!(l.chars().count() < 110 && l.ends_with(['.', '!', '?']) && !l.to_lowercase().contains("machine"), "{l:?}");
            assert!(seen.insert(*l), "said twice: {l:?}");
            assert_eq!(l.contains('{'), l.contains("{name}"), "{l:?}");
        }
        assert!(FOND.iter().flatten().any(|l| l.contains("{name}")));
    }
    #[test]
    fn what_she_sees_is_two_to_five_times_nearer() {
        assert!((glass_of(1.0) - 3.4).abs() < 1e-4 && glass_of(0.0) >= 2.2 - 1e-4 && glass_of(9.0) <= 5.0 + 1e-4);
        assert!(glass_of(0.8) < glass_of(1.0) && glass_of(1.0) < glass_of(1.3));
    }
}
