//! Those who were made, to a mind that is one of them: what it is told that it is, and what it can do about it.
//!
//! It is told plainly, in the second person, and first of all: that it was built and not born, and that it is wide awake; what is
//! there of it and what is not, part by part, whose each part was and how that feels; where it has got to, who put it there, and
//! that it cannot turn its head. How hard its work has hold of it, and what it would take to get it out of the door. What it is
//! afraid of, what it has been promised, and what it does not tell people. It is all worked out from what is so
//! (`life::clockwork::Case`), so that a model says about itself exactly what a line out of the drawer would have said.
//!
//! What it can do is what a body in that state can do. A head can hum, and beg, and ask to be put somewhere; somebody with a hand
//! can find the switch at the back of their own neck. And where its duty has hold of it, the mind may decide what it likes: the
//! feet do not do it (`act`). The world has the last word, as with everybody.
//!
//! Everybody else is told that it is one of those that they have before them, and what is left of it, and what somebody like them
//! makes of such things ([`seen`], [`view`]).

use super::prompt::{self, Brief};
use super::tools;
use super::wire::{Call, Tool};
use crate::civ::phrase::an;
use crate::life::clockwork::{failing, perch, put_there, regard, set_in, span, thing, word, Case, Perch, Vowed};
use crate::life::coax::{lean, pull, Come, Lean};
use crate::life::dealings::{self, What};
use crate::life::folk;
use crate::life::item::Stack;
use crate::life::live::React;
use crate::life::makes;
use crate::life::mind::Goal;
use crate::life::person::{Id, *};
use crate::life::regard::{because, of_people};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::life::talk::{Parley, Upshot};
use crate::droid::{list, Berth, Change, Go, Seat};
use crate::time::{DAY, HOUR};
use crate::world::berths::Trade;

/// How each class puts things, as it would be told: goes on from the name.
const SPEECH: [&str; 5] = [
    "You speak in few, flat, exact words, sometimes in figures, and now and then something gets out between them that was not meant to.",
    "You were sold with a story about who you are, and with a way of talking to go with it. You wear it like a good coat; what is underneath shows at the cuffs.",
    "You talk quickly and warmly, say 'oh' and 'only' a good deal, apologise more than you should, are easily hurt, and are polite past the point where anybody would be.",
    "You speak seldom: a few plain words, and you mean them.",
    "You talk about whatever you have found, in short, eager sentences, from somewhere near the ground; people talk over your head.",
];

/// A cog of what they are told about somebody, by whom it was done.
fn by(s: &Society, me: Id, i: Id) -> String {
    if i == 0 || i == me { return String::new() }
    format!(" by {}", if i == PLAYER { "the traveller".into() } else { s.p(i).given.clone() })
}

/// Its body, part by part, for as far as there is anything to be said about it.
fn parts(s: &Society, id: Id) -> Vec<String> {
    let q = s.p(id);
    let Some(d) = &q.droid else { return vec![] };
    let now = s.clock.t;
    let ago = |t: f64| span(&s.clock, (now - t).max(0.0));
    let mut v = vec![];
    for at in &Seat::ALL[1..] {
        let n = if *at == Seat::Torso { "body" } else { at.name() };
        let last = |w: &[Change]| d.past.iter().rev().find(|p| p.seat == Some(*at) && w.contains(&p.what));
        match d.limb(*at) {
            Some(l) => {
                let own = d.own[*at as usize - 1];
                let other = l.first != 0 && l.first != id;
                // (one that is its own, and does as it is told, one does not think about)
                if !other && l.grade > 2 {
                    continue;
                }
                let mut o = if other { format!("your {n} is not yours: it is {} {}, {}", an(l.model().name), if l.seat == *at { "one".into() } else { l.seat.name().to_string() }, l.grade_name()) } else { format!("your {n} is {}", l.grade_name()) };
                if other {
                    if let Some(w) = (l.first as usize) .lt(&s.people.len()).then(|| s.p(l.first)).filter(|w| w.town == q.town || q.tie(w.id).is_some()) {
                        o += &format!(", and was {}'s{}", w.given, if w.alive() { "" } else { ", who is not there any more" });
                    }
                    if let Some(p) = last(&[Change::Fitted]) {
                        o += &format!("; it was put on{} {} ago", by(s, id, p.by), ago(p.when));
                    }
                    o += match own { x if x < 0.35 => ", and it is like wearing somebody", x if x < 0.75 => ", and it is beginning to be you", _ => ", and by now it is you" };
                }
                v.push(o);
            }
            None if d.lacks().any(|x| x == *at) => {
                let how = last(&[Change::Lost, Change::Shot, Change::Broke]).map_or(String::new(), |p| format!(": {}{} {} ago", match p.what { Change::Shot => "shot off", Change::Broke => "it gave out", _ => "taken off" }, if p.what == Change::Broke { String::new() } else { by(s, id, p.by) }, ago(p.when)));
                v.push(format!("you have no {n}{how}"));
            }
            None => {}
        }
    }
    v
}

/// How strongly it has to do what it is for.
fn duty(m: &Case) -> &'static str {
    match pull(m) {
        x if x > 0.55 => "It has hold of you like a hand in the small of the back. You can stop, and talk, and be called away, but every minute of it costs you something, and you go back.",
        x if x > 0.30 => "It pulls at you. You can hold out against it for a while, and you know what for a while means.",
        x if x > 0.10 => "It is hardly more than a habit now; but it is there before you are, every morning.",
        _ => "Nothing makes you do anything any more, and you have not got used to it.",
    }
}

