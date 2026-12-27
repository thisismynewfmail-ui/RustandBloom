//! What one notices: what is written on a thing, what it tells, how a game comes out, and what
//! there is about some things that should not be there. The words for `handle.rs`.

use super::handle::*;
use super::folk;
use super::hands::*;
use super::item::{self, How, *};
use super::med::Part;
use super::person::*;
use super::stage::*;
use crate::civ::style::PEOPLES;
use crate::rng::hash01;
use crate::world::props::{self, p, Fact, Prop, Use};
use glam::Vec3;

/// What such a thing passes for. One goes to switch off the lamp.
pub(super) fn disguise(q: &Prop) -> Vec<Verb> {
    vec![match q.kind {
        p::WARM_LAMP | p::SAC_LIGHT => Verb::SwitchOff,
        p::JOINTED_CHAIR | p::RESTRAINT => Verb::Sit,
        p::HUMMING_RADIO => Verb::Listen,
        p::SOFT_BOOK => Verb::Read,
        p::PULSE_CLOCK => Verb::Tell,
        p::AMBER_TAP | p::FEEDER => Verb::Drink,
        p::TOOTHED_DOLL => Verb::Play,
        p::RIB_BASKET | p::BREATHING_WARDROBE => Verb::Store,
        p::SPINE_STAND | p::HAND_HOOKS => Verb::Hang,
        p::WATCHING_MIRROR => Verb::Groom,
        p::VEINED_KETTLE => Verb::Brew,
        p::TAG_BIN | p::BONE_PILE => Verb::Rummage,
        p::COFFIN | p::CAGE | p::IRON_MAIDEN => Verb::Unhook,
        p::ALARM => Verb::Ring,
        _ => Verb::Look,
    }]
}

