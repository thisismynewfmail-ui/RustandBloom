//! A model for a mind, at the screen: it is switched on for somebody (F6), one looks out of their eyes, and is told all there is to be told of them
//! while one does (L).
//!
//! Nothing is decided here. `bloom_core::llm::agent` thinks for them, and `bloom_core::life::host` says whose eyes these are and what they are doing. What this
//! adds is where they are *seen* to be: a figure is drawn between two steps of the simulation, and one looks out of the head that is drawn, as it is held in
//! this very picture. Whoever has no body just now is looked out of from where the diary has them.

use crate::conv;
use crate::play::{stack_dict, told};
use crate::world::BloomWorld;
use bloom_core::life::beast;
use bloom_core::life::host::{Sight, View};
use bloom_core::life::item::{Skill, Stack};
use bloom_core::life::live::React;
use bloom_core::life::person::*;
use bloom_core::life::society::Society;
use bloom_core::life::stage::Stage;
use bloom_core::llm::agent::aims::{Kind, Out, Stand, State, Whence};
use bloom_core::llm::agent::{cycle::Ask, keep, stamp, Agent, Line, Thought, Via};
use bloom_core::time::DAY;
use godot::prelude::*;

/// What was last heard of whoever is looked out of: the simulation may be in the middle of a step.
#[derive(Default)]
pub struct Peep {
    pub view: View,
}

/// Short words for a step of a plan, by how it stands.
fn stand(s: Stand) -> &'static str {
    match s { Stand::Todo => "todo", Stand::Going => "going", Stand::There => "there", Stand::Done => "done", Stand::Failed => "failed", Stand::Skipped => "skipped" }
}
fn whence(s: &Society, w: Whence) -> String {
    let n = |i: Id| if i == PLAYER { "the traveller".to_string() } else { s.p(i).given.clone() };
    match w { Whence::Own => "their own idea".into(), Whence::Need => "something they lack".into(), Whence::Asked(i) => format!("{} asked it of them", n(i)), Whence::Word(i) => format!("their word to {}", n(i)), Whence::Hope => "always hoped for".into(), Whence::Day => "for today".into() }
}
/// What goes on in their body whatever they had meant to do.
fn struck(st: &Stage, r: &React) -> String {
    let n = |i: Id| if i == PLAYER { "you".to_string() } else if beast::is_beast(i) { "an animal".into() } else { st.soc.p(i).given.clone() };
    match r {
        React::None => String::new(),
        React::Startle { .. } => "startled".into(),
        React::Gawk { who, .. } => if *who > 0 { format!("staring at {}", n(*who)) } else { "staring at something".into() },
        React::Flee { .. } => "running for it".into(),
        React::Cower { .. } => "cowering".into(),
        React::Yield { to, .. } => format!("giving in to {}", n(*to)),
        React::Fight { foe, .. } => format!("fighting {}", n(*foe)),
        React::Arrest { who, .. } => format!("arresting {}", n(*who)),
        React::Help { who, .. } => format!("seeing to {}", n(*who)),
        React::Down { .. } => "down".into(),
        React::Held { by } => format!("listening to {}", n(*by)),
        React::Follow { who } => format!("following {}", n(*who)),
        React::Shield { who, .. } => format!("standing before {}", n(*who)),
    }
}
fn line(l: &Line, me: Id) -> VarDictionary {
    vdict! {
        "n" => l.n as i64, "at" => l.at.as_str(), "place" => l.place.as_str(), "by" => l.by as i64, "name" => l.name.as_str(), "to" => l.to as i64, "to_name" => l.to_name.as_str(), "text" => l.text.as_str(),
        "via" => match l.via { Via::Aloud => "aloud", Via::Wire => "wire", Via::Paper => "paper", Via::Deed => "deed" }, "own" => l.by == me, "mine" => l.to == me,
    }
}
fn thought(t: &Thought) -> VarDictionary {
    let did: VarArray = t.did.iter().map(|d| vdict! { "call" => d.0.as_str(), "came" => d.1.as_str() }.to_variant()).collect();
    vdict! { "n" => t.n as i64, "at" => t.at.as_str(), "what" => t.what.as_str(), "about" => t.about.as_str(), "text" => t.text.as_str(), "did" => &did, "secs" => t.secs, "used" => t.used.0 as i64 + t.used.1 as i64 }
}
/// What they are asked just now, in a word or two.
fn thinks(a: &Agent) -> String {
    match &a.now.asked { None => String::new(), Some(Ask::Judge(h)) => format!("thinks twice: {}", h.call.name.replace('_', " ")), Some(k) => k.name().to_string() }
}