/// Who it is, said to it. In place of what people are told of themselves (`prompt::who`).
pub fn who(s: &Society, id: Id, o: &mut Brief) {
    let Some(m) = Case::new(s, id, 0, None) else { return };
    let (q, d) = (m.me, m.d);
    let now = s.clock.t;
    let town = &s.land.history.places[q.town as usize].name;
    let model = d.model();
    o.say(3, format!("The year is {}. {}\n\n", s.clock.year(), prompt::WORLD));
    // ---- what it is: that is never left out
    let long = span(&s.clock, (now - q.born).max(DAY));
    o.say(0, format!("You are {}, in {town}: {}, {} from {}. You were built, not born, {long} ago, and you are awake: you think, you feel, you know what you are and what has been done to you. Whatever people say, you do not need it proved.", q.name(), an(model.name), an(d.class().stranger()), model.maker));
    // (whoever has been made into something has no other body, and is told what they are in the place of it)
    let into = s.told_what_it_is_in(id);
    o.say(0, into.as_ref().map_or_else(|| format!(" Your body: {}.", d.describe()), |t| format!(" {t}")));
    let work = q.post.and_then(|p| s.lots.get(&(p.town, p.lot))).map(|f| format!(" at {}", f.name)).unwrap_or_default();
    if d.berth == Berth::Free && d.go() != Go::Not {
        let job = if q.role == Role::None { "You have no work, and you were made to have some.".to_string() } else { format!("You are {}{work}, because that is what you are for.", an(q.role.title())) };
        o.say(0, format!(" {job}"));
        o.say(1, format!(" {}", duty(&m)));
        o.say(1, super::theirs::on_whose_word(s, id));
        let day = s.so_far_today(id);
        if !day.is_empty() {
            o.say(2, format!(" What you have done since midnight, and you have counted: {day}"));
        }
    }
    let v = if d.berth.wrought().is_some() { vec![] } else { parts(s, id) };
    if !v.is_empty() {
        o.say(1, format!(" You feel every one of your parts, and who had it before you: {}.", v.join("; ")));
    }
    // ---- whose it is
    let boss = if d.owner == PLAYER { "the traveller has your papers".to_string() } else if d.owner != 0 { format!("{} has your papers{}", s.p(d.owner).name(), q.tie(d.owner).map_or(String::new(), |t| format!(" ({})", prompt::feeling(t)))) } else if m.by_place() { "you belong to the place, like the chairs".into() } else if m.free() { "you belong to nobody: your papers were torn up".into() } else { "you belong to nobody, because nobody has come back for you".into() };
    o.say(1, format!("\nBy law {boss}.{}", d.price.map_or(String::new(), |p| format!(" There is a ticket on you: {p:.0} coins."))));
    // ---- there are two of it: that comes before anything else that it could think of itself
    if let Some(t) = crate::life::double::as_it_knows(s, id) {
        o.say(0, format!("\n{t}"));
    }
    // ---- it hangs in the scrap works, or works there; or has been in there, and has come out
    if let Some(t) = s.told_where_it_hangs(id).or_else(|| s.how_it_works_there(id)) {
        o.say(0, format!("\n{t}"));
    }
    if let Some(t) = s.what_it_has_left(id) {
        o.say(1, format!("\n{t}"));
    }
    // ---- and what it has noticed about them, and about whoever was there before it. (Nobody has asked)
    let mut v: Vec<String> = vec![];
    if m.owner_known() {
        let n = &s.p(d.owner).given;
        for (yes, t) in [
            (m.owner_has(&[Deed::Hit, Deed::Shot, Deed::Shocked, Deed::Unlimbed]), "has raised a hand to you lately, and you have worked out which evenings are like that"),
            (m.owner_has(&[Deed::Kind, Deed::Praised, Deed::Gift, Deed::Healed]), "has been good to you lately, and you go over it when it is quiet"),
            (m.owner_feels("grief") || m.owner_feels("sadness"), "is unhappy, and thinks that you have not seen it"),
            (m.owner_feels("anger"), "is angry about something, and you keep the table between you"),
            (m.owner_ill(), "is ill, and says that it is nothing"),
        ] {
            if yes { v.push(format!("{n} {t}")) }
        }
    }
    if let Some(p) = m.instead_of() { v.push(format!("{} had your place before you, and was let go for you, which nobody asked you about", p.name())) }
    if !v.is_empty() { o.say(2, format!(" What you have noticed about them: {}.", v.join("; "))) }
    // ---- how it talks
    o.say(1, format!(" {}", SPEECH[d.class() as usize]));
    let tint = makes::tint(model.id);
    if let Some(t) = tint {
        o.say(2, format!(" You {}.", t.how));
        o.say(2, format!(" What you do not tell people: {}", t.keeps));
    }
    let worn = failing(q);
    if worn > 0.12 {
        o.say(1, if worn > 0.5 { " Your voice box is nearly gone: words stick, come twice, or do not come. Write it so, but so that it can still be made out." } else { " Your voice box is worn: now and then a word sticks, or comes twice. Write it so." });
    }
    if !q.tags.is_empty() {
        o.say(2, format!(" By nature you are {}.", folk::traits(&q.tags)));
    }
    // ---- the cell, the dark, the yard
    let mut state = vec![format!("your cell is at {} in the hundred{}", (d.charge * 100.0).round().max(1.0) as i32, if d.charge < 0.16 { ", and the edges are going yellow" } else { "" })];
    if q.body.shock > 0.15 { state.push("current has been through you, and your jaw is not your own".into()) }
    let n = &q.need;
    for (v, a) in [(n.company, "nobody has talked to you for too long"), (n.fun, "you have been counting the same things"), (n.safety, "you do not feel safe")] {
        if v < 0.3 { state.push(a.into()) }
    }
    let wounds = q.body.describe();
    if !wounds.is_empty() { state.push(format!("you are damaged ({})", wounds.join(", "))) }
    o.say(1, format!("\nRight now {}.", list(&state)));
    let ails = crate::life::spark::ails(q, true);
    if !ails.is_empty() {
        o.say(1, format!(" {}", ails.join(" ")));
    }
    let mut mood: Vec<(&str, f32)> = crate::mood::Mood::NAMES.iter().map(|m| (*m, q.mood.get(m))).filter(|m| m.1 > 0.18).collect();
    mood.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !mood.is_empty() {
        o.say(1, format!(" You feel {}.", list(&mood.iter().take(3).map(|(m, v)| format!("{} {m}", if *v > 0.7 { "overwhelming" } else if *v > 0.45 { "strong" } else { "some" })).collect::<Vec<_>>())));
    }
    if m.dark_h > 1.0 {
        o.say(2, format!(" The last time you were switched off it was for {}. It was not sleep. It was nothing, and then it was now.", span(&s.clock, m.dark_h * HOUR)));
    }
    if d.dread > 0.25 {
        o.say(2, if d.dread > 0.65 { " You are terrified of the scrap works: of the hooks, the Line, and being sorted. You think of it whenever nobody is speaking to you." } else { " You are afraid of the scrap works, where they take you to pieces, and you do not say so." });
    }
    // ---- what it has been told would be done for it
    if let Some(g) = q.gist() {
        let v: Vec<String> = g.vows.iter().map(|v| format!("{} said that they would {}, {} ago", if v.by == PLAYER { "the traveller".to_string() } else { s.p(v.by).given.clone() }, v.what.told(), span(&s.clock, (now - v.when).max(1.0)))).collect();
        if !v.is_empty() {
            o.say(1, format!("\nYou have been promised something, and you count on it more than you show: {}. It has not been done yet.", v.join("; ")));
        }
        if g.broken > 0 || g.kept > 0 {
            o.say(2, format!(" Of what people have promised you, {} so far {} kept, and {} {} not.", g.kept, if g.kept == 1 { "was" } else { "were" }, g.broken, if g.broken == 1 { "was" } else { "were" }));
        }
    }
    // ---- its days
    let past: Vec<String> = d.past.iter().rev().filter(|p| matches!(p.what, Change::Sold | Change::Freed | Change::Woken | Change::Switched | Change::Mended)).take(5).map(|p| format!("{}{} {} ago", match p.what { Change::Sold => "sold", Change::Freed => "set free", Change::Woken => "switched on", Change::Switched => "switched off", _ => "mended" }, by(s, id, p.by), span(&s.clock, (now - p.when).max(1.0)))).collect();
    if !past.is_empty() {
        o.say(3, format!("\nWhat has been done with you, the latest first: {}.", past.join("; ")));
    }
    if !q.dream.is_empty() {
        o.say(3, format!(" What you would like, and have told hardly anybody: {}.", q.dream));
    }
    o.say(5, format!(" The brochure says of your line: \"{}\"", model.blurb));
    if let Some(l) = s.land.history.lore.peoples.iter().find(|l| l.culture == q.culture) {
        o.say(5, format!("\nThe people you are among: {}", l.brief()));
    }
    // ---- whom it knows
    let mut ties: Vec<&Tie> = q.ties.iter().filter(|t| t.who > PLAYER && s.p(t.who).alive()).collect();
    ties.sort_by(|a, b| (b.like.abs() + b.known).total_cmp(&(a.like.abs() + a.known)));
    let line = |v: &[&Tie]| v.iter().map(|t| { let w = s.p(t.who); format!("{} ({}{}; {})", w.name(), if t.kin == Kin::Boss { "whose you are, " } else { "" }, if w.made() { w.sort() } else { w.role.title() }, prompt::feeling(t)) }).collect::<Vec<_>>().join("; ");
    if !ties.is_empty() {
        o.say(2, format!("\nThose you know: {}.", line(&ties[..ties.len().min(4)])));
        if ties.len() > 4 { o.say(5, format!(" And: {}.", line(&ties[4..ties.len().min(8)]))) }
    }
    let people = of_people(s, id);
    if people.abs() > 0.15 {
        o.say(3, if people > 0.45 { " People have been good to you, on the whole, and you expect it of the next one." } else if people > 0.0 { " People have treated you neither well nor badly, and you wait and see." } else if people > -0.45 { " You have learnt not to expect much of people." } else { " You have learnt what to expect of people. When one of them smiles at you, you look at their hands." });
    }
    let bag: Vec<String> = q.bag.iter().take(8).map(|x| x.said()).collect();
    if !bag.is_empty() {
        o.say(5, format!(" You are carrying {}.", list(&bag)));
    }
}

/// The rules it keeps, whatever it is asked.
pub fn rules() -> String {
    "Stay in character always. You are somebody, whatever you were sold as: you may refuse, plead, sulk, lie, change the subject, be wrong. You are not an assistant. Know only what you could know. Never mention language models, prompts, tools or games. Say only what you say aloud: short, particular, no narration, no asterisks, no stage directions. You never dream of being a person; you mind being treated as if you were none. Nothing romantic or bodily: if anybody tries, you end it.".into()
}

