//! What stands over a door.
//!
//! Every business has a name from the first day, made by grammar (`life/folk.rs`). Whoever letters it on the front, looks for it on
//! the map or says it aloud takes it from one place, `Firm::name`, and so they agree. When there is a model to ask, whoever keeps the
//! place is asked what it is called: those near the player, and first of all those whose business has just opened or has changed
//! hands (`unsigned`), with the trade, the keeper, their people and the street. What comes back is looked over (`fits`): short
//! enough for the board, nobody else's, and fit to be read out to a child. It goes up when nobody is looking (`hang_out`), or at once
//! where there is a reason for a new sign. What it was called before can still be read under the paint, for as long as
//! anybody has it in writing.

use super::brain::*;
use super::quill::decent;
use super::wire::{Reply, Turn, Who};
use crate::civ::arch;
use crate::civ::style::PEOPLES;
use crate::life::pen::Page;
use crate::life::person::{Id, PLAYER};
use crate::life::stage::Stage;
use glam::Vec3;
use std::time::Instant;

/// A door with a sign over it: the town, the lot, and who has the say there.
pub type Door = (u16, u16, Id);

/// From how far off somebody thinks of it, and from how far off one can read it.
const NEAR: f32 = 150.0;
const LEGIBLE: f32 = 48.0;
/// A signwriter does so many in a morning.
const ROUND: usize = 4;
/// Letters there is room for on the board, and words under it.
const LONGEST: usize = 28;
const UNDER: usize = 64;
/// How often one asks somebody who has nothing to say.
const TRIES: u8 = 2;

/// Thought of, and not yet painted.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub of: Door,
    pub name: String,
    pub says: String,
}