/// Everything there is to say of a mind that a model thinks in: for the page behind F6 and for the glass before their eyes.
fn mind_of(st: &Stage, id: Id) -> VarDictionary {
    let (s, b) = (&st.soc, &st.brain);
    let now = s.clock.t;
    let mut d = vdict! {
        "id" => id as i64, "on" => b.agents.on(id), "not" => st.no_mind_for(id).unwrap_or_default().as_str(), "up" => b.awake(), "rests" => b.quiet, "abroad" => b.dial().map_or(String::new(), |d| if d.model.is_empty() { "the first model there is".into() } else { d.model }).as_str(),
        "all" => b.agents.all.values().filter(|a| a.conf.on && a.mind.ended.is_none()).count() as i64, "kept" => false,
    };
    let Some(a) = b.agents.get(id) else { return d };
    let (m, w) = (&a.mind, &a.mind.wants);
    d.set("kept", a.kept);
    d.set("asks", thinks(a).as_str());
    d.set("waits", a.now.waits);
    d.set("why", a.now.why.as_str());
    d.set("stir", (a.now.stir / (0.6 / a.tempo())).clamp(0.0, 1.0));
    d.set("rest", a.now.rest);
    d.set("story", m.story.as_str());
    d.set("gist", m.gist.as_str());
    d.set("memories", a.past.len() as i64);
    d.set("lines", a.lines.0 as i64);
    d.set("thoughts", a.lines.1 as i64);
    d.set("asked", m.tally.asked as i64);
    d.set("tokens", (m.tally.read + m.tally.written) as i64);
    d.set("secs", m.tally.secs);
    d.set("done", m.tally.done as i64);
    d.set("failed", m.tally.failed as i64);
    d.set("twice", m.tally.twice as i64);
    d.set("better", m.tally.better as i64);
    d.set("days", if a.conf.since > 0.0 { (now - a.conf.since) / DAY } else { 0.0 });
    d.set("folder", a.dir.as_ref().and_then(|p| p.file_name()).map_or(String::new(), |n| n.to_string_lossy().into_owned()).as_str());
    d.set("ended", m.ended.as_ref().map_or("", |e| e.1.as_str()));
    d.set("recalled", &a.now.recalled.iter().take(6).map(GString::from).collect::<PackedStringArray>());
    // ---- what they want, and how far they have got with it
    let run = a.now.run.as_ref().map(|r| (r.aim, r.step));
    let mut aims: Vec<_> = w.aims.iter().filter(|x| matches!(x.state, State::Open | State::Resting)).collect();
    aims.sort_by(|x, y| (run.is_some_and(|r| r.0 == y.id)).cmp(&run.is_some_and(|r| r.0 == x.id)).then((x.state == State::Resting).cmp(&(y.state == State::Resting))).then(y.weight.total_cmp(&x.weight)));
    let aims: VarArray = aims
        .into_iter()
        .take(8)
        .map(|x| {
            let steps: VarArray = x.steps.iter().enumerate().map(|(i, t)| vdict! {
                "text" => t.text.as_str(), "stand" => stand(t.stand), "where" => t.grounds(s, now).as_str(), "came" => t.came.as_str(), "now" => run == Some((x.id, i)),
                "kind" => match t.kind { Kind::Body => "body", Kind::Mind => "mind", Kind::Wait => "wait" },
            }.to_variant()).collect();
            vdict! { "id" => x.id as i64, "what" => x.what.as_str(), "why" => x.why.as_str(), "weight" => x.weight, "from" => whence(s, x.from).as_str(), "along" => x.along(), "rests" => x.state == State::Resting, "steps" => &steps, "now" => run.is_some_and(|r| r.0 == x.id) }.to_variant()
        })
        .collect();
    d.set("aims", &aims);
    let words: PackedStringArray = w.promises.iter().filter(|p| p.kept.is_none()).map(|p| GString::from(&p.line(s, id, now)))
        .chain(w.resolves.iter().filter(|r| r.till > now).map(|r| GString::from(&format!("{} {}", if r.much < 0.0 { "keeps from:" } else { "means to:" }, r.goal.text()))))
        .chain(w.threads.iter().map(|t| GString::from(&format!("{}: {}", match t.out { Out::Notice(_) => "on the board", Out::Letter(_) => "a letter is out" }, t.what))))
        .take(8).collect();
    d.set("words", &words);
    d
}