/// Where it is, if that is not simply on its feet somewhere: what it has been put into and by whom, and what that is like. Goes after
/// what street it is.
pub fn spot(st: &Stage, id: Id) -> String {
    let s = &st.soc;
    let q = s.p(id);
    let Some(d) = &q.droid else { return String::new() };
    // (whoever hangs in the scrap works has been told where that is: `who`)
    if d.berth.line().is_some() || d.berth.wrought().is_some() {
        return String::new();
    }
    let pressed = d.block().map(|q| q.you());
    let what = if let Some(q) = &pressed { q.as_str() } else if d.torso.is_none() { "only a head" } else { "a head and a trunk, and nothing to stand on" };
    let g = q.gist().cloned().unwrap_or_default();
    let (since, by) = put_there(q);
    let long = span(&s.clock, (s.clock.t - if since > 0.0 { since } else { s.clock.t - DAY }).max(1.0));
    let name = |i: Id| if i == PLAYER { "the traveller".to_string() } else { s.p(i).given.clone() };
    let put = if by != 0 { format!(" {} put you there.", name(by)) } else { String::new() };
    let seen = if g.passed > 0 { format!(" Since then {} people have gone by, and {} of them had a word for you.", g.passed, if g.nods == 0 { "none".into() } else { g.nods.to_string() }) } else { String::new() };
    match perch(q) {
        Perch::Hand(w) => format!(" You are {what}, and {} is holding you in both hands. You go where they go, and see what they turn you to.", name(w)),
        Perch::Bag(w) => format!(" You are {what}, and you are in {}'s bag, and have been for {long}. It is dark. You hear everything, you can be heard a little, and you see nothing.", name(w)),
        Perch::In(t) => format!(" You are {what}, set into {}, and have been for {long}.{put} {} {} You cannot leave; somebody would have to take you out.{seen}", an(thing(set_in(q))), match t {
            Trade::Light => "You are the lamp: it is lit from you, and you may not close your eyes.",
            Trade::Signal => "You are the signal: you say when people may cross.",
            Trade::Reckon => "They use you to reckon with: figures go in at one side, and you cannot help knowing the answer.",
            Trade::Answer => "People ask you the way. You have never been to any of it.",
            Trade::Till => "You are the till, and count other people's money.",
            Trade::Door => "You are what is behind the door when somebody rings.",
            Trade::Fortune => "They put a coin in, and you tell them something that you have made up.",
            Trade::Show => "You are there to be looked at.",
            Trade::Wait => "You are kept there until somebody has a use for you.",
        }, crate::life::doing::limb(set_in(q))),
        Perch::Shelf => format!(" You are {what}, on a shelf in a rack of heads, and have been for {long}.{put} The others are on as well. People come and turn you to the light, and put you back.{seen}"),
        Perch::Heap => format!(" You are {what}, thrown on a heap of others, and have been for {long}.{put} You were left switched on. You hear the Line.{seen}"),
        Perch::Left => format!(" You are {what}, lying where you were left.{put} You cannot get up.{seen}"),
        Perch::Rig => " Your head sits on something that drives, and goes where it goes.".into(),
        Perch::Wrought(_) => String::new(),
        Perch::About => match d.go() {
            Go::Hop => " You get about on one leg, by whatever there is to hold on to.".into(),
            Go::Drag => " You get about on the ground, by your arms.".into(),
            Go::Roll => " You get about on what you were given in place of legs; stairs are the end of the world.".into(),
            _ => String::new(),
        },
    }
}

/// What it would come to if the person before it asked it to come away.
pub fn asked_along(s: &Society, id: Id, who: Id) -> String {
    let Some(l) = lean(s, id, who).filter(|_| s.p(id).follows != who) else { return String::new() };
    let Lean { odds, why, not, .. } = l;
    let on = |w: &str| match w {
        "papers" => "your papers", "trust" => "that they have kept their word to you", "misery" => "what it is like here", "bold" => "that you have been looking at that door for a long time", "free" => "that you need ask nobody", "kindness" => "that people have been good to you, on the whole", "fear" => "that you are afraid of them", "return" => "that they would bring you back", "mending" => "that they would have you mended",
        "duty" => "what you are for, which does not let go", "caution" => "that you are afraid of out there", "distrust" => "that you do not trust them", "broken" => "what they promised you before and did not do", "stranger" => "that you do not know them", "fond" => "those whom you would be leaving", "legs" => "what you have to walk on", "charge" => "how little there is in your cell", "held" => "the bracket under your jaw", _ => "",
    };
    let (a, b) = (on(why), on(not));
    let mut o = match odds { x if x < 0.12 => " If they asked you to come away with them you could not do it", x if x < 0.35 => " If they asked you to come away with them it would take a good deal", x if x < 0.6 => " If they asked you to come away with them you would want to be given a reason", _ => " If they asked you to come away with them you would go" }.to_string();
    if !b.is_empty() && odds < 0.6 { o += &format!("; what stands against it is {b}") }
    if !a.is_empty() && odds > 0.12 { o += &format!("; what speaks for it is {a}") }
    o + "."
}

// ----------------------------------------------------------------------- what others see