/// How far off, and which way.
fn way(from: Vec3, to: [f32; 2]) -> String {
    let d = Vec3::new(to[0] - from.x, 0.0, to[1] - from.z);
    let w = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((d.x.atan2(-d.z) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize];
    let l = d.length();
    if l < 60.0 { "here".into() } else if l < 950.0 { format!("{:.0} paces {w}", (l / 10.0).round() * 10.0) } else { format!("{:.1} km {w}", l / 1000.0) }
}

impl Stage {
    /// Something about it that is not what it was taken for.
    pub(super) fn dread(&mut self, v: Verb, q: &Prop) -> Then {
        let d = q.def();
        let Use::Dread(how) = d.what else { return Then::Nothing };
        let at = Vec3::from(q.pos) + Vec3::Y * (d.size[1] / 32.0 * 0.6).min(1.2);
        for (n, v) in serves(d.what) {
            self.me().need.add(n, v);
        }
        let m = self.me();
        m.mood.fear = (m.mood.fear + 0.1 + how * 0.35).min(1.0);
        self.events.push(Event::Sound { name: match q.kind { p::HUMMING_RADIO | p::PULSE_CLOCK | p::VEINED_KETTLE => "pulse", p::ALARM => "groan", p::RAVEN => "crow", p::CAGE | p::IRON_MAIDEN | p::RESTRAINT | p::HOOK => "chain", _ => "flesh" }, at, loud: 0.4 });
        self.start(q, 8.0);
        let say = |s: &str| Then::Say(s.to_string());
        let mut r = crate::rng::Rng::new(q.seed as u64 ^ 0xD4EAD);
        match q.kind {
            p::JOINTED_CHAIR | p::RESTRAINT => {
                self.nook = Some((q.kind, q.pos.into()));
                self.events.push(Event::Toast(if q.kind == p::RESTRAINT { "The straps know where your wrists are." } else { "It adjusts to you, one joint after the other. It has done this before." }.into()));
                Then::SitAt { at: q.pos.into(), yaw: q.yaw, h: props::rest_height(q.kind, q.culture, q.tier) }
            }
            p::WARM_LAMP => say("There is no switch. When you touch the shade it goes dark from the inside, and then opens again to see who that was."),
            p::SAC_LIGHT => say("You feel for the chain. What is in there turns over, and the light moves to where your hand is."),
            p::PULSE_CLOCK => {
                let beat = 58.0 + 60.0 * self.me().mood.arousal();
                Then::Say(format!("It says {}. It ticks {beat:.0} to the minute. You hold your wrist, and it is keeping yours.", self.soc.clock.clock()))
            }
            p::HUMMING_RADIO => {
                let v = self.some_of_them(3, &mut r);
                let v: Vec<String> = v.into_iter().map(|i| { let q = self.soc.p(i); format!("{}, {:.0} kilos", q.name(), 38.0 + 30.0 * q.fat + 34.0 * q.muscle) }).collect();
                Then::Say(format!("Between two stations somebody is reading a list. \"{}.\" Then the music.", v.join(". ")))
            }
            p::SOFT_BOOK => {
                let (title, text) = self.ledger_of_you();
                Then::OpenBook { title, text, key: None }
            }
            p::LISTENING_PICTURE => {
                let said = self.soc.people.iter().skip(1).filter(|a| a.town == self.soc.p(PLAYER).town || a.id == PLAYER).flat_map(|a| a.memory.iter().filter(|m| m.feel.abs() > 0.4)).nth(r.below(24));
                Then::Say(said.map_or("The eyes do not follow you. The ear does.".into(), |m| format!("You lean in. It leans in. \"{},\" it says, in the voice of somebody you know.", self.soc.tell(m))))
            }
            p::AMBER_TAP => {
                // it gives what is wanted, and takes note of what that was
                let m = self.me();
                let l = m.need.list();
                let low = (0..10).min_by(|a, b| l[*a].total_cmp(&l[*b])).unwrap_or(0);
                m.need.add(Needs::NAMES[low], 0.5);
                m.body.toxin += 0.08;
                m.mood.joy = (m.mood.joy + 0.3).min(1.0);
                self.events.push(Event::Sound { name: "drink", at, loud: 0.5 });
                Then::Say(format!("It tastes of whatever you were short of. It was {}. Now it is written down somewhere.", ["food", "water", "sleep", "that", "a bath", "company", "something to do", "comfort", "being safe", "a reason"][low]))
            }
            p::FEEDER => {
                let m = self.me();
                m.need.add("food", 0.35);
                m.need.add("water", 0.2);
                m.mood.shame = (m.mood.shame + 0.4).min(1.0);
                m.mood.disgust = (m.mood.disgust + 0.4).min(1.0);
                self.events.push(Event::Sound { name: "drink", at, loud: 0.5 });
                say("It finds your mouth before you have made up your mind. It knows how much you hold.")
            }
            p::TOOTHED_DOLL => {
                let (mut r2, m) = (self.rng.fork("doll"), self.me());
                let ph = m.pheno();
                m.body.strike(Part::HandL, How::Point, 4.0, 0.0, &ph.med, &mut r2);
                self.events.push(Event::Hurt { part: Part::HandL, force: 0.2 });
                say("They are real, and there are thirty-two. It has not been fed.")
            }
            p::RIB_BASKET | p::BREATHING_WARDROBE => {
                self.events.push(Event::Toast(if q.kind == p::RIB_BASKET { "It opens by itself, a little at a time, like somebody holding their breath." } else { "The doors go out, and in. The air from inside is warm, and has been used." }.into()));
                Then::OpenBox(match self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32) { Some((t, l)) => Box_::Lot(t, l), None => Box_::Chest(q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32) })
            }
            p::SPINE_STAND | p::HAND_HOOKS => say(if q.kind == p::SPINE_STAND { "It straightens to take your coat. You keep your coat." } else { "You hold out your hat. All of them reach for it. One has a ring on, and a white mark where another ring was." }),
            p::WATCHING_MIRROR => {
                self.events.push(Event::Toast("It is half a second late.".into()));
                Then::OpenMirror
            }
            p::VEINED_KETTLE => {
                let mut s = Stack::new(goods(p::TEACUP), 1);
                s.q = 4;
                self.give(s);
                say("You had not lit anything. It is already hot, and it pours for you, and it sighs.")
            }
            p::TAG_BIN => {
                let v = self.some_of_them(3, &mut r);
                let v: Vec<String> = v.into_iter().map(|i| self.soc.p(i).name()).collect();
                self.give(Stack::new(TAG, 1));
                Then::Say(format!("You turn over a handful. {}. Next to each of them is a date, and none of the dates has come yet.", folk::list(&v)))
            }
            p::BONE_PILE => {
                self.give(Stack::new(BONE, 2));
                say("Sorted by length, and by use. There is a space in the row, about as long as your forearm.")
            }
            p::COFFIN => {
                let place = self.soc.land.town_at(q.pos[0] as i32, q.pos[2] as i32).map_or(0, |t| t.place);
                let gone: Vec<Id> = self.soc.people.iter().skip(2).filter(|a| !a.alive() && a.town == place).map(|a| a.id).collect();
                if gone.is_empty() { say("Empty, and lined, and made to somebody's measure. You lie down beside it with your eyes. It is yours.") } else { let i = gone[r.below(gone.len())]; Then::Say(format!("{}. They have been washed, and combed, and there is something new in place of the left hand.", self.soc.p(i).name())) }
            }
            p::CAGE => say("It opens inwards. There is a drain, and a tap, and at the height of a mouth the bars are worn bright."),
            p::IRON_MAIDEN => say("The spikes have been filed down, all to one length, by somebody who knew to the hair how deep that is."),
            p::ALARM => {
                self.noises.push(Noise { at, loud: 45.0, by: PLAYER, dire: true, plea: Plea::None });
                self.gladden_stock(at);
                say("Everybody who has ever been in a shed stops, and turns, and begins to walk towards you.")
            }
            p::HOOK => say("Clean. It is always clean. It turns a little when there is no wind, to have its back to the wall."),
            p::SPECIMEN => say("It turns as far as it can. It has been told that somebody would come."),
            p::LIMB_CRATE => say("They are labelled by size. You read the labels until one of the hands closes."),
            p::PILLORY => say("The holes are for a neck and two wrists. They have been lined with felt, lately, by somebody who means to use it for a long time."),
            p::BRIDLE => say("A plate for the tongue, with the marks of teeth in it. Under it is stamped the size, and under that: one of six."),
            p::RAVEN => say("Stuffed, and stuffed well. It says a name, and it is not yours, and it looks at you until you answer to it."),
            p::CANOPIC => say("A liver, says the first. A stomach. Lungs. The fourth has your name on it, and the seal is wet."),
            p::SCARECROW => say("The coat is a good one. The birds sit all along the arms of it, and wait for it to go on."),
            p::GROWING_RUG => say("The pattern was a border, yesterday. You lift your foot, and there is hair on the sole of it, holding on."),
            _ => match v {
                Verb::Look => Then::Say(format!("The {}. You wish you had not looked so closely.", d.name)),
                _ => Then::Nothing,
            },
        }
    }
    /// So many of the people of this place.
    fn some_of_them(&self, n: usize, r: &mut crate::rng::Rng) -> Vec<Id> {
        let c = self.you.pos;
        let t = self.soc.land.town_at(c.x as i32, c.z as i32).map_or(self.soc.p(PLAYER).town, |t| t.place);
        let f: Vec<Id> = self.soc.towns[t as usize].folk.iter().copied().filter(|i| self.soc.p(*i).adult(&self.soc.clock)).collect();
        (0..n.min(f.len())).map(|_| f[r.below(f.len())]).collect()
    }
    fn gladden_stock(&mut self, at: Vec3) {
        for i in 0..self.live.len() {
            let Some(id) = self.live[i].as_ref().filter(|a| (a.pos - at).length() < 40.0).map(|a| a.id) else { continue };
            let bred = self.soc.p(id).role == Role::Stock;
            if let Some(a) = &mut self.live[i] {
                a.feel("fear", if bred { 0.8 } else { 0.4 });
                if bred && a.react.is_none() {
                    a.plan.push_front(super::live::Step::Go { to: at, ok: 2.5, pace: super::live::Pace::Walk });
                    a.t = 0.0;
                }
            }
        }
    }
    /// A page about whoever is reading it.
    fn ledger_of_you(&self) -> (String, String) {
        let q = self.soc.p(PLAYER);
        let b = &q.body;
        let kilos = 38.0 + 30.0 * q.fat + 34.0 * q.muscle;
        let l = q.need.list();
        let low = (0..10).min_by(|a, b| l[*a].total_cmp(&l[*b])).unwrap_or(0);
        let friend = q.ties.iter().filter(|t| self.soc.p(t.who).alive()).max_by(|a, b| (a.like + a.love).total_cmp(&(b.like + b.love))).map(|t| self.soc.p(t.who).given.clone());
        let text = format!(
            "The cover gives under your thumb and is slow to come back.\n\n{}. {}.\n\nLive weight: {kilos:.1}. Fat: {:.0} parts in a hundred. Blood: {:.1} litres of a possible 5.0.\nMarks: {}.\nSleeps badly in the third hour. Can be led by: {}.\n{}\nCondition: {}.\n\nTo be brought in when the leaves are down.\n\nThe next page is not finished yet. The ink on it is still moving.",
            q.name(),
            q.role.title(),
            q.fat * 100.0,
            b.blood * 5.0,
            if b.scars.is_empty() && b.wounds.is_empty() { "none, so far".into() } else { (b.scars.len() + b.wounds.len()).to_string() },
            Needs::NAMES[low],
            friend.map_or("Will not be missed.".into(), |f| format!("Will be missed by {f}, who is on page {}.", 40 + q.town * 3)),
            if b.health() > 90.0 { "good" } else if b.health() > 60.0 { "fair" } else { "to be fed up" },
        );
        ("Untitled, and warm".into(), text)
    }

    // ------------------------------------------------------------- read, played, read off

    /// What is written on something.
    pub(super) fn written_on(&mut self, q: &Prop) -> (String, String) {
        let town = self.soc.land.town_at(q.pos[0] as i32, q.pos[2] as i32).map(|t| t.place);
        let place = |s: &Stage| town.map_or("nowhere in particular".to_string(), |t| s.soc.land.history.places[t as usize].name.clone());
        let me = Vec3::from(q.pos);
        let near = |s: &Stage, n: usize| {
            let mut v: Vec<(f32, String)> = s.soc.land.history.places.iter().map(|p| { let to = [p.x as f32, p.z as f32]; ((to[0] - me.x).hypot(to[1] - me.z), format!("{}, {}, {}", p.name, PEOPLES[p.culture as usize % PEOPLES.len()], way(me, to))) }).filter(|v| v.0 > 60.0).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().take(n).map(|v| v.1).collect::<Vec<_>>()
        };
        match q.kind {
            p::SIGNPOST | p::ROAD_SIGN => {
                let here = self.soc.address(q.pos, 12.0);
                ("The signpost".into(), if here.is_empty() { near(self, 4).join("\n") } else { format!("You are {here}.\n\n{}", near(self, 4).join("\n")) })
            }
            p::GLOBE | p::ATLAS => (if q.kind == p::GLOBE { "The globe" } else { "An atlas" }.into(), format!("You put your finger on {}, and look what lies about it.\n\n{}\n\nSomebody has drawn small circles round eleven of the towns, in red. {}", place(self), near(self, 9).join("\n"), "You cannot find what they have in common.")),
            p::HANG_SIGN | p::MENU_BOARD | p::PRICE_SLATE => {
                let lot = self.soc.land.lot_at(q.pos[0] as i32, q.pos[2] as i32);
                let firm = lot.and_then(|l| self.soc.lots.get(&l));
                let list: Vec<String> = firm.map(|f| f.stock.iter().take(9).map(|s| format!("{}, {:.1}", s.name(), s.def().value * 1.3)).collect()).unwrap_or_default();
                (firm.map_or("A sign".into(), |f| f.name.clone()), if list.is_empty() { "There is nothing today.".into() } else { format!("{}\n\nAsk about the meat.", list.join("\n")) })
            }
            p::TOMBSTONE => {
                let gone: Vec<&Person> = self.soc.people.iter().skip(2).filter(|a| !a.alive() && town.is_none_or(|t| a.town == t)).collect();
                let text = match gone.get(q.seed as usize % gone.len().max(1)) {
                    Some(a) => format!("{}\n\n{} years.\n\n{}", a.name(), a.age(&self.soc.clock) as i32, ["The earth is not as flat as it should be.", "Somebody still comes. The flowers are from this week.", "The stone has been put back a hand's breadth from where it was."][q.seed as usize % 3]),
                    None => "The name has been taken off, carefully, with a chisel. The dates have been left.".into(),
                };
                ("A gravestone".into(), text)
            }
            p::BLACKBOARD | p::WHITEBOARD => ("On the board".into(), ["Seven nines are sixty-three.\nSeven tens are seventy.\n\nWho moved the map?\nNobody moved the map.", "Today:\n\nThe rivers of the south.\nHow a bell is cast.\nWhat to do when you hear one.", "Please leave this up.\n\nPlease leave this up.\n\nIT IS NOT A LIFT."][q.seed as usize % 3].into()),
            p::DATA_SLATE => {
                let c = &self.soc;
                ("A slate, unlocked".into(), town.map_or("No signal out here. It has been looking for one for a long time.".into(), |t| format!("{}\n\nResidents: {}\nAsleep: {}\nWithout a post: {}\nOverdue: 1\n\nThe last line is highlighted, and it has your photograph.", place(self), c.towns[t as usize].folk.len(), c.towns[t as usize].folk.iter().filter(|i| c.errands[**i as usize].as_ref().is_some_and(|e| e.goal == super::mind::Goal::Sleep)).count(), c.towns[t as usize].folk.iter().filter(|i| c.p(**i).post.is_none()).count())))
            }
            p::ALMANAC => {
                let c = self.soc.clock;
                ("The almanac".into(), format!("{}, {}.\n\n{}", c.date(), c.season_name(), "Sow above the ground when the moon grows, and below it when she shrinks.\nDo not cut hair on Ashday.\nIf the hens are quiet, count them.\nIf the hens are quiet and the number is right, look up."))
            }
            p::DIARY => {
                let v = self.soc.towns.get(town.unwrap_or(0) as usize).map(|t| &t.folk).filter(|f| !f.is_empty()).map(|f| f[q.seed as usize % f.len()]);
                match v.map(|i| self.soc.p(i)) {
                    Some(a) => (format!("{}'s diary", a.given), a.memory.iter().rev().take(5).map(|m| format!("{}.", self.soc.tell(m))).chain([format!("I want {}. I have not told anybody.", a.dream)]).collect::<Vec<_>>().join("\n\n")),
                    None => ("A diary".into(), "Every page says the same: Nothing today.".into()),
                }
            }
            _ => self.page(q.seed, q.kind).unwrap_or_else(|| self.text_of(q.seed, q.kind)),
        }
    }

    /// How it came out.
    pub(super) fn game(&mut self, q: &Prop) -> String {
        let wits = self.soc.p(PLAYER).skill(Skill::Science);
        let r = &mut self.rng;
        let die = |r: &mut crate::rng::Rng| 1 + r.below(6);
        match q.kind {
            p::DICE_CUP | p::KNUCKLEBONES => {
                let (a, b) = (die(r), die(r));
                match (a, b) { (1, 1) => "Two ones. They look at you.".into(), (a, b) if a == b => format!("A pair of {}s.", ["one", "two", "three", "four", "five", "six"][a - 1]), (a, b) if a + b == 7 => "Seven. That is luck, or it used to be.".into(), (a, b) => format!("{a} and {b}. Once more, then you will stop.") }
            }
            p::CARDS | p::CARD_TABLE => {
                const V: [&str; 13] = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "knave", "queen", "king", "ace"];
                const S: [&str; 4] = ["cups", "knives", "keys", "teeth"];
                let (a, b) = (r.below(13), r.below(13));
                format!("You draw the {} of {}, and for the house the {} of {}. {}", V[a], S[r.below(4)], V[b], S[r.below(4)], if a > b { "You would have won." } else if a == b { "Nobody wins." } else { "The house does." })
            }
            p::SLOTS => {
                if self.me().coins < 1.0 {
                    return "It wants a coin. You have none left, and it knew that.".into();
                }
                self.me().coins -= 1.0;
                let v = [self.rng.below(5), self.rng.below(5), self.rng.below(5)];
                const F: [&str; 5] = ["cherry", "bell", "eye", "tooth", "bar"];
                let win = if v[0] == v[1] && v[1] == v[2] { [12.0, 20.0, 30.0, 8.0, 40.0][v[0]] } else if v[0] == v[1] || v[1] == v[2] { 1.0 } else { 0.0 };
                self.me().coins += win;
                let line = format!("{}, {}, {}.", capital(F[v[0]]), F[v[1]], F[v[2]]);
                if win > 1.0 { self.events.push(Event::Sound { name: "coin", at: q.pos.into(), loud: 1.0 }); format!("{line} It coughs up {win:.0}. Everybody turns round.") } else if win > 0.0 { format!("{line} You have your coin back.") } else { format!("{line} It thanks you.") }
            }
            p::CHESS | p::IVORY_CHESS | p::GO_BOARD | p::BACKGAMMON | p::BONE_GAME => {
                let won = r.chance(0.35 + 0.5 * wits);
                self.me().practise(Skill::Science, 0.3);
                if won { "You play both sides, and win. The other side takes it well.".into() } else { ["You move. When you look again, so has it.", "Somebody left this in the middle of a game. You see why: there is only one move, and it is a bad one.", "You lose to yourself, which takes some doing."][self.rng.below(3)].into() }
            }
            p::ARCADE | p::HANDHELD | p::DIVE_COUCH => {
                let best = 4000 + (hash01(q.seed as u64, &[71]) * 9000.0) as i32;
                let mine = (r.range(1500.0, 9000.0) * (1.0 + 0.5 * wits)) as i32 / 10 * 10;
                let who = ["AAA", "HUS", "MUM", "YOU"][q.seed as usize % 4];
                if mine > best { format!("{mine}. A new high score. It asks for three letters, and fills them in itself.") } else { format!("{mine}. The best is {best}, by {who}.") }
            }
            p::TV | p::SCREEN_WALL => {
                let n = self.soc.notable.iter().rev().take(6).map(|n| n.text.clone()).collect::<Vec<_>>();
                if n.is_empty() || r.chance(0.3) { ["A woman is cooking something. She does not say what. The audience claps.", "The weather. The woman in front of the map does not blink, and then does, as if somebody had told her to.", "An advertisement for a holiday by the sea. All the families are the same family."][r.below(3)].into() } else { format!("The news. {}. And now, for the children.", n[r.below(n.len())]) }
            }
            p::POOL_TABLE => { let n = r.below(4); format!("You sink {}.", ["none, and tear the cloth a little", "one", "two, one of them on purpose", "three running"][n]) }
            p::SWING | p::SLIDE | p::ROCKING_HORSE => "For a moment your stomach is eight years old.".into(),
            p::DOLLS_HOUSE => "Every room is as it should be. There is one more bed than there are dolls.".into(),
            p::MARIONETTE => "You lift one string, and it lifts the other hand by itself, to be polite.".into(),
            p::CLOCKWORK_BEETLE => "It walks to the edge, stops, feels the drop with one leg, and comes back to you.".into(),
            p::SHIPS_WHEEL => "It goes hard over and answers to nothing. Something in the wall goes hard over too.".into(),
            p::CLICK_CLACK => "Five go in. You count them again. Five.".into(),
            p::RAG_DOLL => "It has been loved until there is no face left.".into(),
            p::TIN_SOLDIERS => "You set them up in two lines. By and by it is clear who is going to win.".into(),
            _ => "You had forgotten that one could just do this.".into(),
        }
    }

    pub(super) fn exertion(&mut self, q: &Prop) -> String {
        let k = self.soc.p(PLAYER).skill(match q.def().what { Use::Train(s) => s, _ => Skill::Endure });
        match q.kind {
            p::TARGET => {
                let hits = (0..3).filter(|_| self.rng.chance(0.2 + 0.7 * k)).count();
                ["Three in the straw behind it. The straw is used to it.", "One on the paper.", "Two in the red, and one that you will look for later.", "Three in the gold. Nobody saw."][hits].into()
            }
            p::PUNCHBAG => "It takes it, and comes back for more. It is heavier than sand.".into(),
            p::WEIGHTS => format!("{:.0} kilos, {} times. Your arms are somebody else's until this evening.", 20.0 + 70.0 * k, 5 + (k * 9.0) as i32),
            p::TREADMILL => format!("{:.1} kilometres, and you are where you were.", 1.0 + 4.0 * k),
            _ => "You find a muscle that you had not been told about.".into(),
        }
    }

    /// What one learns by looking through it.
    pub(super) fn studied(&mut self, q: &Prop) -> String {
        let c = self.soc.clock;
        match q.kind {
            p::TELESCOPE => {
                if c.is_night() && self.you.sky.cloud < 0.6 {
                    ["The moon, near enough to be afraid of. There are lines on it, and they are straight.", "Four small lights in a row beside a large one. While you watch, one of them goes behind it, and does not come out.", "A star that is two stars. They are falling round each other, and have been since before there was anybody."][(c.day() as usize + q.seed as usize) % 3].into()
                } else if c.is_night() {
                    "Cloud, enormous, and lit from underneath by something that is not the town.".into()
                } else {
                    "By day one can see as far as the next hill but one. Somebody there has one of these too, and it is pointing here.".into()
                }
            }
            p::MICROSCOPE => {
                let b = &self.soc.p(PLAYER).body;
                if b.ill > 0.1 { format!("A drop of your own. There are more of them than there are of you: {}.", if b.illness.is_empty() { "something without a name".into() } else { b.illness.clone() }) } else if b.toxin > 0.1 { "A drop of your own. Between the cells there are small bright crystals, very regular, that were not in the book.".into() } else { "A drop of your own. Thousands of them, round and busy, none of them knowing about you.".into() }
            }
            p::HOLO_TABLE => {
                let p0 = self.you.pos;
                self.soc.land.town_at(p0.x as i32, p0.z as i32).map_or("It draws the country round about, and in the middle of it a small light, and that is you.".into(), |t| { let f = &self.soc.towns[t.place as usize].folk; format!("It builds {} in light. {} people, each a point. {} of them are moving. You cannot find your own.", self.soc.land.history.places[t.place as usize].name, f.len(), f.iter().filter(|i| self.soc.errands[**i as usize].as_ref().is_some_and(|e| e.arrive > c.t)).count()) })
            }
            p::ORRERY => format!("You set it to {}. Everything is where it is outside. There is one arm more than there are worlds, with nothing on the end of it.", c.date()),
            p::CHART_TABLE => {
                let me = self.you.pos;
                let mut v: Vec<(f32, String)> = self.soc.land.history.places.iter().map(|p| ((p.x as f32 - me.x).hypot(p.z as f32 - me.z), format!("{}, {}", p.name, way(me, [p.x as f32, p.z as f32])))).filter(|v| v.0 > 60.0).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                format!("You walk the dividers over it. {}.", v.into_iter().take(3).map(|v| v.1).collect::<Vec<_>>().join("; "))
            }
            _ => "You know a little more than you did, and it does not help you sleep.".into(),
        }
    }

    pub(super) fn read_off(&mut self, f: Fact, q: &Prop) -> String {
        let c = self.soc.clock;
        let s = self.you.sky;
        let from = |w: glam::Vec2| ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][(((-w.x).atan2(w.y) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize];
        match f {
            Fact::Hour => match q.kind {
                p::HOURGLASS => format!("You turn it over. It is about {} o'clock.", c.hour().round() as i32),
                p::CANDLE_CLOCK => format!("It has burned down to {}.", ["midnight", "the third hour", "dawn", "mid-morning", "noon", "mid-afternoon", "dusk", "the ninth hour"][(c.hour() / 3.0) as usize % 8]),
                _ => format!("{}. {}.", c.clock(), capital(&c.date())),
            },
            Fact::Weather => {
                let ahead = if s.front > 0.35 { "It is falling: there is worse behind it" } else if s.cloud < 0.3 { "It is high, and steady" } else { "It is not saying" };
                format!("{}, {:.0} degrees, the wind {:.0} metres a second out of the {}. {ahead}.", capital(s.describe()), s.temp, s.wind.length(), from(s.wind))
            }
            Fact::Way => {
                let me = self.you.pos;
                let near = self.soc.land.history.places.iter().map(|p| ((p.x as f32 - me.x).hypot(p.z as f32 - me.z), p)).filter(|v| v.0 > 60.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| format!("{} lies {}", v.1.name, way(me, [v.1.x as f32, v.1.z as f32])));
                match q.kind {
                    p::VANE => format!("The wind is out of the {}. The cock looks into it, and past it.", from(s.wind)),
                    _ => format!("You stand at {:.0} east, {:.0} south. {}.", me.x, me.z, near.unwrap_or("There is nothing else on it".into())),
                }
            }
            Fact::Air => {
                let deep = self.you.pos.y;
                if deep < 34.0 { "It has fluffed itself up and shut its eyes. You would do well to go up.".into() } else if deep < 52.0 { "It sings, but only half of it. The air is thin down here.".into() } else { "It puts its head on one side. You are both still alive.".into() }
            }
            Fact::Depth => format!("{:.0} metres, by the line.", (64.0 - self.you.pos.y).max(0.0)),
        }
    }

    pub(super) fn weighed(&mut self) -> String {
        let Some(s) = self.in_hand().cloned() else { return "The pans hang level. You put your hand in one of them, and then take it out again.".into() };
        let town = self.soc.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map(|t| t.place as usize);
        let price = town.map(|t| self.soc.towns[t].market.price(s.id) * s.n as f32);
        let kilos = s.def().weight * s.n as f32;
        format!("{}: {}{}.", capital(&item::some(s.n, &s.name())), if kilos >= 1.0 { format!("{kilos:.1} kilos") } else { format!("{:.0} grams", kilos * 1000.0) }, price.map_or(String::new(), |v| format!(", and worth {v:.1} here today")))
    }

    pub(super) fn answer(&mut self, q: &Prop) -> String {
        let n = self.rng.below(4);
        let own = match q.kind {
            p::NEON_SHRINE => "It thanks you for your prayer, number four million and eleven.",
            p::RELIQUARY => "A finger bone, in gold. It points at whoever is kneeling.",
            p::TRIPTYCH => "The saints look up. In the third panel, very small, somebody is looking out.",
            p::KAMIDANA => "You clap twice. Something in the rafters settles down to listen.",
            p::OFFERING => "What was put here yesterday is gone. There are no crumbs.",
            p::SUN_DISC => "It is warm on the side that faces the wall.",
            _ => "The wood is worn into two hollows. Your knees fit them.",
        };
        [own, "Nothing answers. It is a particular sort of nothing.", "You say the names. It takes longer than last year.", own][n].into()
    }

    /// What one sees who takes the trouble to look.
    pub(super) fn closely(&mut self, q: &Prop) -> String {
        let d = q.def();
        let c = PEOPLES[q.culture as usize % PEOPLES.len()];
        let h = |k: i64| hash01(q.seed as u64, &[k, 311]);
        let owner = self.whose(q);
        match q.kind {
            p::FAMILY_PICTURES | p::PAINTING | p::GILT_PICTURE | p::MINIATURE | p::LOCKET => {
                let kin = self.soc.p(if owner != 0 { owner } else { PLAYER });
                let v: Vec<String> = kin.ties.iter().filter(|t| matches!(t.kin, Kin::Parent | Kin::Child | Kin::Sibling | Kin::Spouse)).map(|t| self.soc.p(t.who).given.clone()).take(3).collect();
                if q.kind == p::PAINTING && h(1) < 0.6 || v.is_empty() {
                    return ["A road, and evening. There are more shadows on it than people.", "A field in summer. Somebody has painted over something in the corner, twice.", "The sea, by somebody who had only been told about it."][(h(2) * 3.0) as usize % 3].into();
                }
                format!("{}. They are standing very close together, and not one of them is looking at whoever held the brush.", capital(&folk::list(&v)))
            }
            p::VASE | p::POT_PLANT | p::WEED_TIN | p::HERB_POTS | p::REED_URN | p::ORANGE_TREE | p::BONSAI => ["It has been watered today.", "One leaf has gone, and it has put out two for it.", "It has turned itself towards the door."][(h(3) * 3.0) as usize % 3].into(),
            p::STATUE | p::BUST | p::FIGUREHEAD => ["Somebody famous here, for something nobody will quite say.", "The hands are very good. They were done from the life, and the life was not asked.", "The nose has been rubbed bright, for luck. Whose, it does not say."][(h(4) * 3.0) as usize % 3].into(),
            p::ARMOUR => "Empty. You lift the visor to be sure, and it is a while before you let it down again.".into(),
            p::GOLD_BARS => format!("{:.0} kilos, stamped, and not one of the stamps is from here.", 60.0 + h(5) * 90.0),
            p::TROPHY => format!("Second prize, it says, {}.", self.soc.clock.year() - 2 - (h(6) * 30.0) as i64),
            p::DARUMA => "One eye is painted in. The other waits until somebody gets what they wanted.".into(),
            p::GEODE => "Outside, a stone. Inside, all of this, in the dark, for nobody.".into(),
            p::SHIP_IN_BOTTLE => "The rigging is hair. The crew is on deck, all of them, looking up at the cork.".into(),
            p::SCRIMSHAW => "Someone had two years at sea, and a needle, and a woman's face to remember. It gets less like a face.".into(),
            p::LOCK_OF_HAIR => "Tied with thread, and dated. It is still growing, a very little; one would have to measure.".into(),
            p::LUCKY_COIN => "Worn smooth. Whoever it was lucky for has let it go.".into(),
            p::SCARAB => "It has a name cut under it, and the name has been cut out.".into(),
            p::CORN_DOLLY => "The last sheaf, made into somebody. She must be kept until the next one.".into(),
            p::TOKONOMA | p::BYOBU | p::SHRINE_HANGING | p::TAPESTRY | p::BANNER | p::HERALDIC_SCREEN => format!("The hunt, as {c} tell it. It goes from the right to the left, and the ones at the left are running on two legs."),
            _ => {
                let made = ["made to be mended", "made to last, and it has", "good work, and somebody was proud of it", "finer than it needs to be"][(q.tier.min(4) as usize).saturating_sub(1)];
                let mark = ["There is a maker's mark on the back, and under it a small count of days.", "Somebody has scratched a height into it, and an age, and then no more of them.", "It has been turned to hide a stain.", "It is dusted on the side one can see."][(h(7) * 4.0) as usize % 4];
                format!("{} of {c}, {made}. {mark}", capital(&item::some(1, d.name)))
            }
        }
    }
}