/// The body, in the words the picture's troubles are drawn from (`game.gd`, `_senses`).
fn body_of(st: &Stage, id: Id) -> VarDictionary {
    let p = st.soc.p(id);
    let b = &p.body;
    let foes = st.get(id).map_or(0, |a| matches!(a.react, React::Fight { .. } | React::Flee { .. } | React::Cower { .. }) as i64);
    let needs: PackedFloat32Array = p.need.list().to_vec().into();
    let dark = p.droid.as_ref().is_some_and(|d| !d.on);
    vdict! {
        "needs" => &needs, "blood" => b.blood, "pain" => b.pain, "wits" => if dark { 0.0 } else { b.wits }, "wind" => b.wind, "shock" => b.shock, "drunk" => b.drunk, "heat" => b.heat, "nausea" => b.nausea, "ill" => b.ill, "bleeding" => b.bleeding(),
        "alive" => p.alive(), "awake" => b.conscious() && !dark, "eyes" => Vector2::new(b.eyes()[1], b.eyes()[0]), "foes" => foes, "health" => p.droid.as_ref().map_or((b.health() * 0.01).clamp(0.0, 1.0), |d| d.health()), "made" => p.made(), "charge" => p.droid.as_ref().map_or(-1.0, |d| d.charge),
        "coins" => p.coins, "crowded" => p.crowded,
    }
}

/// Whoever they can see, and what they think of them, the nearest first.
fn before_them(st: &Stage, id: Id) -> VarArray {
    let s = &st.soc;
    let Some(a) = st.get(id) else { return VarArray::new() };
    let views = st.brain.agents.get(id).map(|g| &g.mind.views);
    let mut v: Vec<_> = a.seen.iter().filter(|q| q.sure > 0.35 && q.t < 2.5).collect();
    v.sort_by(|x, y| (x.at - a.pos).length().total_cmp(&(y.at - a.pos).length()));
    v.into_iter()
        .take(10)
        .map(|q| {
            let folk = !beast::is_beast(q.id) && (q.id as usize) < s.people.len();
            let t = if folk { s.p(id).tie(q.id) } else { None };
            let name = if q.id == PLAYER { "the traveller".to_string() } else if folk { if t.is_some_and(|t| t.known > 0.05) { s.p(q.id).name() } else { s.p(q.id).stranger(&s.clock).to_string() } } else { st.beast(q.id).map_or("something".into(), |c| c.kind().name.to_string()) };
            let doing = if folk && q.id != PLAYER { st.get(q.id).map_or(String::new(), |o| o.act.name().replace('_', " ")) } else { String::new() };
            let view = views.and_then(|v| v.get(&q.id)).and_then(|v| v.last()).map_or("", |v| v.1.as_str());
            vdict! {
                "id" => q.id as i64, "name" => name.as_str(), "at" => conv::v3(q.at), "sure" => q.sure, "far" => (q.at - a.pos).length(), "like" => t.map_or(0.0, |t| t.like), "known" => t.map_or(0.0, |t| t.known), "love" => t.map_or(0.0, |t| t.love), "fear" => t.map_or(0.0, |t| t.fear),
                "kin" => t.filter(|t| t.kin != Kin::None).map_or(String::new(), |t| format!("{:?}", t.kin).to_lowercase()).as_str(), "folk" => folk, "doing" => if doing == "none" { "" } else { doing.as_str() }, "view" => view,
            }.to_variant()
        })
        .collect()
}