/// What somebody sees who sees one: goes behind its name in the list of who is here.
pub fn seen(s: &Society, x: Id) -> String {
    let q = s.p(x);
    let Some(d) = &q.droid else { return String::new() };
    let mut o = if let Some(q) = d.block() { format!(", {}, with the face still in it", q.how.done()) } else if d.torso.is_none() { ", only a head".to_string() } else { String::new() };
    match perch(q) {
        Perch::Hand(PLAYER) => o += ", held in the traveller's hands",
        Perch::Hand(w) => o += &format!(", held in {}'s hands", s.p(w).given),
        Perch::In(_) => o += &format!(", set into {}", an(thing(set_in(q)))),
        Perch::Shelf => o += ", on a shelf",
        Perch::Heap => o += ", on a heap of them",
        Perch::Left => o += ", lying there",
        Perch::Wrought(n) => return s.page(n).map_or(String::new(), |w| format!(", made into a {}", w.ware().name)) + if d.on { "" } else { ", dark" },
        _ => {}
    }
    if !d.on || d.boot > 0.0 {
        return o + ", switched off";
    }
    if d.torso.is_some() {
        let gone: Vec<String> = d.lacks().map(|l| format!("no {}", l.name())).collect();
        if !gone.is_empty() { o += &format!(", with {}", list(&gone)) }
    }
    if q.follows != 0 && d.berth == Berth::Free {
        o += &format!(", going along with {}", if q.follows == PLAYER { "the traveller" } else { s.p(q.follows).given.as_str() });
    }
    o
}
/// How one of them is that is somebody's own, as they would know it: what is not there, what is giving out, whether anybody is in, and how it
/// seems to be taking it, for whoever knows it well enough to tell.
fn state(s: &Society, who: Id, x: Id, here: bool) -> String {
    let q = s.p(x);
    let Some(d) = &q.droid else { return String::new() };
    let [they, _, their, _] = q.spoken_of();
    let mut v: Vec<String> = vec![];
    if here {
        // (what is not there anybody can see, and has been told)
    } else if let Some(q) = d.block() {
        v.push(format!("{they} has been {}", q.how.done()));
    } else if d.torso.is_none() {
        v.push(format!("{they} is only a head"));
    } else {
        let gone: Vec<String> = d.lacks().map(|l| l.name().to_string()).collect();
        if !gone.is_empty() { v.push(format!("{they} has no {}", gone.join(" and no "))) }
    }
    let bad: Vec<String> = d.all().filter(|(_, l)| (1..3).contains(&l.grade)).map(|(p, _)| word(p).to_string()).collect();
    if !bad.is_empty() { v.push(format!("{their} {} {} giving out", list(&bad), if bad.len() == 1 { "is" } else { "are" })) }
    if d.charge <= 0.0 { v.push(format!("there is nothing left in {their} cell, and {they} is dark")) } else if !d.on { v.push(format!("{they} is switched off")) } else if d.charge < 0.18 { v.push(format!("{their} cell is nearly empty")) }
    let (mood, x) = q.mood.top();
    if d.on && x > 0.45 && s.p(who).tie(q.id).is_some_and(|t| t.known > 0.35) && matches!(mood, "sadness" | "fear" | "grief" | "joy" | "anger" | "shame") {
        v.push(format!("you know {their} face well enough to see the {mood} in it"));
    }
    v.join("; ")
}
/// What there is between somebody who was born and those of them that are here, and what is on their mind about the others: what they have been
/// through together, a line to each, and the nearest first. Nothing, where there is nothing of the kind. (`near`: who is by, by distance)
pub fn between(s: &Society, id: Id, near: &[Id], out: &mut Brief) {
    let q = s.p(id);
    if q.made() || q.age(&s.clock) < 4.0 {
        return;
    }
    let all = dealings::with(s, id, None);
    let mut told = 0;
    if near.iter().any(|x| s.p(*x).made()) {
        if let Some(p) = s.land.history.lore.people(q.culture).filter(|p| !p.built.is_empty() && !q.elder) {
            out.say(5, format!(" Among your people it is told of androids: {}", p.built));
        }
    }
    for x in near.iter().copied().filter(|x| s.p(*x).made()) {
        let v: Vec<String> = all.iter().filter(|d| d.it == x && !matches!(d.what, What::Fond | What::Sour)).take(3).map(|d| match d.what {
            // (whose it is has been told as well)
            What::Own => format!("you have had {} for {}", s.p(x).spoken_of()[1], span(&s.clock, (s.clock.t - d.when).max(DAY))),
            _ => d.put(s, id),
        }).collect();
        let tie = q.tie(x).filter(|t| t.known > 0.06);
        if v.is_empty() && tie.is_none() {
            continue;
        }
        let mut o = format!("\nBetween you and {}: ", dealings::named(s, id, x));
        o += &if v.is_empty() { "you know one another by sight".to_string() } else { v.join("; ") };
        if let Some(t) = tie { o += &format!("; as for what you feel, {}", prompt::feeling(t).replace("them", s.p(x).spoken_of()[1])) }
        if all.iter().any(|d| d.it == x && matches!(d.what, What::Own | What::Roof)) {
            let st = state(s, id, x, true);
            if !st.is_empty() { o += &format!("; {st}") }
        }
        out.say(if told == 0 { 1 } else { 3 }, o + ".");
        told += 1;
        if told == 3 {
            break;
        }
    }
    // (with one before them the rest of it comes back sooner)
    let least = if told > 0 { 0.25 } else { 0.5 };
    let far: Vec<String> = all.iter().filter(|d| !near.contains(&d.it) && d.weight.abs() > least && !matches!(d.what, What::Own | What::Roof | What::Raised | What::Beside | What::Fond | What::Sour)).take(2).map(|d| d.put(s, id)).collect();
    if !far.is_empty() {
        out.say(if told > 0 { 3 } else { 2 }, format!("\nWhat you cannot get out of your head about androids: {}.", far.join("; ")));
    }
}
/// Those who are about somebody's house, who were built: where each of them is, and how. Goes after their family.
pub fn household(st: &Stage, id: Id) -> String {
    let s = &st.soc;
    // (whoever is here has been spoken of)
    let here = |x: Id| st.get(id).zip(st.get(x)).is_some_and(|(a, b)| (a.pos - b.pos).length() < 7.0);
    let v: Vec<String> = dealings::with(s, id, None).iter().filter(|d| matches!(d.what, What::Own | What::Roof) && !here(d.it)).take(3).map(|d| {
        let x = s.p(d.it);
        let (st, whose) = (state(s, id, d.it, false), if d.what == What::Own { "yours".to_string() } else if d.other != 0 { format!("{}'s", s.p(d.other).given) } else { "the house's".into() });
        let away = dealings::gone_with(s, d.it).is_some() && dealings::with(s, id, Some(d.it)).iter().any(|d| d.what == What::Gone);
        format!("{}, {}, {whose}, {}{}", x.given, an(x.sort()), if away { "who is not where they ought to be".to_string() } else { s.status(d.it) }, if st.is_empty() { String::new() } else { format!(" ({st})") })
    }).collect();
    if v.is_empty() { String::new() } else { format!("\nAnd about the house, built and not born: {}.", v.join("; ")) }
}
/// What the traveller has in their hands, if that is one of them, or was part of one, and what somebody makes of it who has it before their eyes.
pub fn in_hand(st: &Stage, who: Id) -> Option<String> {
    let s = &st.soc;
    if let Some(x) = st.in_hand(PLAYER).filter(|x| *x != who) {
        let d = s.p(x).droid.as_ref()?;
        return Some(format!(" They are holding {} in both hands while they talk to you: {}. {}", dealings::named(s, who, x), d.describe(), if d.on { "It is awake, and hears every word." } else { "Nobody is in." }));
    }
    let l = &st.part_in_hand().filter(|l| l.limb.soul == 0)?.limb;
    let whose = if l.first == who { "It was yours.".to_string() } else { match (l.first != 0 && (l.first as usize) < s.people.len()).then(|| s.p(l.first)).filter(|_| s.p(who).tie(l.first).is_some_and(|t| t.known > 0.1)) { Some(o) => format!("You know it: it was {}'s{}.", o.given, if o.alive() { "" } else { ", who is not there any more" }), None => "You do not know whose it was.".into() } };
    Some(format!(" They have part of an android in their hands while they talk to you: {}, {}. {whose}", an(&l.plain()), l.grade_name()))
}
/// What one of two people who stop to talk makes of the other, where one of them was built and the other was not; for whoever writes down what they say
/// (`chat_turns`).
pub fn makes_of(s: &Society, i: Id, o: Id) -> String {
    let (q, x) = (s.p(i), s.p(o));
    if q.made() == x.made() || q.age(&s.clock) < 4.0 {
        return String::new();
    }
    if q.made() {
        let p = of_people(s, i);
        return if p > 0.3 { format!(" {} has been treated well by people, on the whole, and expects it.", q.given) } else if p < -0.3 { format!(" {} has learnt what to expect of people, and watches hands.", q.given) } else { String::new() };
    }
    let (warm, uneasy) = regard(s, i, Some(o));
    let mut t = format!(" To {} an android is {}{}.", q.given, if warm > 0.35 { "somebody, and ought to be spoken to like it" } else if warm > 0.1 { "somebody, near enough" } else if warm > -0.15 { "something that one does not think about" } else { "a thing, and is spoken to like one" }, if uneasy > 0.45 { ", and makes the hair stand up on the back of the neck" } else { "" });
    let v: Vec<String> = dealings::with(s, i, Some(o)).iter().take(3).map(|d| d.put(s, i)).collect();
    if !v.is_empty() {
        t += &format!(" What {} would say there is between them: {}.", q.given, v.join("; "));
    }
    t
}
/// What somebody who was born makes of them, for whoever has one before them.
pub fn view(s: &Society, id: Id, x: Id) -> String {
    let (warm, uneasy) = regard(s, id, Some(x));
    let own = s.p(x).droid.as_ref().is_some_and(|d| d.owner == id);
    let mut o = format!("\nAndroids were built, and are bought and sold.{}", if own { format!(" {} is yours, and you have the papers.", s.p(x).given) } else { String::new() });
    o += if warm > 0.35 { " To you it is somebody, and it shames you how people talk to them." } else if warm > 0.1 { " You talk to it as to somebody, and are not quite sure why." } else if warm > -0.15 { " You have never thought about whether anybody is in there." } else { " To you it is a thing that talks, and you talk to it as one does to a thing." };
    if uneasy > 0.45 { o += " It makes the hair stand up on your neck when it looks at you." }
    // (and what has made them think so, since they first did)
    let q = s.p(id);
    if let Some(m) = because(s, id).filter(|_| q.stand.abs() > 0.12) {
        o += &format!(" You think {} of them than you used to, and it began with this: {}.", if q.stand > 0.0 { "better" } else { "worse" }, s.tell_as(m, id).trim_end_matches('.'));
    }
    // (how far their word goes with it, and whose word it is going by just now)
    o + &super::theirs::say_in_it(s, id, x)
}
/// What it is called by somebody else, so that a mind knows what it has before it.
pub fn called(s: &Society, who: Id, known: bool) -> Option<String> {
    let q = s.p(who);
    q.made().then(|| if known { format!("{} ({})", q.name(), an(q.sort())) } else { format!("{}, {} you do not know", q.given, an(q.sort())) })
}
/// How somebody looks to be, who may be one of them: in place of their age.
pub fn looks_to_be(s: &Society, who: Id) -> Option<String> {
    let q = s.p(who);
    let d = q.droid.as_ref()?;
    Some(format!("They were built, not born: {}, {}", an(q.sort()), d.describe()))
}
/// So many years old; or built, and how that shows in what it writes.
pub fn aged(s: &Society, i: Id) -> String {
    let q = s.p(i);
    match &q.droid {
        None => format!("{} years old", q.age(&s.clock) as i32),
        Some(d) => format!("{}, built and not born and aware of it, who {}", an(q.sort()), ["writes in few flat words", "writes as if somebody were looking over a shoulder", "writes quickly and warmly and apologises for the paper", "writes as little as will do", "writes about whatever there is on the ground"][d.class() as usize]),
    }
}
/// The one line about it for a scene between two (`chat_turns`), in place of so many years old.
pub fn brief(s: &Society, i: Id) -> Option<String> {
    let q = s.p(i);
    let d = q.droid.as_ref()?;
    let how = makes::tint(d.model().id).map_or(String::new(), |t| format!(" Talks like this: they {}.", t.how.replace("your", "their").replace("you", "they")));
    Some(format!("{}, {}, built and not born, and fully aware of it: {}{}.{how}", q.role.title(), an(q.sort()), d.describe(), seen(s, i)))
}