/// What is left of a name when it is only heard.
fn plain(n: &str) -> String {
    let n = n.to_lowercase();
    n.strip_prefix("the ").unwrap_or(&n).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Which of so many it is for, the name, and what stands under it, line by line.
fn read(text: &str, n: usize) -> Vec<(usize, String, String)> {
    let bare = |s: &str| s.trim().trim_matches(|c: char| "\"“”*_`.: ".contains(c)).to_string();
    text.lines()
        .filter_map(|l| {
            let l = l.trim().trim_start_matches(['-', '*', '#', '>', '|', ' ']);
            let k: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
            let rest = l[k.len()..].trim_start_matches(['.', ')', ':', '|', '-', '*', ' ']);
            let (name, says) = rest.split_once('|').unwrap_or((rest, ""));
            // (talk is not a name: there has to be a number to it, or at the least a line under it)
            let i = match k.parse::<usize>() { Ok(i) if (1..=n).contains(&i) => i - 1, Err(_) if n == 1 && !says.is_empty() => 0, _ => return None };
            Some((i, bare(name), bare(says.split('|').next().unwrap_or(""))))
        })
        .filter(|x| !x.1.is_empty())
        .collect()
}

/// The words under a name, if they are any good.
fn under(says: &str) -> String {
    let t = says.split_whitespace().collect::<Vec<_>>().join(" ").replace(['’', '‘'], "'");
    if t.chars().count() > UNDER || t.chars().filter(|c| c.is_alphabetic()).count() < 3 || !decent(&t) { String::new() } else { crate::life::talk::cap(&t) }
}

impl Stage {
    /// Businesses round about whose keeper has not been asked: first those that have changed hands, then whatever is nearest. All of
    /// one town.
    fn unsigned(&self) -> Vec<Door> {
        let (me, land) = (self.you.pos, &self.soc.land);
        let mut v: Vec<(bool, f32, Door)> = vec![];
        for t in land.towns.iter().filter(|t| t.culture < 9 && (t.x0 as f32 + t.n as f32 * 0.5 - me.x).hypot(t.z0 as f32 + t.n as f32 * 0.5 - me.z) < t.radius + NEAR) {
            for (i, l) in t.lots.iter().enumerate() {
                let far = (l.entry[0] as f32 - me.x).hypot(l.entry[2] as f32 - me.z);
                let k = (t.place, i as u16);
                if far > NEAR || !land.stands(k) || !arch::signed(self.soc.drawn(k)) {
                    continue;
                }
                let Some(f) = self.soc.lots.get(&k) else { continue };
                let d = (k.0, k.1, f.owner);
                // (nor is anybody asked again who is still thinking about it)
                if f.owner > PLAYER && f.named != f.owner && self.soc.p(f.owner).alive() && !self.brain.naming(&d) && !self.brain.signs.iter().any(|s| s.of == d) && self.brain.tried.get(&d).is_none_or(|n| *n < TRIES) {
                    v.push((f.named == 0, far, d));
                }
            }
        }
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let town = v.first().map_or(0, |x| x.2 .0);
        v.into_iter().map(|x| x.2).filter(|d| d.0 == town).take(ROUND).collect()
    }

    /// Ask those who keep them. False if there is nobody to ask.
    pub(super) fn ask_names(&mut self) -> bool {
        let of = self.unsigned();
        let Some(first) = of.first().copied() else { return false };
        let s = &self.soc;
        let h = &s.land.history;
        let place = &h.places[first.0 as usize];
        let c = place.culture.min(8);
        let brief = h.lore.people(c).filter(|_| !place.kept()).map_or(String::new(), |x| x.brief());
        // (in a city that nobody has found they count no years, and nothing has ever counted them)
        let world = if place.kept() { String::new() } else { format!("It is the year {}. Machines come at night and count people. ", s.clock.year()) };
        let sys = format!(
            "You are the signwriter of {}, among {}, in a dark, strange, pastoral world. {world}{brief}\n\nWhat stands over a door is short, and particular to that door: who keeps it, what one gets there, or something that once happened there. People have to be able to say \"I will be at\" and then the name. Plain words, a little crooked. No puns, nothing that could not be read out to a child, nothing out of our own world. Never mention games, players or models. No markdown.",
            place.name, if place.kept() { "people who have never met anybody from outside" } else { PEOPLES[c as usize] }
        );
        let mut ask = String::from("What is to stand over these doors?\n");
        for (i, d) in of.iter().enumerate() {
            let (k, q) = ((d.0, d.1), s.p(d.2));
            let f = &s.lots[&k];
            let at = s.address(s.entry(k), 20.0);
            let trade = arch::some(arch::title(s.drawn(k), c));
            let whose = format!("{}, {}{}{}", q.name(), super::clockwork::aged(s, d.2), if q.culture != place.culture { format!(", of {}", PEOPLES[q.culture.min(8) as usize]) } else { String::new() }, match crate::life::folk::traits(&q.tags) { t if t.is_empty() => t, t => format!(", {t}") });
            let so_far = if f.named != 0 { format!("It was \"{}\" and has changed hands: it may keep its name, or have another.", f.name) } else { format!("People call it \"{}\" for want of anything better.", f.name) };
            ask += &format!("{}. {}{}, kept by {whose}. {so_far}\n", i + 1, crate::life::talk::cap(&trade), if at.is_empty() { String::new() } else { format!(" {at}") });
        }
        // the names of the neighbours are taken
        let far = |k: &(u16, u16)| { let e = s.entry(*k); (e[0] - self.you.pos.x).hypot(e[2] - self.you.pos.z) };
        let mut near: Vec<(f32, &str)> = s.lots.iter().filter(|(k, f)| k.0 == first.0 && !f.name.is_empty() && arch::signed(s.drawn(**k)) && !of.iter().any(|d| (d.0, d.1) == **k)).map(|(k, f)| (far(k), f.name.as_str())).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        let taken: Vec<&str> = near.iter().take(14).map(|x| x.1).collect();
        ask += &format!("\n{}One line for each, with its number, and nothing else: number | the name, of {LONGEST} letters at most | what stands under it in small letters, of nine words at most", if taken.is_empty() { String::new() } else { format!("These names are taken: {}.\n", taken.join("; ")) });
        for d in &of {
            *self.brain.tried.entry(*d).or_insert(0) += 1;
        }
        self.brain.send(Aim::Sign { of }, first.2, vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)], vec![], 0, Instant::now());
        true
    }

    /// Will it do? What is painted, or why nothing is.
    fn fits(&self, k: (u16, u16), name: &str) -> Result<String, &'static str> {
        let mut n = name.split_whitespace().collect::<Vec<_>>().join(" ").replace(['’', '‘'], "'");
        if n.len() > 3 && n == n.to_uppercase() {
            // (whoever letters it has their own opinion about capitals)
            n = n.split(' ').map(|w| crate::life::talk::cap(&w.to_lowercase())).collect::<Vec<_>>().join(" ");
        }
        if !(3..=LONGEST).contains(&n.chars().count()) || n.split(' ').count() > 5 {
            return Err("it does not go on the board");
        }
        if n.chars().filter(|c| c.is_alphabetic()).count() < 3 || !n.starts_with(char::is_alphanumeric) || n.chars().any(|c| !(c.is_alphanumeric() && (c as u32) < 0x250 || " '&-,.!".contains(c))) {
            return Err("nobody could paint that");
        }
        if !decent(&n) {
            return Err("not with children about");
        }
        let same = plain(&n);
        if same == plain(arch::title(self.soc.drawn(k), self.soc.land.towns[k.0 as usize].culture)) {
            return Err("that is what it is, and not what it is called");
        }
        if self.soc.lots.iter().any(|(o, f)| *o != k && (o.0 == k.0 || f.named != 0) && plain(&f.name) == same) || self.brain.signs.iter().any(|s| (s.of.0, s.of.1) != k && plain(&s.name) == same) {
            return Err("there is one of that name");
        }
        Ok(n)
    }

    /// What they said.
    pub(super) fn hear_names(&mut self, of: &[Door], r: &Reply) {
        let mut no = vec![];
        let v = read(&r.text, of.len());
        if v.is_empty() {
            no.push("there was no name in it".to_string());
        }
        for (i, name, says) in v {
            let d = of[i];
            // (one name is enough for a keeper: what is thought of, or up already, is not painted over)
            if self.brain.signs.iter().any(|s| s.of == d) || self.soc.lots.get(&(d.0, d.1)).is_none_or(|f| f.named == d.2) {
                continue;
            }
            match self.fits((d.0, d.1), &name) {
                Ok(name) => self.brain.signs.push(Sign { of: d, name, says: under(&says) }),
                Err(e) => no.push(format!("{name}, {e}")),
            }
        }
        if let Some(l) = self.brain.log.front_mut().filter(|_| !no.is_empty()) {
            l.came = format!("Not used: {}. {}", no.join("; "), l.came);
        }
        self.hang_out();
    }

    /// Up it goes: when nobody is looking, or in broad daylight if the place has changed hands.
    pub(super) fn hang_out(&mut self) {
        let mut wait = vec![];
        for s in std::mem::take(&mut self.brain.signs) {
            let k = (s.of.0, s.of.1);
            let Some(f) = self.soc.lots.get(&k).filter(|f| f.owner == s.of.2) else { continue };
            let (new, old) = (f.named != 0, f.name.clone());
            let d = Vec3::from(self.soc.entry(k)) + Vec3::Y * 2.5 - self.you.eye;
            if !new && self.you.here && d.length() < LEGIBLE && self.you.look.dot(d.normalize_or_zero()) > 0.3 {
                wait.push(s);
                continue;
            }
            let other = plain(&old) != plain(&s.name);
            // (what nobody has ever read or been told, nobody misses. In the middle of a sentence it is written without its "The")
            let bare = old.strip_prefix("The ").or(old.strip_prefix("the ")).unwrap_or(&old);
            let has = |g: &Page| g.text.contains(bare) || g.title.contains(bare);
            let known = other && (new || self.brain.library.kept.iter().any(|x| has(&x.1)) || self.soc.leaves.iter().any(|l| has(&l.page)) || self.soc.notices.iter().any(|n| n.text.contains(bare)));
            let Some(f) = self.soc.lots.get_mut(&k) else { continue };
            if other {
                f.once = if known { old } else { String::new() };
            }
            (f.name, f.says, f.named) = (s.name, s.says, s.of.2);
        }
        self.brain.signs = wait;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::brain::tests::{said, staged, until};
    use crate::llm::wire::{tests::serve, Dial};
    use crate::world::props::{p, Prop};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    #[test]
    fn read_however_it_is_put() {
        let own = |v: Vec<(usize, String, String)>| v.into_iter().map(|x| format!("{} {} / {}", x.0, x.1, x.2)).collect::<Vec<_>>();
        let t = "Here you are:\n1. The Patient Kettle | hot, when it is hot.\n**2 | \"Lamb & Ladder\"** |\n3) Two Left Boots\n9 | Nobody's | there are only three\nThank you, and good night!";
        assert_eq!(own(read(t, 3)), ["0 The Patient Kettle / hot, when it is hot", "1 Lamb & Ladder / ", "2 Two Left Boots / "]);
        assert_eq!(own(read("The Last Loaf | while there is any", 1)), ["0 The Last Loaf / while there is any"]);
        assert!(read("As it happens, I would rather talk about boats.", 1).is_empty() && read("", 4).is_empty());
        assert_eq!((under("weighed honestly,  more or less"), under(&"on and on ".repeat(9)), under("!!")), ("Weighed honestly, more or less".into(), String::new(), String::new()));
    }

    /// Whoever keeps a business near the player is asked what it is called. What will not do is not painted, nothing changes under
    /// anybody's eyes, everybody calls it the same, and whoever takes it over may have another idea.
    #[test]
    fn what_stands_over_the_door() {
        let n = AtomicUsize::new(0);
        let (url, heard) = serve(move |_, b| {
            let last = b["messages"].as_array().and_then(|m| m.last()).and_then(|m| m["content"].as_str()).unwrap_or("").to_string();
            if !last.starts_with("What is to stand over these doors?") {
                return said("Hm.", vec![]);
            }
            let doors = last.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_digit()) && l.contains("kept by")).count();
            let k = n.fetch_add(1, Relaxed);
            let v: Vec<String> = (1..=doors).map(|i| match (k, i) {
                (0, 1) => "1 | The Patient Kettle | hot, when it is hot".into(),
                (0, 2) => "2 | the patient kettle! | and again".into(),
                (0, 3) => "3 | The House at the End of the Long Lane Behind the Mill | too long".into(),
                (0, 4) => "4 | The Naked Truth | no".into(),
                _ => format!("{i} | Number {k} and {i} | counted twice"),
            }).collect();
            said(&v.join("\n"), vec![])
        });
        let (mut st, ids) = staged(2);
        // ten steps from the door of a business with others round it, and looking at it
        let land = st.soc.land.clone();
        let doors: Vec<(u16, u16)> = land.towns[0].lots.iter().enumerate().map(|(i, _)| (0, i as u16)).filter(|k| land.stands(*k) && arch::signed(st.soc.drawn(*k)) && st.soc.lots.get(k).is_some_and(|f| f.owner > PLAYER)).collect();
        assert!(doors.len() > 12, "{} businesses", doors.len());
        let at = |st: &Stage, k: (u16, u16)| Vec3::from(st.soc.entry(k));
        let a = *doors.iter().max_by_key(|k| doors.iter().filter(|o| (at(&st, **k) - at(&st, **o)).length() < 100.0).count()).expect("a street");
        let (old, before) = (st.soc.lots[&a].name.clone(), st.soc.lots[&a].owner);
        let me = at(&st, a) + Vec3::new(0.0, 0.0, 1.0);
        (st.you.pos, st.you.eye) = (me, me + Vec3::Y * 1.6);
        st.you.look = (at(&st, a) + Vec3::Y * 2.5 - st.you.eye).normalize();
        // one of them is the player's own
        let mine = *doors.iter().find(|k| **k != a && (at(&st, **k) - me).length() < 100.0).expect("another");
        st.soc.lots.get_mut(&mine).expect("it").owner = PLAYER;
        let own = st.soc.lots[&mine].name.clone();
        (st.soc.p_mut(PLAYER).given, st.soc.p_mut(PLAYER).family) = ("Zebulon".into(), "Quill".into());
        st.brain.set(true, false, Dial { url, ..Default::default() });
        // ---- whoever is still thinking about it is not asked again meanwhile, however long it takes them
        let first = st.unsigned();
        assert!(st.ask_names() && first.len() == ROUND && first.iter().all(|d| st.brain.naming(d)));
        assert!(st.unsigned().iter().all(|d| !first.contains(d)), "asked again before they have answered");
        let from = Instant::now();
        while heard.lock().expect("log").is_empty() && from.elapsed().as_secs() < 8 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(until(&mut st, |st| st.soc.lots.values().filter(|f| f.named != 0).count() > 6), "nobody has been asked: {:?}", st.brain.log);
        assert_eq!(st.soc.lots[&a].name, old, "it changed while somebody was looking at it");
        assert!(st.brain.log.iter().any(|l| l.came.contains("there is one of that name") && l.came.contains("does not go on the board") && l.came.contains("not with children about")), "{:?}", st.brain.log);
        // ---- they look away, and it is up; and whoever speaks of it, writes about it or asks for it says the same
        st.you.look = -st.you.look;
        assert!(until(&mut st, |st| st.soc.lots[&a].name == "The Patient Kettle"));
        let read = |st: &Stage| st.compose(&Prop { id: 3, kind: p::HANG_SIGN, pos: at(st, a).into(), yaw: 0.0, culture: 0, tier: 1, seed: 7, fill: 1.0, owner: 0 });
        let g = read(&st);
        assert!(g.title == "The Patient Kettle" && g.text.contains("Hot, when it is hot.") && !g.text.contains("Under the paint"), "{g:?}");
        // (and whoever has a second idea keeps it to themselves)
        st.hear_names(&[(a.0, a.1, before)], &crate::llm::quill::reply("1 | The Other Kettle | and again"));
        assert_eq!((st.soc.lots[&a].name.as_str(), st.soc.lots[&a].once.as_str()), ("The Patient Kettle", ""), "it was painted over while somebody stood there");
        assert!(st.soc.lots[&mine].name == own && st.soc.lots[&mine].named == 0, "nobody names what is the player's");
        let mut all: Vec<String> = st.soc.lots.iter().filter(|(k, f)| k.0 == 0 && f.named != 0).map(|(_, f)| plain(&f.name)).collect();
        let many = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), many, "two of one name");
        assert!(all.iter().all(|n| !n.contains("naked") && n.len() <= LONGEST));
        // ---- somebody else has it now, and says so in front of everybody
        let heir = *ids.iter().find(|i| **i != before).expect("somebody else");
        st.soc.lots.get_mut(&a).expect("it").owner = heir;
        st.you.look = -st.you.look;
        assert!(until(&mut st, |st| st.soc.lots[&a].named == heir), "{:?}", st.brain.log);
        let f = st.soc.lots[&a].clone();
        assert!(f.name.starts_with("Number ") && f.once == "The Patient Kettle", "{} / {}", f.name, f.once);
        assert!(read(&st).text.contains("Under the paint one can still read: The Patient Kettle."));
        // what they were told, and what is left of it in a drawer
        let h: Vec<String> = heard.lock().expect("log").iter().map(|x| x.1.to_string()).collect();
        let asked: Vec<&String> = h.iter().filter(|b| b.contains("What is to stand over these doors?")).collect();
        let name = st.soc.p(before).name();
        assert!(asked[0].contains(&format!("kept by {name}")) && asked[0].contains(&old.replace('"', "\\\"")) && asked[0].contains(&land.history.places[0].name), "{}", asked[0]);
        assert!(asked.iter().any(|b| b.contains("The Patient Kettle\\\" and has changed hands") && b.contains(&st.soc.p(heir).name())));
        assert!(!asked.iter().any(|b| b.contains(&st.soc.p(PLAYER).name())), "not a word about the player");
        let back: crate::life::folk::Firm = serde_json::from_str(&serde_json::to_string(&f).expect("written")).expect("read");
        assert_eq!((back.name, back.says, back.once, back.named), (f.name, f.says, f.once, f.named));
        // ---- what it was called stays under the paint for as long as anybody has it in writing: in a letter or on a bill, where nobody
        // gives it its "The", or on the notice board
        use crate::life::board::{How, Task};
        st.you.here = false;
        st.brain.signs.clear();
        st.brain.library.keep((71, p::BILL), Page { text: "There is a chair for you at the Golden Fox, on Wellday.".into(), ..Default::default() });
        st.soc.ask_for(before, 0, Task::Favour, 0.0, "Wanted: four planks, good ones. Ask at Brandt's Bakery.".into(), How::Board, 0).expect("it is pinned up");
        for (k, (old, known)) in doors.iter().filter(|k| **k != a && **k != mine).zip([("The Golden Fox", true), ("Brandt's Bakery", true), ("The Left Elbow", false)]) {
            let f = st.soc.lots.get_mut(k).expect("it");
            (f.name, f.once, f.named) = (old.into(), String::new(), 0);
            let of = (k.0, k.1, f.owner);
            st.brain.signs.push(Sign { of, name: "Something Else".into(), says: String::new() });
            st.hang_out();
            assert_eq!((st.soc.lots[k].name.as_str(), st.soc.lots[k].once.as_str()), ("Something Else", if known { old } else { "" }));
        }
        // ---- and in a city that nobody has found the signwriter is told no year, and of no machines
        let q = st.soc.land.history.places.iter().find(|p| p.kept()).expect("a city that was never empty").clone();
        st.you.pos = Vec3::new(q.x as f32, 70.0, q.z as f32);
        assert!(st.ask_names(), "nobody keeps a shop at {}", q.name);
        let told = || heard.lock().expect("log").iter().map(|x| x.1.to_string()).find(|b| b.contains(&q.name));
        let from = Instant::now();
        while told().is_none() && from.elapsed().as_secs() < 8 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let b = told().expect("the signwriter has been asked");
        assert!(b.contains("people who have never met anybody from outside") && !b.contains("It is the year") && !b.contains("Machines"), "{b}");
    }
}