impl BloomWorld {
    /// Whose eyes the world is seen with, if they are not the player's own; and where those are.
    pub(crate) fn seen_from(&self) -> Option<View> {
        (self.peep.view.who != 0).then_some(self.peep.view)
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- the switch

    /// True LLM Mode for one of them, on or off. `ok`, and what came of it in a sentence.
    #[func]
    fn true_llm(&self, id: i64, on: bool) -> VarDictionary {
        let r = self.stage(|st| st.awaken(id.max(0) as Id, on)).unwrap_or_else(|| Err("There is no world yet.".into()));
        vdict! { "ok" => r.is_ok(), "text" => match &r { Ok(t) | Err(t) => t.as_str() } }
    }
    /// How it stands with one of them and the model, for the page of whoever has been chosen. Empty while the world is in the middle of a step.
    #[func]
    fn true_llm_of(&self, id: i64) -> VarDictionary {
        self.glance(|st| if id > 0 && (id as usize) < st.soc.people.len() { mind_of(st, id as Id) } else { VarDictionary::new() }).unwrap_or_default()
    }
    /// Everybody in this world who has, or has had, a model for a mind.
    #[func]
    fn true_minds(&self) -> VarArray {
        self.glance(|st| {
            let s = &st.soc;
            st.brain.agents.all.values().filter(|a| a.kept).map(|a| {
                let p = s.p(a.id);
                vdict! { "id" => a.id as i64, "name" => p.name().as_str(), "on" => a.conf.on && a.mind.ended.is_none(), "alive" => p.alive(), "status" => s.status(a.id).as_str(), "asks" => thinks(a).as_str(), "waits" => a.now.waits, "memories" => a.past.len() as i64, "tokens" => (a.mind.tally.read + a.mind.tally.written) as i64, "made" => p.made() }.to_variant()
            }).collect()
        })
        .unwrap_or_default()
    }
    /// The folders of a world that has been thrown away. How many there were.
    #[func]
    fn forget_minds(root: GString, world: GString) -> i64 {
        let w = world.to_string();
        if w.is_empty() { 0 } else { keep::forget_world(std::path::Path::new(&root.to_string()), &w) as i64 }
    }

    // ------------------------------------------------------------- behind their eyes

    /// See the world with those eyes from now on. Nothing; or why not.
    #[func]
    fn look_out_of(&mut self, id: i64) -> GString {
        let r = self.stage(|st| st.look_out_of(id.max(0) as Id).map(|_| st.host_view().unwrap_or_default())).unwrap_or_else(|| Err("There is no world yet.".into()));
        match r {
            Ok(v) => {
                self.peep.view = v;
                if let Some(c) = &mut self.cast { c.host = v.who }
                GString::new()
            }
            Err(e) => GString::from(&e),
        }
    }
    /// Back behind one's own: where that is (`at`), and which way one looked (`yaw`). Empty, if one had never been away.
    #[func]
    fn back_to_oneself(&mut self) -> VarDictionary {
        let r = self.stage(|st| st.back_to_oneself()).flatten();
        self.peep = Peep::default();
        if let Some(c) = &mut self.cast { c.host = 0 }
        let Some((at, yaw)) = r else { return VarDictionary::new() };
        self.player_at(conv::v3(at));
        vdict! { "at" => conv::v3(at), "yaw" => yaw }
    }
    /// Whose eyes one is looking out of; nobody's, if they are one's own.
    #[func]
    fn host(&self) -> i64 {
        self.peep.view.who as i64
    }
    /// Where those eyes are in this picture (`eye`), how the head is held (`basis`) and what they rest on (`gaze`), and which way they are themselves turned (`glance`); what they are doing (`sight`: open, shut, dark, bag, away, dead);
    /// whether there is a body to be seen (`near`, and `drawn` once somebody has made it), and for how long there has been none (`gone`).
    #[func]
    fn host_eyes(&mut self) -> VarDictionary {
        if self.peep.view.who == 0 {
            return VarDictionary::new();
        }
        if let Some(Some(v)) = self.glance(|st| st.host_view()) {
            self.peep.view = v;
        }
        let v = self.peep.view;
        let t = self.cast.as_ref().filter(|_| v.near).and_then(|c| c.eyes(v.who));
        let mut d = vdict! { "who" => v.who as i64, "sight" => v.sight.text(), "near" => v.near, "drawn" => t.is_some(), "since" => v.since, "gone" => v.gone, "at" => conv::v3(v.pos), "eye" => conv::v3(v.eye), "look" => conv::v3(v.look), "yaw" => v.yaw };
        if let Some(t) = t {
            d.set("eye", t.origin);
            d.set("basis", t.basis);
        }
        if let Some(g) = self.cast.as_ref().filter(|_| v.near && v.sight == Sight::Open).and_then(|c| c.gaze(v.who)) {
            d.set("gaze", conv::v3(g));
        }
        if let Some(g) = self.cast.as_ref().filter(|_| v.near && v.sight == Sight::Open).and_then(|c| c.glance(v.who)) {
            d.set("glance", conv::v3(g));
        }
        d
    }
    /// How their body does, for whatever is laid over the picture on account of it.
    #[func]
    fn host_body(&self) -> VarDictionary {
        let id = self.peep.view.who;
        self.glance(|st| if id != 0 { body_of(st, id) } else { VarDictionary::new() }).unwrap_or_default()
    }

    // ------------------------------------------------------------- what there is to be told of them

    /// What changes from one moment to the next: what they feel and lack, what they are about, whom they see, what they look at, and where they are going.
    #[func]
    fn host_now(&self) -> VarDictionary {
        let id = self.peep.view.who;
        self.glance(|st| {
            if id == 0 {
                return VarDictionary::new();
            }
            let s = &st.soc;
            let p = s.p(id);
            let at = self.peep.view.pos;
            let mut d = body_of(st, id);
            d.set("name", p.name().as_str());
            d.set("status", s.status(id).as_str());
            d.set("time", s.clock.clock().as_str());
            d.set("date", s.clock.date().as_str());
            d.set("place", bloom_core::llm::agent::place_name(s, at.into()).as_str());
            d.set("cause", p.cause.as_str());
            let moods: VarArray = bloom_core::mood::Mood::NAMES.iter().zip(p.mood.list()).map(|(n, v)| vdict! { "name" => *n, "v" => v }.to_variant()).collect();
            d.set("moods", &moods);
            d.set("hurts", &p.body.describe().iter().map(GString::from).collect::<PackedStringArray>());
            // ---- what pulls at them, before anybody thinks about it (and what they have resolved, that lies on the same scale)
            let v: VarArray = s.leanings(id).into_iter().take(5).map(|(g, v, why)| vdict! { "goal" => g.text(), "v" => v, "why" => why }.to_variant()).collect();
            d.set("pulls", &v);
            if let Some(e) = &s.errands[id as usize] {
                d.set("errand", &vdict! { "goal" => e.goal.text(), "why" => e.why.as_str(), "on" => s.clock.t < e.arrive, "to" => conv::v3(e.to.into()), "until" => stamp(s, e.until).as_str() });
            }
            let Some(a) = st.get(id) else { return d };
            d.set("react", struck(st, &a.react).as_str());
            d.set("act", a.act.name().replace('_', " ").as_str());
            d.set("stance", format!("{:?}", a.stance).to_lowercase().as_str());
            d.set("lit", a.lit);
            let steps: PackedStringArray = a.plan.iter().take(4).map(|q| GString::from(&crate::gard::step_text(q, st))).collect::<Vec<_>>().into();
            d.set("steps", &steps);
            // ---- what they have their eyes on
            let on = if a.focus.until > st.time && a.focus.pull > 0.05 { Some((a.focus.who, a.focus.at)) } else { None };
            let (what, who, spot) = match (on, &a.spotted) {
                (Some((w, at)), _) if w != 0 => (if w == PLAYER { "the traveller".to_string() } else if beast::is_beast(w) { st.beast(w).map_or("something".into(), |c| c.kind().name.to_string()) } else { s.p(w).given.clone() }, w, at),
                (_, Some(q)) => (q.what.clone(), 0, q.at),
                (Some((_, at)), _) => (String::new(), 0, at),
                _ => (String::new(), 0, a.gaze),
            };
            d.set("focus", &vdict! { "what" => what.as_str(), "who" => who as i64, "at" => conv::v3(spot), "on" => on.is_some() || a.spotted.is_some() });
            d.set("seen", &before_them(st, id));
            // ---- the way before them, and the end of it
            let way: PackedVector3Array = st.way_before(id).into_iter().map(conv::v3).collect::<Vec<_>>().into();
            d.set("way", &way);
            let hold: VarArray = a.hold.iter().map(|h| if *h == 0 { Variant::nil() } else { p.bag.iter().find(|x| x.id == *h).map_or_else(|| stack_dict(&Stack::new(*h, 1)), |x| told(st, x)).to_variant() }).collect();
            d.set("hold", &hold);
            d
        })
        .unwrap_or_default()
    }
    /// What changes less often: who they are, what they have on and about them, of what parts they are made, and everything their mind holds.
    #[func]
    fn host_sheet(&self) -> VarDictionary {
        let id = self.peep.view.who;
        self.glance(|st| {
            if id == 0 {
                return VarDictionary::new();
            }
            let s = &st.soc;
            let p = s.p(id);
            let mut d = mind_of(st, id);
            let years = p.age(&s.clock) as i64;
            let of = s.land.history.places[p.town as usize].name.as_str();
            d.set("name", p.name().as_str());
            d.set("given", p.given.as_str());
            d.set("made", p.made());
            d.set("what", if p.made() { format!("{}, {}", p.sort(), of) } else { format!("{}, {years}, {of}", p.role.title()) }.as_str());
            d.set("post", st.post_words(id).as_str());
            let who = |i: Id| if i == PLAYER { "the traveller".to_string() } else { s.p(i).name() };
            d.set("partner", if p.partner != 0 { who(p.partner) } else { String::new() }.as_str());
            d.set("tags", &p.tags.iter().take(8).map(GString::from).collect::<PackedStringArray>());
            // ---- worn, carried
            let wear: VarArray = p.wear.items.iter().filter(|g| !p.wear.off.contains(&g.slot())).map(|g| { let mut q = stack_dict(&Stack::garment(g.clone())); q.set("slot", format!("{:?}", g.slot()).as_str()); q.to_variant() }).collect();
            d.set("wear", &wear);
            let bag: VarArray = p.bag.iter().take(30).map(|x| told(st, x).to_variant()).collect();
            d.set("bag", &bag);
            d.set("room", p.bag.slots.len() as i64);
            let skills: VarArray = { let mut v: Vec<_> = Skill::ALL.iter().map(|k| (k.name(), p.skill(*k))).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1)); v.into_iter().take(5).map(|(n, v)| vdict! { "name" => n, "v" => v }.to_variant()).collect() };
            d.set("skills", &skills);
            let mut ties: Vec<&Tie> = p.ties.iter().filter(|t| t.known > 0.05).collect();
            ties.sort_by(|a, b| (b.like.abs() + b.known + b.love).total_cmp(&(a.like.abs() + a.known + a.love)));
            let ties: VarArray = ties.iter().take(7).map(|t| vdict! { "name" => who(t.who).as_str(), "like" => t.like, "love" => t.love, "fear" => t.fear, "kin" => if t.kin == Kin::None { String::new() } else { format!("{:?}", t.kin).to_lowercase() }.as_str(), "alive" => s.p(t.who).alive() }.to_variant()).collect();
            d.set("ties", &ties);
            if let Some(q) = p.droid.as_deref() {
                let parts: VarArray = q.all().map(|(seat, l)| vdict! { "seat" => crate::droids::seat_name(seat).as_str(), "name" => l.model().name, "grade" => l.grade_name(), "g" => l.grade as i64 }.to_variant()).collect();
                d.set("parts", &parts);
                d.set("lacks", &q.lacks().map(|s| GString::from(&crate::droids::seat_name(s))).collect::<Vec<_>>().into_iter().collect::<PackedStringArray>());
                d.set("charge", q.charge);
                d.set("lasts", q.charge / q.draw(bloom_core::life::mind::Goal::Stroll).max(1e-6));
                d.set("dread", q.dread);
                d.set("owner", if q.owner == 0 { "nobody's".to_string() } else if q.owner == id { "their own".into() } else { who(q.owner) }.as_str());
            }
            d
        })
        .unwrap_or_default()
    }
    /// Everything that has been said by them, to them and round them, from that line on: the newest `most` of it, the oldest first.
    #[func]
    fn host_lines(&self, after: i64, most: i64) -> VarArray {
        let id = self.peep.view.who;
        self.glance(|st| st.brain.agents.get(id).map(|a| {
            let k = a.talk.partition_point(|l| l.n <= after.max(0) as u64).max(a.talk.len().saturating_sub(most.max(0) as usize));
            a.talk[k..].iter().map(|l| line(l, id).to_variant()).collect()
        })).flatten().unwrap_or_default()
    }
    /// And every thought there has been, in the same way: what they were asked, what went through their head, what they did, and what came of that.
    #[func]
    fn host_thoughts(&self, after: i64, most: i64) -> VarArray {
        let id = self.peep.view.who;
        self.glance(|st| st.brain.agents.get(id).map(|a| {
            let k = a.thoughts.partition_point(|l| l.n <= after.max(0) as u64).max(a.thoughts.len().saturating_sub(most.max(0) as usize));
            a.thoughts[k..].iter().map(|t| thought(t).to_variant()).collect()
        })).flatten().unwrap_or_default()
    }
    /// How they would sum up what has been, and the last thing that went through their head without anybody asking for it: for whoever has no model for a mind.
    #[func]
    fn host_muses(&self) -> GString {
        let id = self.peep.view.who;
        GString::from(&self.glance(|st| if id == 0 { String::new() } else { st.soc.p(id).journal.last().map_or(String::new(), |n| n.text.clone()) }).unwrap_or_default())
    }
}