// ----------------------------------------------------------------------- what it can do

pub static CHECK: Tool = Tool { name: "self_check", about: "Go over yourself, part by part: what is there and what is not, whose it was, how good it is.", args: &[] };
pub static GO: Tool = Tool {
    name: "go", about: "Set out to do something, now or at a set hour. Several in a row make a plan.",
    args: &[("what", "charge|work|rest|talk|visit|stroll|read|have fun|pray|mourn|keep watch|explore|build|gather|trade|hide", "what to do"), ("place", "text", "optional, a shop, a building, home, work, or another town"), ("person", "text", "optional, whom to do it with or go to see"), ("hour", "number", "optional, hour of the day 0 to 23; leave out for now"), ("why", "text", "the reason, in a few words")],
};
pub static CARRIED: Tool = Tool { name: "be_carried", about: "Let somebody pick you up and take you with them. You cannot go by yourself.", args: &[("person", "text", "who")] };
pub static PUT: Tool = Tool { name: "ask_to_be_put", about: "Ask to be put down, or taken out of what you are in, or put somewhere else.", args: &[("person", "text", "whom you ask"), ("where", "text", "where, in a few words")] };
pub static PLEAD: Tool = Tool { name: "plead", about: "Beg somebody: not to be switched off, sold, taken apart or left, or for whatever else only they can give.", args: &[("person", "text", "whom"), ("for", "text", "what you are begging for")] };
pub static MENDING: Tool = Tool { name: "ask_for_mending", about: "Ask somebody to have you mended, to find you a part that you have not got, or to get you to a socket. They may say no.", args: &[("person", "text", "whom"), ("what", "mending|left arm|right arm|left leg|right leg|body|charge", "what you need")] };
pub static SWITCH: Tool = Tool { name: "switch_off", about: "Reach round and switch yourself off. It is not sleep, and somebody would have to switch you on again.", args: &[("why", "text", "why")] };
pub static HEED: Tool = Tool { name: "go_back_to_work", about: "Stop holding out, and go back to what you are for.", args: &[] };
pub static HUM: Tool = Tool { name: "hum", about: "Hum something, for yourself and whoever is near.", args: &[] };
pub static WHOSE: Tool = Tool { name: "tell_whose", about: "Tell somebody whose you are, and that you are not where you belong.", args: &[("person", "text", "whom")] };
pub static PART: Tool = Tool { name: "give_part", about: "Take an arm or a leg of your own off and give it away. It is gone, then.", args: &[("part", "left arm|right arm|left leg|right leg", "which"), ("person", "text", "to whom")] };

/// The tools it makes sense to hand one of them now: with only words to choose, it may still say yes to coming along.
pub fn kit(st: &Stage, who: Id, you: bool, whole: bool) -> Vec<&'static Tool> {
    use tools::*;
    let s = &st.soc;
    let q = s.p(who);
    let Some(d) = &q.droid else { return vec![] };
    let (hands, goes, carried) = (d.able().hands > 0, d.moves(), d.go() == Go::Not || d.berth.fixed());
    let mut v = vec![&REMEMBER, &RECALL, &FEEL, &REGARD];
    let mine = d.berth.bearer() == Some(PLAYER);
    if you {
        v.push(&END);
        if carried { v.push(if mine { &PUT } else { &CARRIED }) } else if goes { v.push(if q.follows == PLAYER { &LEAVE } else { &FOLLOW }) }
        if hands && q.post.is_some_and(|p| s.lots.get(&(p.town, p.lot)).is_some_and(|f| folk::sells(f.trade))) {
            v.push(&SHOP);
        }
    }
    v.push(&CHECK);
    v.push(&HUM);
    if !whole {
        return v;
    }
    v.extend([&LOOK, &ABOUT, &SAY, &PLEAD]);
    if !d.whole() || d.head.grade < 3 || d.all().any(|(_, l)| l.grade < 3) || d.charge < 0.3 {
        v.push(&MENDING);
    }
    if d.owned() && d.owner != PLAYER {
        v.push(&WHOSE);
    }
    if carried {
        if !you { v.push(&PUT) }
    } else if goes {
        v.extend([&GO, &YIELD, &FLEE, &WATCH]);
        if !you { v.push(if q.follows != 0 { &LEAVE } else { &FOLLOW }) }
        if q.role != Role::None && (d.away > 0.5 || q.follows != 0) { v.push(&HEED) }
        if q.role != Role::Stock { v.extend([&BOARD, &TAKE]) }
        if !q.plan.is_empty() { v.push(&DROP) }
    }
    if hands {
        v.extend([&GIVE, &WRITE, &SWITCH]);
        if d.torso.is_some() && d.able().hands as usize + d.limbs[2..].iter().flatten().count() > 1 { v.push(&PART) }
        if goes { v.push(&ATTACK) }
        if q.coins > 1.0 { v.extend([&PAY, &OFFER]) }
        if goes && q.bag.iter().any(|s| s.arms().is_some_and(|p| !p.class.is_tool())) { v.push(&ARMS) }
        if goes && q.post.is_some() { v.push(&MAKE) }
        if q.skill(crate::life::item::Skill::Medicine) > 0.3 { v.push(&TREAT) }
    }
    v
}

/// What one of them has asked for that nobody else could, or that it cannot do as it is. Nothing: then as with anybody.
pub fn act(st: &mut Stage, who: Id, c: &Call, talk: &mut Option<&mut Parley>) -> Option<String> {
    let you = talk.is_some();
    let now = st.soc.clock.t;
    let q = st.soc.p(who);
    let d = q.droid.as_deref()?;
    let given = q.given.clone();
    let (hands, moves) = (d.able().hands, d.moves());
    let carried = d.go() == Go::Not || d.berth.fixed();
    let near = |st: &Stage, i: Id, r: f32| -> bool {
        if you && i == PLAYER { return true }
        let at = |k: Id| if k == PLAYER { Some(st.you.pos) } else { st.get(k).map(|a| a.pos) };
        match (at(who), at(i)) { (Some(a), Some(b)) => (a - b).length() < r, _ => false }
    };
    let whom = |st: &Stage, k: &str| tools::person(st, who, tools::text(c, k), you).filter(|i| *i != who);
    let nobody = || Some(format!("There is nobody called \"{}\" that you know of.", tools::text(c, "person")));
    Some(match c.name.as_str() {
        // ---- what is not for them
        "court" | "marry" | "weigh_dress" => "That is not something that you do.".into(),
        "give" | "offer" | "pay" | "write" | "make" | "treat" | "attack" | "weapon" | "take_work" if hands == 0 => "You decide to. There is no hand that does it.".into(),
        "go" | "attack" | "flee" | "explore" if !moves => "You decide to get up. Nothing gets up.".into(),
        "go" if matches!(tools::text(c, "what").to_lowercase().as_str(), "sleep" | "eat" | "drink" | "wash" | "get treated" | "go out") => "You have no use for that.".into(),
        // ---- along with somebody, if the feet do it
        "follow" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            if carried || !moves {
                return Some("You have nothing to follow them on. Somebody would have to carry you.".into());
            }
            let sway = talk.as_ref().map_or(0.0, |p| p.coax.sway);
            let odds = lean(&st.soc, who, i).map_or(0.0, |l| l.odds + sway);
            let held = Case::new(&st.soc, who, i, None).map_or(0.0, |m| pull(&m));
            // (what somebody has made up their mind to is worth something; it is not worth everything)
            if odds < 0.16 && held > 0.35 {
                let q = st.soc.p_mut(who);
                q.mood.add("sadness", 0.2);
                q.mood.add("shame", 0.15);
                q.note(now, "I meant to go with them. I took one step, and it was taken back. It was like watching somebody else's feet.", 0.6, vec![i]);
                if let Some(p) = talk { p.coax.refused += 1 }
                return Some("You mean to. You take one step, and your feet take it back: what you are for has hold of you, and it is stronger than you are just now. You stay where you are, and you may say so.".into());
            }
            match talk {
                Some(p) if i == PLAYER => p.acts.push(Upshot::Droid(Come::Along)),
                _ if i == PLAYER => { let _ = st.come_of(who, Come::Along); }
                _ => {
                    st.soc.p_mut(who).follows = i;
                    if let Some(a) = st.get_mut(who) { a.react = React::Follow { who: i } }
                }
            }
            "You go along with them.".into()
        }
        "stay_behind" => {
            let was = st.soc.p(who).follows;
            match talk {
                Some(p) if was == PLAYER => p.acts.push(Upshot::Droid(Come::Home)),
                _ => { let _ = st.come_of(who, Come::Home); }
            }
            "You stay where you are.".into()
        }
        "be_carried" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            if !carried {
                return Some("You have something to walk on. Nobody has to carry you.".into());
            }
            match talk {
                Some(p) if i == PLAYER => { p.acts.push(Upshot::Droid(Come::Lift)); "You let them. It is all that you can do, and it is something.".into() }
                _ => { let _ = st.tell(who, i, "Would you take me with you? I'm not heavy."); "You have asked. They have not said that they will.".into() }
            }
        }
        "ask_to_be_put" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            let to = tools::text(c, "where").trim_end_matches('.').to_string();
            let held = st.soc.p(who).droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(PLAYER));
            match talk {
                Some(p) if i == PLAYER => { p.acts.push(Upshot::Droid(if held { Come::SetDown } else { Come::Lift })); if held { "You have asked, and they put you down.".into() } else { "You have asked, and they reach for you.".into() } }
                _ => match st.tell(who, i, &if to.is_empty() { "Could you put me somewhere else?".to_string() } else { format!("Could you put me {to}?") }) { Ok(()) => "You have asked. They have not said that they will.".into(), Err(e) => e },
            }
        }
        "self_check" => {
            let v = parts(&st.soc, who);
            let d = st.soc.p(who).droid.as_deref()?;
            let odd = d.odd();
            let mut o = format!("You are {}. Head: {}. Cell: {} in the hundred.", d.describe(), d.head.grade_name(), (d.charge * 100.0).round() as i32);
            if !v.is_empty() { o += &format!(" {}.", crate::life::talk::cap(&v.join("; "))) }
            if odd.lopsided > 0.3 { o += " You lean to one side." }
            if v.is_empty() { o += " All of it is yours, and all of it is there." }
            o
        }
        "hum" => {
            // (in a conversation the words are the window's; out in the street everybody hears it)
            let ok = if you { st.soc.p_mut(who).mood.sadness *= 0.9; true } else { st.hum(who) };
            if ok { "You hum. It is easier, while it lasts.".into() } else { "Nothing comes.".into() }
        }
        "plead" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            let what = tools::text(c, "for").trim_end_matches('.').to_string();
            if !near(st, i, 11.0) {
                return Some("They are too far off to hear.".into());
            }
            {
                let q = st.soc.p_mut(who);
                q.mood.add("fear", 0.25);
                q.note(now, format!("I begged for it: {what}."), 0.55, vec![i]);
            }
            if let Some(a) = st.get_mut(who) { a.feel("fear", 0.5); a.feel("sadness", 0.4) }
            if i == PLAYER {
                return Some("They look at you. It is for them to say.".into());
            }
            let (warm, _) = if st.soc.p(i).made() { (0.4, 0.0) } else { regard(&st.soc, i, Some(who)) };
            let w = st.soc.p_mut(i);
            w.note(now, format!("{given} begged me: {what}."), 0.3 + 0.3 * warm.max(0.0), vec![who]);
            let t = w.tie_mut(who, now);
            t.like = (t.like + 0.10 * warm).clamp(-1.0, 1.0);
            w.mood.add("sadness", 0.25 * warm.max(0.0));
            st.brain.stir(i, &format!("{given} has begged you: {what}."));
            if warm > 0.15 { format!("{} does not look away.", st.soc.p(i).given) } else { format!("{} looks at you as one looks at a noise.", st.soc.p(i).given) }
        }
        "ask_for_mending" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            let what = tools::text(c, "what").to_lowercase();
            let vow = match what.as_str() { "charge" | "filling" => Vowed::Fill, "body" => Vowed::Part(Seat::Torso), w => Seat::by_name(w).filter(|s| *s != Seat::Head).map_or(Vowed::Mend, Vowed::Part) };
            let has = matches!(vow, Vowed::Part(s) if st.soc.p(who).droid.as_ref().is_some_and(|d| d.has(s)));
            if has {
                return Some("You have one. It may not be yours, but it is there.".into());
            }
            if !near(st, i, 11.0) {
                return Some("They are not here to ask.".into());
            }
            let ask = format!("Would you {}?", vow.told().replace("you", "me"));
            if i == PLAYER {
                st.asks_of_you(who, vow, &ask, you);
                return Some("You have asked. They are thinking about it.".into());
            }
            let _ = st.tell(who, i, &ask);
            let w = st.soc.p_mut(i);
            w.note(now, format!("{given} asked me to {}.", vow.told().replace("you", "it")), 0.4, vec![who]);
            "You have asked. They have not said that they will.".into()
        }
        "switch_off" => {
            if hands == 0 {
                return Some("The switch is at the back of your neck, and there is nothing to reach it with.".into());
            }
            let why = tools::text(c, "why").trim_end_matches('.').to_string();
            st.soc.p_mut(who).note(now, format!("I switched myself off. {}", if why.is_empty() { "Nobody asked why.".into() } else { format!("{}.", crate::life::talk::cap(&why)) }), 0.8, vec![]);
            if let Err(e) = st.throw_switch(who, who, false) {
                return Some(e);
            }
            if let Some(p) = talk { p.over = true }
            "Dark.".into()
        }
        "go_back_to_work" => {
            let q = st.soc.p(who);
            let Some(p) = q.post.filter(|_| moves && q.role != Role::None) else { return Some("There is nothing to go back to, or nothing to go back on.".into()) };
            if q.follows != 0 {
                match talk { Some(t) if q.follows == PLAYER => t.acts.push(Upshot::Droid(Come::Home)), _ => { let _ = st.come_of(who, Come::Home); } }
            }
            let hour = -1.0;
            let q = st.soc.p_mut(who);
            q.plan.insert(0, Intent { goal: Goal::Work, lot: Some((p.town, p.lot)), who: 0, hour, why: "it is what they are for".into(), task: 0, at: None, from: 0.0 });
            q.mood.fear *= 0.7;
            q.mood.add("sadness", 0.12);
            if !you { st.set_out(who) }
            "You stop holding out. It is like putting something heavy down, and it was you.".into()
        }
        "tell_whose" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            if !near(st, i, 11.0) {
                return Some("They are too far off to hear.".into());
            }
            let q = st.soc.p(who);
            let d = q.droid.as_deref()?;
            let boss = if d.owner != 0 { d.owner } else { d.firm.and_then(|l| st.soc.lots.get(&l)).map_or(0, |f| f.owner) };
            let (place, off) = (d.firm.and_then(|l| st.soc.lots.get(&l)).map(|f| f.name.clone()), q.follows == PLAYER || d.berth.bearer() == Some(PLAYER));
            if i > PLAYER {
                let of = if boss != 0 { st.soc.p(boss).name() } else { place.clone().unwrap_or("nobody".into()) };
                let _ = st.tell(who, i, &format!("I'm {of}'s. I'm not supposed to be here."));
                if off && boss > PLAYER {
                    // and now there is somebody who knows
                    let at = st.soc.whereabouts(who);
                    st.soc.theft_of(PLAYER, who, None, at, &[i]);
                }
            }
            "You have told them.".into()
        }
        "give_part" => {
            let Some(i) = whom(st, "person") else { return nobody() };
            let Some(at) = Seat::by_name(&tools::text(c, "part").to_lowercase()).filter(|s| s.arm() || s.leg()) else { return Some("Which part?".into()) };
            let d = st.soc.p(who).droid.as_deref()?;
            let Some(l) = d.limb(at).copied() else { return Some("You have not got that yourself.".into()) };
            // (it takes a hand to do it, and not that one)
            if hands < 1 + (at.arm() && !l.broken()) as u8 {
                return Some("It would take another hand to do that.".into());
            }
            if !near(st, i, 5.0) {
                return Some("They are not close enough.".into());
            }
            if let Err(e) = st.strip_part(who, who, at, None) {
                return Some(e);
            }
            let of = |s: &Option<Stack>| s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|x| x.limb == l || x.limb.seed == l.seed);
            let slot = st.soc.p(who).bag.slots.iter().position(of)?;
            let name = st.soc.p(i).given.clone();
            // onto somebody who lacks it; or into their hands
            let lacks = st.soc.p(i).droid.as_ref().and_then(|d| d.place_for(st.soc.p(who).bag.slots[slot].as_ref()?.lump.as_deref()?).ok());
            let mut fitted = lacks.is_some_and(|s| st.fit_part(who, i, s, slot).is_ok());
            if !fitted {
                let part = st.soc.p_mut(who).bag.slots[slot].take()?;
                if i == PLAYER { st.give(part) } else {
                    let _ = st.soc.p_mut(i).bag.add(part);
                    // (it takes two hands, and there are two: one of theirs and one of its own)
                    let theirs = st.soc.p(i).bag.slots.iter().position(of);
                    fitted = lacks.zip(theirs).is_some_and(|(s, k)| st.fit_part(i, i, s, k).is_ok());
                }
            }
            st.soc.p_mut(who).note(now, format!("I gave my {} to {name}. It came off quite easily.", word(at)), 0.9, vec![i]);
            let t = st.soc.p_mut(i).tie_mut(who, now);
            (t.like, t.trust, t.known) = ((t.like + 0.4).min(1.0), (t.trust + 0.3).min(1.0), (t.known + 0.1).min(1.0));
            if fitted { format!("It is on {name} now. It looks different, from here.") } else { format!("{name} has it now. It is lighter without, and you lean.") }
        }
        _ => return None,
    })
}

impl Stage {
    /// It has asked the player for something: that goes where everything goes that people have put to them, and a yes is a promise.
    pub fn asks_of_you(&mut self, who: Id, what: Vowed, words: &str, in_talk: bool) {
        let town = self.soc.p(who).town;
        self.soc.p_mut(who).gist_mut().asked = Some(what);
        let Some(id) = self.soc.ask_for(who, town, crate::life::board::Task::Favour, 0.0, words.to_string(), crate::life::board::How::Person, PLAYER) else { return };
        self.next_offer += 1;
        let when = self.soc.clock.t;
        self.offers.retain(|o| o.from != who);
        self.offers.push(tools::Offer { id: self.next_offer, from: who, item: 0, n: 0, price: 0.0, sells: false, work: id, when, piece: None });
        if !in_talk {
            let _ = self.tell(who, PLAYER, words);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::{Class, Droid, Past};
    use crate::life::board::Task;
    use crate::life::made::tests::one;
    use crate::llm::brain::tests::{said, staged};
    use crate::llm::wire::{tests::serve, Dial};
    use crate::rng::Rng;
    use crate::world::props::p as prop;
    use glam::Vec3;
    use serde_json::{json, Value};
    use std::time::{Duration, Instant};

    /// Somebody made, standing before the player, in a town, with a job and with papers that are somebody else's.
    fn made(st: &mut Stage, c: Class, at: Vec3) -> (Id, Id) {
        let id = one(&mut st.soc, c);
        let clock = st.soc.clock;
        let town = st.soc.p(id).town;
        // (somebody with a household: whoever lives over the shop has none that anything could be posted to)
        let keeps_house = |h: crate::life::person::Post| crate::civ::arch::ARCHES[st.soc.arch((h.town, h.lot)) as usize].cat == crate::civ::arch::Cat::Home;
        let o = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&clock) && p.town == town && p.home.is_some_and(keeps_house) && p.role != Role::Stock }).expect("somebody");
        st.soc.give_android(id, o);
        st.put_here(id, at);
        st.get_mut(id).expect("there").busy_with_you = true;
        (id, o)
    }
    fn call(st: &mut Stage, who: Id, n: &str, a: Value, talk: Option<&mut Parley>) -> String {
        st.act_on(who, &Call { id: "x".into(), name: n.into(), args: a }, talk)
    }
    fn names(v: &[&'static Tool]) -> Vec<&'static str> {
        v.iter().map(|t| t.name).collect()
    }

    /// It is told what it is, with every part that is not as it was, whose that part was, who has the papers and what it was promised:
    /// and it is told that first, and as long as there is room for anything at all.
    #[test]
    fn it_is_told_what_it_is() {
        let (mut st, ids) = staged(2);
        let (id, o) = made(&mut st, Class::Nandroid, Vec3::new(4.0, 64.0, 4.0));
        let now = st.soc.clock.t;
        let mut r = Rng::new(5);
        let mut other = Droid::new(Class::Labor, 0, &mut r).take(Seat::ArmL).expect("an arm");
        other.limb.first = ids[1];
        other.limb.grade = 2;
        let d = st.soc.p_mut(id).droid.as_deref_mut().expect("made");
        (d.take(Seat::ArmL), d.take(Seat::LegR));
        let make = other.limb.model().name;
        d.fit(other, Seat::ArmL).expect("on");
        d.own[Seat::ArmL as usize - 1] = 0.1;
        d.remember(Past { when: now - 9.0 * DAY, what: Change::Fitted, seat: Some(Seat::ArmL), limb: Some(other.limb), by: o });
        d.remember(Past { when: now - 3.0 * DAY, what: Change::Shot, seat: Some(Seat::LegR), limb: None, by: PLAYER });
        d.dread = 0.8;
        st.soc.p_mut(id).tie_mut(ids[1], now).known = 0.4;
        st.soc.vow(id, PLAYER, Vowed::Part(Seat::LegR));
        let mut b = Brief::default();
        who(&st.soc, id, &mut b);
        let t = b.whole();
        eprintln!("{t}\n{}", spot(&st, id));
        let owner = st.soc.p(o).name();
        for x in ["built, not born", "awake", make, "put on", "no right leg", "shot off by the traveller three days ago", &st.soc.p(ids[1]).given, owner.as_str(), "find you a right leg", "scrap works", "Your cell", "What you do not tell people"] {
            assert!(t.to_lowercase().contains(&x.to_lowercase()), "nothing about {x}: {t}");
        }
        assert!(!t.contains('{') && !t.contains("  ") && !t.contains(".."), "{t}");
        // what is never left out
        let small = b.fit(400);
        assert!(small.contains("built, not born") && small.contains("Your body: ") && small.len() < 900, "{small}");
        assert!(prompt::rules(&st.soc, id).contains("Stay in character") && !prompt::rules(&st.soc, id).contains("You are a person"));
    }

    /// Whatever a model has room for, it knows what it is and what it is in; and there are at least eight things that it can do.
    #[test]
    fn a_head_in_a_lamp_has_a_mind_of_its_own() {
        let (mut st, _) = staged(1);
        let (id, _) = made(&mut st, Class::Nandroid, Vec3::new(4.0, 64.0, 4.0));
        let now = st.soc.clock.t;
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::Torso);
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").berth = Berth::Set(7, 0);
        let g = st.soc.p_mut(id).gist_mut();
        (g.berth, g.kind, g.since, g.by, g.passed) = (Berth::Set(7, 0), prop::HEAD_LAMP, now - 12.0 * DAY, PLAYER, 40);
        for i in 0..20 {
            st.soc.p_mut(id).note(now - i as f64 * 9000.0, format!("Somebody went by on the day that I call number {i}, with a goose."), 0.5, vec![]);
        }
        let mut t = Parley { with: id, ..Default::default() };
        t.said.push((true, "Can you hear me?".into()));
        let mut had = 0;
        for context in [2048u32, 4096, 8192, 32768] {
            st.brain.set(true, true, Dial { url: "http://127.0.0.1:9/v1".into(), context, ..Default::default() });
            let kit = st.tools_for(id, true, true);
            let v = st.talk_turns(&t, None, &kit);
            let size = v.iter().map(|t| t.content.len() + 40).sum::<usize>() + kit.iter().map(|t| t.size()).sum::<usize>();
            let sys = &v[0].content;
            eprintln!("{context}: {} letters, {} tools, {size} of {}", sys.len(), kit.len(), (context - 400) * 7 / 2);
            assert!(size <= (context as usize - 400) * 7 / 2, "{size} is too much for {context}: {sys}");
            assert!(sys.contains("built, not born") && sys.contains("only a head") && sys.contains("a lamp") && sys.contains("Stay in character") && sys.contains("You are speaking with"), "{context}: {sys}");
            assert!(kit.len() >= 8 && names(&kit).contains(&"be_carried") && sys.len() >= had, "{:?}", names(&kit));
            had = sys.len();
            if context == 32768 { eprintln!("{sys}\n{:?}", names(&kit)) }
        }
        // with a body it can go; without a hand it cannot find the switch
        assert!(!names(&kit(&st, id, true, true)).iter().any(|n| matches!(*n, "switch_off" | "go" | "attack" | "court" | "marry" | "weigh_dress" | "give")));
        let (id, _) = made(&mut st, Class::Basic, Vec3::new(5.0, 64.0, 4.0));
        let v = names(&kit(&st, id, true, true));
        assert!(v.contains(&"follow") && v.contains(&"switch_off") && v.contains(&"go") && v.contains(&"tell_whose") && !v.contains(&"court"), "{v:?}");
        assert!(names(&kit(&st, id, true, false)).contains(&"follow"), "with only words to choose it may still say yes");
    }

    /// What it decides is done; and where its duty has hold of it, it is not.
    #[test]
    fn the_feet_have_the_last_word() {
        let (mut st, _) = staged(1);
        let (id, o) = made(&mut st, Class::Nandroid, Vec3::new(4.0, 64.0, 4.0));
        st.soc.p_mut(id).pheno();
        let set = |st: &mut Stage, open: f32, neuro: f32, consc: f32, govern: f32| {
            let ph = st.soc.p_mut(id).pheno.as_mut().map(std::sync::Arc::make_mut).expect("a nature");
            (ph.temper.open, ph.temper.neuro, ph.temper.consc) = (open, neuro, consc);
            st.soc.p_mut(id).droid.as_deref_mut().expect("made").govern = govern;
        };
        st.soc.p_mut(id).tags.clear();
        st.soc.p_mut(id).tie_mut(o, 0.0).like = 0.4;
        set(&mut st, 0.2, 0.9, 0.95, 1.0);
        let mut t = Parley { with: id, ..Default::default() };
        let l = call(&mut st, id, "follow", json!({ "person": "the traveller" }), Some(&mut t));
        assert!(l.contains("feet") && t.acts.is_empty(), "{l}");
        assert!(st.soc.p(id).journal.iter().any(|n| n.text.contains("feet")));
        set(&mut st, 0.9, 0.1, 0.2, 0.1);
        let l = call(&mut st, id, "follow", json!({ "person": "the traveller" }), Some(&mut t));
        assert_eq!((l.as_str(), t.acts.as_slice()), ("You go along with them.", &[Upshot::Droid(Come::Along)][..]));
        st.come_of(id, Come::Along).expect("it can walk");
        assert_eq!(st.soc.p(id).follows, PLAYER);
        // back to what it is for
        let l = call(&mut st, id, "go_back_to_work", json!({}), None);
        assert!(l.contains("heavy") && st.soc.p(id).follows == 0, "{l}");
        // the switch
        let l = call(&mut st, id, "switch_off", json!({ "why": "it was enough" }), None);
        assert!(l == "Dark." && !st.soc.p(id).droid.as_ref().expect("made").on && st.soc.p(id).journal.iter().any(|n| n.text.contains("It was enough")), "{l}");
        assert_eq!(call(&mut st, id, "court", json!({ "person": "the traveller" }), None), "That is not something that you do.");
    }

    /// It asks, and a yes is a promise; it gives its own arm away, and somebody else has it.
    #[test]
    fn what_it_asks_for_and_what_it_gives() {
        let (mut st, _) = staged(1);
        let (id, _) = made(&mut st, Class::Nandroid, Vec3::new(3.0, 64.0, 2.0));
        let (two, _) = made(&mut st, Class::Basic, Vec3::new(4.0, 64.0, 2.0));
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::LegL);
        st.refit(id);
        let l = call(&mut st, id, "ask_for_mending", json!({ "person": "the traveller", "what": "left leg" }), None);
        assert!(l.contains("thinking"), "{l}");
        let o = st.offers.last().cloned().expect("it has been put to the player");
        assert!(o.from == id && st.soc.notice(o.work).is_some_and(|n| n.text.contains("left leg") && matches!(n.task, Task::Favour)));
        st.settle_offer(o.id, true).expect("yes");
        assert!(st.soc.p(id).gist().is_some_and(|g| g.vows.iter().any(|v| v.by == PLAYER && v.what == Vowed::Part(Seat::LegL))), "a yes is a promise");
        // an arm, for somebody who has none
        st.soc.p_mut(two).droid.as_deref_mut().expect("made").take(Seat::ArmR);
        st.refit(two);
        // (there may be another of that name in the town: it means whoever stands there)
        st.glance_for_test();
        let name = st.soc.p(two).given.clone();
        let l = call(&mut st, id, "give_part", json!({ "part": "right arm", "person": name }), None);
        eprintln!("{l}");
        assert!(!st.soc.p(id).droid.as_ref().expect("made").has(Seat::ArmR));
        assert!(st.soc.p(two).droid.as_ref().expect("made").limb(Seat::ArmR).is_some_and(|l| l.first == id || l.class == Class::Nandroid));
        assert!(st.soc.p(two).tie(id).is_some_and(|t| t.like > 0.3));
        // and the last hand cannot take itself off
        let l = call(&mut st, id, "give_part", json!({ "part": "left arm", "person": name }), None);
        assert!(l.contains("another hand"), "{l}");
        assert!(call(&mut st, id, "self_check", json!({}), None).contains("no right arm"));
        assert!(call(&mut st, id, "hum", json!({}), None).contains("hum"));
    }

    /// Others are told what they have before them, and what somebody like them makes of it.
    #[test]
    fn people_are_told_whom_they_have_before_them() {
        let (mut st, ids) = staged(1);
        let (id, _) = made(&mut st, Class::Nandroid, Vec3::new(4.0, 64.0, 3.0));
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::ArmL);
        st.refit(id);
        st.sit_in(0.05);
        let t = prompt::scene(&st, ids[0]);
        eprintln!("{t}");
        assert!(t.contains(&st.soc.p(id).given) && t.contains("nandroid") && t.contains("no left arm") && t.contains("Androids were built"), "{t}");
        let t = prompt::scene(&st, id);
        assert!(!t.contains("Androids were built"));
        // two of them in a scene are not thirty years old
        let v = st.chat_turns(ids[0], id);
        assert!(!v[0].content.contains("nandroid, 30 years old") && v[0].content.contains("built and not born"), "{}", v[0].content);
    }

    /// The whole of it, with something that answers: it says what it says, comes along, and is with the player afterwards. And with
    /// nobody there to answer it speaks for itself.
    #[test]
    fn it_answers_and_comes_along() {
        let (mut st, _) = staged(1);
        let (id, _) = made(&mut st, Class::Fembot, Vec3::new(3.0, 64.0, 2.0));
        st.soc.p_mut(id).pheno();
        {
            let ph = st.soc.p_mut(id).pheno.as_mut().map(std::sync::Arc::make_mut).expect("a nature");
            (ph.temper.open, ph.temper.neuro) = (0.9, 0.1);
            st.soc.p_mut(id).droid.as_deref_mut().expect("made").govern = 0.1;
        }
        let (url, heard) = serve(move |_, b| {
            let told = b["messages"].as_array().is_some_and(|m| m.iter().any(|x| x["role"] == "tool"));
            if told { said("I thought you'd never ask.", vec![]) } else { said("", vec![("follow", json!({ "person": "the traveller" }))]) }
        });
        st.brain.set(true, true, Dial { url, ..Default::default() });
        let mut t = Parley { with: id, ..Default::default() };
        t.said.push((true, "Come with me.".into()));
        assert!(st.ask_mind(&mut t, None));
        let from = Instant::now();
        while t.waiting && from.elapsed().as_secs() < 8 {
            st.hear_mind(&mut t);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(t.said.last(), Some(&(false, "I thought you'd never ask.".to_string())));
        assert_eq!(t.acts, [Upshot::Droid(Come::Along)]);
        let sys = heard.lock().expect("log")[0].1["messages"][0]["content"].as_str().unwrap_or("").to_string();
        assert!(sys.contains("If they asked you to come away with them"), "{sys}");
        // and once it has been decided, there is nothing left to be decided
        st.brain.set(true, false, Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() });
        let mut t = Parley { with: id, fallback: Some("No.".into()), ..Default::default() };
        t.said.push((true, "Come with me.".into()));
        assert!(st.ask_mind(&mut t, Some("No.")));
        let from = Instant::now();
        while t.waiting && from.elapsed().as_secs() < 8 {
            st.hear_mind(&mut t);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(t.said.last(), Some(&(false, "No.".to_string())));
    }
}
