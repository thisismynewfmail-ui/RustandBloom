//! What the screens need of other people's minds: speaking freely, offers, the board,
//! the handset, and a look at the machinery behind it.

use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_core::life::board::{How, Task};
use bloom_core::life::beast;
use bloom_core::life::item::{self, *};
use bloom_core::life::person::{Id, *};
use bloom_core::life::society::Society;
use bloom_core::life::talk::{self, Ask, Choice, Parley};
use bloom_core::llm::tools::Message;
use bloom_core::llm::wire::Dial;
use godot::prelude::*;

pub fn dial(d: &VarDictionary) -> Dial {
    let text = |k: &str| d.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
    let num = |k: &str, or: f64| d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).unwrap_or(or);
    let o = Dial::default();
    let url = text("url");
    Dial {
        url: if url.trim().is_empty() { o.url } else { url.trim().to_string() },
        key: text("key"),
        model: text("model"),
        context: num("context", 8192.0) as u32,
        most: num("max", 400.0) as u32,
        temp: num("temp", 0.8) as f32,
        top_p: num("top_p", 0.95) as f32,
        top_k: num("top_k", 40.0) as i32,
        min_p: num("min_p", 0.05) as f32,
        repeat: num("repeat", 1.05) as f32,
        think: num("think", 0.0) as u8,
        abreast: num("abreast", 2.0) as u8,
    }
}

/// Things that go by the world's rules whoever is doing the talking. (A promise to one of those who were made is one, and so is the
/// switch at the back of its neck; whether it comes along is not. Whose a head was that is held out is known or it is not, and to whom it goes as well.)
fn fixed(a: Ask) -> bool {
    matches!(a, Ask::Mend | Ask::Return | Ask::Face | Ask::WhoseWas | Ask::GiveBack | Ask::Fit | Ask::Off | Ask::Wake | Ask::Quiet | Ask::Free | Ask::Buy | Ask::Set | Ask::SellOne | Ask::Trade | Ask::Wares | Ask::Gift | Ask::Rest | Ask::Tithe | Ask::Heal | Ask::Pay | Ask::Bye | Ask::Part | Ask::Child | Ask::Leave | Ask::Hire | Ask::Stow | Ask::Mark | Ask::Sit | Ask::Carry | Ask::Show | Ask::Advice | Ask::PartWith | Ask::Best | Ask::Haggle | Ask::Deal)
}

fn sheet(s: &Society, n: &bloom_core::life::board::Notice) -> VarDictionary {
    let me = n.taker == PLAYER;
    let ready = me && (s.done(n) || matches!(n.task, Task::Deliver { .. }) && s.p(PLAYER).bag.iter().any(|x| x.data == n.id));
    vdict! {
        "id" => n.id as i64, "terms" => n.terms(s).as_str(), "text" => n.text.as_str(), "pay" => n.pay, "by" => s.p(n.by).name().as_str(), "who" => n.by as i64, "taken" => n.taker != 0, "mine" => me,
        "town" => s.land.history.places[n.town as usize].name.as_str(), "ready" => ready && !matches!(n.task, Task::Deliver { .. }), "days" => ((n.until - s.clock.t) / bloom_core::time::DAY) as f32,
        "kind" => match n.task { Task::Fetch { .. } => "fetch", Task::Deliver { .. } => "letter", Task::Hunt { .. } => "hunt", Task::Rescue { .. } => "rescue", Task::Scout { .. } => "scout", Task::Work { .. } => "work", Task::Favour => "favour", Task::Return { .. } => "rescue", Task::Sale { .. } => "sale" },
        "asked" => n.by == PLAYER,
    }
}

/// Something written, for the screen that shows it.
pub fn leaf(g: &bloom_core::life::pen::Page) -> VarDictionary {
    vdict! { "title" => g.title.as_str(), "text" => g.text.as_str(), "paper" => g.paper.text(), "sign" => g.paper.sign(), "hand" => g.hand.as_str(), "due" => false }
}

impl BloomWorld {
    /// A choice from the list, or anything else, put to whoever is being spoken to.
    pub fn put(&mut self, p: &mut Parley, c: Option<Choice>, words: Option<String>) {
        let Some(sim) = self.sim.clone() else { return };
        let mut st = sim.stage.lock();
        let st = &mut *st;
        if let Some(Ask::Does(k)) = c.as_ref().map(|c| c.ask) {
            // (that is not talk: the window shuts, and it does it)
            p.acts.push(talk::Upshot::Droid(bloom_core::life::coax::Come::Does(k)));
            p.over = true;
            return;
        }
        let mut r = st.rng.fork("answer");
        // (it finds words for everybody, if it has been told to; and for whoever has it for a mind in any case)
        let up = st.brain.speaks_for(p.with);
        match (c, words) {
            // their own mind answers, and decides
            (Some(c), _) if up && st.brain.agents.on(p.with) && !fixed(c.ask) => {
                p.said.push((true, c.text));
                p.used.push(c.ask);
                st.ask_mind(p, None);
            }
            (Some(c), _) => {
                p.say(&mut st.soc, &c, &mut r);
                if up {
                    // settled already; the model finds the words
                    if let Some((false, t)) = p.said.pop() {
                        p.fallback = Some(t.clone());
                        if !st.ask_mind(p, Some(&t)) {
                            p.said.push((false, t));
                        }
                    }
                }
            }
            (None, Some(w)) => {
                p.said.push((true, w));
                if !up || !st.ask_mind(p, None) {
                    // whoever is about to use their fists does not talk of the weather
                    let angry = p.hostile && !p.calmed;
                    let x = if st.soc.p(p.with).made() && !angry {
                        p.at_a_loss(&st.soc, &mut r)
                    } else {
                        let t = if angry { talk::Topic::Threat } else { talk::reply(&st.soc, p.with, PLAYER, &talk::Topic::Small, &mut r) };
                        talk::line(&st.soc, p.with, PLAYER, &t, &mut r)
                    };
                    p.said.push((false, x));
                }
            }
            _ => {}
        }
    }

    /// What has come of the talk so far, done to the world and handed to the screen.
    pub fn after(&mut self, mut p: Parley) -> VarDictionary {
        let id = p.with;
        let acts = std::mem::take(&mut p.acts);
        let gift = p.used.last() == Some(&Ask::Gift);
        self.stage(|st| st.jot(&mut p));
        self.stage_scene(id, if p.waiting { 0.0 } else { p.said.last().filter(|s| !s.0).map_or(0.0, |s| s.1.len() as f32 * 0.052) });
        self.play.parley = Some(p);
        let extra = self.upshot(id, acts);
        let mut d = self.talk_now();
        d.extend_dictionary(&extra, true);
        d.set("gift", gift);
        d
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Whom to ask, how, and how far to let it go: whether it finds words for people (`on`), and whether it is asked before councils and companies decide things (`all`).
    /// Whose mind it is altogether is another matter, and is switched for each of them (`true_llm`).
    #[func]
    fn mind_set(&self, d: VarDictionary) {
        let yes = |k: &str| d.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
        let (on, counsel, to) = (yes("on"), yes("all"), dial(&d));
        self.stage(|st| st.brain.set(on, counsel, to));
    }

    /// How it is getting on.
    #[func]
    fn mind_state(&self) -> VarDictionary {
        self.stage(|st| {
            let b = &mut st.brain;
            let (busy, queued) = b.load();
            let log: VarArray = b.log.iter().take(14).map(|l| vdict! { "what" => l.what.as_str(), "came" => l.came.as_str(), "secs" => l.secs, "used" => l.used.0 as i64 + l.used.1 as i64 }.to_variant()).collect();
            let trouble = b.trouble.take();
            // what somebody was asked before it was done, what they said, and how far that moved the scale
            let s = &st.soc;
            let asked: VarArray = s.ear.verdicts.iter().take(6).map(|v| {
                let ways: VarArray = v.ways.iter().map(|w| vdict! { "text" => w.0.as_str(), "own" => w.1, "moved" => w.2 }.to_variant()).collect();
                vdict! { "about" => v.about.as_str(), "who" => if v.who > 0 { s.p(v.who).given.as_str() } else { "" }, "said" => v.said.as_str(), "done" => v.done.as_str(), "ways" => &ways, "ago" => (s.clock.t - v.t) as f32 }.to_variant()
            }).collect();
            let open: PackedStringArray = s.ear.asked.iter().map(|q| GString::from(&q.about)).collect::<Vec<_>>().into();
            vdict! { "on" => b.on, "all" => b.counsel, "minds" => b.agents.all.values().filter(|a| a.conf.on && a.mind.ended.is_none()).count() as i64, "up" => b.awake(), "busy" => busy as i64, "queued" => queued as i64, "quiet" => b.quiet, "in" => b.used.0 as i64, "out" => b.used.1 as i64, "log" => &log, "asked" => &asked, "open" => &open, "trouble" => trouble.unwrap_or_default().as_str() }
        })
        .unwrap_or_default()
    }

    /// Say anything at all.
    #[func]
    fn talk_type(&mut self, words: GString) -> VarDictionary {
        let Some(mut p) = self.play.parley.take() else { return VarDictionary::new() };
        let w = words.to_string().trim().chars().take(600).collect::<String>();
        if w.is_empty() || p.waiting || p.over {
            self.play.parley = Some(p);
            return self.talk_now();
        }
        // plain words for things the world already knows how to do
        let c = self.stage(|st| {
            let only = !st.brain.speaks_for(p.with);
            p.plainly(&st.soc, &w).filter(|c| only || fixed(c.ask)).map(|c| Choice { text: w.clone(), ..c })
        }).flatten();
        self.put(&mut p, c, Some(w));
        self.after(p)
    }

    /// Has the answer come? Empty until it has.
    #[func]
    fn talk_poll(&mut self) -> VarDictionary {
        let Some(mut p) = self.play.parley.take() else { return VarDictionary::new() };
        if !p.waiting || !self.stage(|st| st.hear_mind(&mut p)).unwrap_or(true) {
            self.play.parley = Some(p);
            return VarDictionary::new();
        }
        self.after(p)
    }

    /// What people have put to the player and still wait on; from one of them, or all.
    #[func]
    fn offers(&self, from: i64) -> VarArray {
        self.stage(|st| {
            let now = st.soc.clock.t;
            st.offers.retain(|o| now - o.when < bloom_core::time::DAY * 2.0);
            st.offers.iter().filter(|o| from == 0 || o.from == from as Id).map(|o| {
                let n = &st.soc.p(o.from).given;
                // (the very one that would change hands, if it is one in particular)
                let own = st.soc.p(if o.sells { o.from } else { PLAYER }).bag.iter().find(|s| s.id == o.item && s.piece.is_some());
                let text = match st.soc.notice(o.work) {
                    Some(w) => format!("{n} asks: {} ({:.0} coins)", w.terms(&st.soc), w.pay),
                    None => format!("{n} would {} {} for {:.0} coins", if o.sells { "sell you" } else { "buy" }, o.what(), o.price),
                };
                let mut it = if o.work == 0 { own.map_or_else(|| stack_dict(&Stack::new(o.item, o.n)), stack_dict) } else { VarDictionary::new() };
                if o.work == 0 {
                    it.set("price", o.price);
                }
                vdict! { "id" => o.id as i64, "from" => o.from as i64, "text" => text.as_str(), "item" => &it, "work" => o.work != 0 }.to_variant()
            }).collect()
        })
        .unwrap_or_default()
    }
    #[func]
    fn answer_offer(&self, id: i64, yes: bool) -> GString {
        self.stage(|st| st.settle_offer(id as u32, yes)).map_or(GString::new(), |r| GString::from(&match r { Ok(s) | Err(s) => s }))
    }

    /// What is pinned up where the player stands, and what they have said they will do.
    #[func]
    fn board(&self) -> VarDictionary {
        let here = self.here();
        self.stage(|st| {
            let s = &st.soc;
            let v = s.notices_for(PLAYER, here);
            let open: VarArray = v.iter().filter(|n| n.taker == 0 && n.to == 0).map(|n| sheet(s, n).to_variant()).collect();
            let mine: VarArray = v.iter().filter(|n| n.taker == PLAYER).map(|n| sheet(s, n).to_variant()).collect();
            let asked: VarArray = s.notices.iter().filter(|n| n.by == PLAYER).map(|n| sheet(s, n).to_variant()).collect();
            let news: PackedStringArray = here.map(|t| s.towns[t as usize].news.iter().rev().take(6).map(|n| GString::from(&n.text)).collect::<Vec<_>>()).unwrap_or_default().into();
            // what else hangs there: letters for the player, and what is for everybody to read
            let card = |l: &bloom_core::life::post::Leaf| vdict! { "id" => l.id as i64, "title" => l.page.title.as_str(), "text" => l.page.text.as_str(), "paper" => l.page.paper.text(), "sign" => l.page.paper.sign(), "by" => l.page.hand.as_str(), "read" => l.read, "days" => ((s.clock.t - l.page.when) / bloom_core::time::DAY) as f32 }.to_variant();
            let letters: VarArray = here.map(|t| s.letters_for_you(t).map(card).collect()).unwrap_or_default();
            let pinned: VarArray = here.map(|t| s.on_board(t).take(8).map(card).collect()).unwrap_or_default();
            vdict! { "letters" => &letters, "pinned" => &pinned, "town" => here.map_or("", |t| s.land.history.places[t as usize].name.as_str()), "open" => &open, "mine" => &mine, "asked" => &asked, "news" => &news }
        })
        .unwrap_or_default()
    }
    #[func]
    fn take_notice(&self, id: i64) -> GString {
        self.stage(|st| st.soc.take_on(PLAYER, id as u32)).map_or(GString::new(), |r| GString::from(&r.err().unwrap_or_default()))
    }
    #[func]
    fn drop_notice(&self, id: i64) {
        self.stage(|st| {
            if let Some(n) = st.soc.notices.iter_mut().find(|n| n.id == id as u32) {
                if n.taker == PLAYER { n.taker = 0 }
            }
            for s in st.me().bag.slots.iter_mut() {
                if s.as_ref().is_some_and(|x| x.data == id as u32 && x.text.is_some()) { *s = None }
            }
        });
    }
    /// Hand in finished work. Coins paid, or nothing.
    #[func]
    fn hand_in(&self, id: i64) -> f32 {
        self.stage(|st| st.soc.hand_in(id as u32).unwrap_or(0.0)).unwrap_or(0.0)
    }
    /// Pin up something of one's own: `task what count coins text`. Says what went wrong.
    #[func]
    fn pin_notice(&self, task: GString, what: GString, count: i64, coins: f32, text: GString) -> GString {
        let Some(town) = self.here() else { return GString::from("There is no board out here.") };
        let (task, what) = (task.to_string(), what.to_string().trim().to_lowercase());
        let n = count.clamp(1, 64) as u16;
        self.stage(|st| {
            let who = |s: &Society| s.people.iter().skip(2).find(|p| p.alive() && (p.name().to_lowercase() == what || p.given.to_lowercase() == what && p.tie(PLAYER).is_some())).map(|p| p.id);
            let t = match task.as_str() {
                "fetch" => match item::by_name(&what) { Some(item) => Task::Fetch { item, n }, None => return format!("Nobody would know what is meant by \"{what}\".") },
                "hunt" => match beast::KINDS.iter().position(|k| k.name == what) { Some(k) => Task::Hunt { kind: k as u8, n }, None => return "There is no such beast.".into() },
                "letter" => match who(&st.soc) { Some(to) => Task::Deliver { to }, None => return "Nobody of that name.".into() },
                "rescue" => match who(&st.soc).filter(|i| st.soc.p(*i).role == Role::Stock) { Some(who) => Task::Rescue { who }, None => return "They have not been taken, that anyone knows of.".into() },
                "scout" => match st.soc.frontier(PLAYER) { Some((cell, _)) => Task::Scout { cell }, None => return "There is nothing left to find.".into() },
                _ => Task::Favour,
            };
            match st.soc.ask_for(PLAYER, town, t, coins, text.to_string(), How::Board, 0) { Some(_) => String::new(), None => "You have not got that much to put by.".into() }
        })
        .map_or(GString::new(), |s| GString::from(&s))
    }

    /// The handset: every conversation there has been on it, newest first.
    #[func]
    fn letters(&self) -> VarArray {
        self.stage(|st| {
            let mut v: Vec<(Id, f64, String, usize)> = vec![];
            for m in st.messages.iter().rev() {
                match v.iter_mut().find(|x| x.0 == m.with) {
                    Some(x) => x.3 += (!m.read && !m.mine) as usize,
                    None => v.push((m.with, m.when, m.text.clone(), (!m.read && !m.mine) as usize)),
                }
            }
            v.into_iter().map(|(w, _, t, n)| vdict! { "id" => w as i64, "name" => st.soc.p(w).name().as_str(), "last" => t.as_str(), "new" => n as i64 }.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    #[func]
    fn thread(&self, with: i64) -> VarArray {
        self.stage(|st| {
            st.messages.iter_mut().filter(|m| m.with == with as Id).map(|m| { m.read = true; vdict! { "me" => m.mine, "text" => m.text.as_str() }.to_variant() }).collect()
        })
        .unwrap_or_default()
    }
    /// Type something to someone who is elsewhere. They see it when they next look.
    #[func]
    fn text_to(&self, with: i64, words: GString) {
        self.stage(|st| {
            let (id, now) = (with as Id, st.soc.clock.t);
            let w = words.to_string();
            st.messages.push(Message { with: id, mine: true, text: w.clone(), when: now, read: true });
            let you = bloom_core::llm::prompt::called(&st.soc, id, PLAYER);
            st.soc.p_mut(id).note(now, format!("{you} sent me a message: \"{w}\""), 0.5, vec![PLAYER]);
            if st.brain.agents.on(id) && st.brain.awake() {
                // (it has reached them, and it is for them to say what they make of it)
                st.words_pass(PLAYER, id, &w, 0.4, None, bloom_core::llm::agent::Via::Wire);
                st.brain.stir(id, &format!("{you} has written to you over the handset: \"{w}\" What you say to them reaches them the same way."));
            } else {
                // without a model behind them they still answer, in their fashion
                let mut r = st.rng.fork("text");
                let t = talk::reply(&st.soc, id, PLAYER, &talk::Topic::Greet, &mut r);
                let back = talk::line(&st.soc, id, PLAYER, &t, &mut r);
                st.messages.push(Message { with: id, mine: false, text: back, when: now, read: false });
            }
        });
    }

    /// The page of something that is still being written: its words, or whether to wait. With `enough` nobody waits any longer.
    #[func]
    fn page_of(&self, seed: i64, kind: i64, enough: bool) -> VarDictionary {
        self.stage(|st| match st.page(seed as u32, kind as u16, enough) {
            Some(g) => leaf(&g),
            None => vdict! { "due" => st.page_due(seed as u32, kind as u16) },
        })
        .unwrap_or_default()
    }
    /// Take a letter that is waiting here, or read what somebody has pinned up. Empty if it has gone.
    #[func]
    fn read_letter(&self, id: i64) -> VarDictionary {
        self.stage(|st| st.take_letter(id as u32).map(|g| leaf(&g))).flatten().unwrap_or_default()
    }
    /// For testing: somebody hereabouts writes to the player, and it is at the board. Which letter.
    #[func]
    fn show_letter(&self) -> i64 {
        use bloom_core::life::pen::{Matter, Why};
        use bloom_core::life::post::Spot;
        let Some(town) = self.here() else { return 0 };
        self.stage(|st| {
            let clock = st.soc.clock;
            let by = st.soc.towns[town as usize].folk.iter().copied().find(|i| *i > PLAYER && st.soc.p(*i).alive() && st.soc.p(*i).adult(&clock))?;
            Some(st.soc.take_up_pen(by, Why::Thanks, Matter { to: PLAYER, news: "you held the ladder".into(), ..Default::default() }, Spot::Waiting(town), None) as i64)
        })
        .flatten()
        .unwrap_or(0)
    }
    /// For testing: the council here puts its heads together, and somebody has been called a liar. How many are being asked.
    #[func]
    fn show_questions(&self) -> i64 {
        let Some(town) = self.here() else { return 0 };
        self.stage(|st| {
            let clock = st.soc.clock;
            let t = &mut st.soc.towns[town as usize];
            (t.zeal, t.treasury) = (1.0, t.treasury.max(600.0));
            st.soc.deliberate(town as usize);
            let v: Vec<Id> = st.soc.towns[town as usize].folk.iter().copied().filter(|i| *i > PLAYER && st.soc.p(*i).alive() && st.soc.p(*i).adult(&clock)).take(2).collect();
            if let [a, b] = v[..] {
                st.soc.slighted(a, b, "has been called a liar at the well");
            }
            (st.soc.ear.asked.len() + st.soc.ear.verdicts.len()) as i64
        })
        .unwrap_or(0)
    }
    /// For pictures: such things side by side, on the ground or on whatever is there, so far apart.
    #[func]
    fn show_goods(&self, names: PackedStringArray, at: Vector3, yaw: f32, gap: f32) {
        self.stage(|st| {
            let n = names.len() as f32;
            for (i, name) in names.as_slice().iter().enumerate() {
                let Some(k) = bloom_core::world::props::kind(&name.to_string()) else { continue };
                let off = (i as f32 - (n - 1.0) * 0.5) * gap;
                let pos = [at.x + yaw.cos() * off, at.y, at.z - yaw.sin() * off];
                st.stand_prop(bloom_core::world::props::Prop { id: 0, kind: k, pos, yaw, culture: 0, tier: 2, seed: 7 + i as u32 * 13, fill: 1.0, owner: PLAYER });
            }
        });
    }
    /// Does the player have that letter about them?
    #[func]
    fn has_letter(&self, id: i64) -> bool {
        self.stage(|st| st.soc.p(PLAYER).bag.iter().any(|s| s.data == bloom_core::life::post::LEAF + id as u32 && s.text.is_some())).unwrap_or(false)
    }
    /// For a test and for pictures: something of a kind to read, written here and now.
    #[func]
    fn show_page(&self, kind: GString, seed: i64) -> VarDictionary {
        let at = self.play.pos;
        let Some(k) = bloom_core::world::props::kind(&kind.to_string()) else { return VarDictionary::new() };
        self.stage(|st| {
            let q = bloom_core::world::props::Prop { id: 0, kind: k, pos: at.into(), yaw: 0.0, culture: 0, tier: 2, seed: seed as u32, fill: 1.0, owner: 0 };
            leaf(&st.fresh(&q))
        })
        .unwrap_or_default()
    }
    /// What hangs on the walls round about and can be read: what sort of thing, where, which way it faces, and how it is headed.
    #[func]
    fn papers(&self) -> VarArray {
        self.stage(|st| st.papers.values().map(|u| vdict! { "id" => u.q.id as i64, "name" => bloom_core::world::props::DEFS[u.q.kind as usize].name, "at" => Vector3::new(u.q.pos[0], u.q.pos[1], u.q.pos[2]), "yaw" => u.q.yaw, "label" => u.label.as_str(), "title" => u.page.title.as_str(), "text" => u.page.text.as_str(), "told" => u.page.told }.to_variant()).collect()).unwrap_or_default()
    }

    /// For testing: what is painted over every door one can see (`front`), and what the business is called by whoever speaks of
    /// it (`name`), what stands under it, what it was once called, and whether somebody was asked for it.
    #[func]
    fn fronts(&self) -> VarArray {
        self.stage(|st| {
            self.marks.fronts().filter_map(|(k, front)| {
                let f = st.soc.lots.get(&k)?;
                Some(vdict! { "town" => k.0 as i64, "lot" => k.1 as i64, "front" => front, "name" => f.name.as_str(), "says" => f.says.as_str(), "once" => f.once.as_str(), "told" => f.named != 0, "signed" => bloom_core::civ::arch::signed(st.soc.drawn(k)), "owner" => f.owner as i64 }.to_variant())
            }).collect()
        })
        .unwrap_or_default()
    }

    /// What is in somebody's head, for whoever is allowed to look: their journal and plan.
    #[func]
    fn journal(&self, id: i64) -> VarDictionary {
        self.stage(|st| {
            let q = st.soc.p(id as Id);
            let v: VarArray = q.journal.iter().rev().take(60).map(|n| vdict! { "text" => n.text.as_str(), "weight" => n.weight, "days" => ((st.soc.clock.t - n.when) / bloom_core::time::DAY) as f32 }.to_variant()).collect();
            let plan: VarArray = q.plan.iter().map(|p| GString::from(&format!("{}{}{}: {}", p.goal.text(), if p.who > 0 { format!(" with {}", st.soc.p(p.who).given) } else { String::new() }, if p.hour >= 0.0 { format!(" at {:.0}:00", p.hour) } else { String::new() }, p.why)).to_variant()).collect();
            vdict! { "notes" => &v, "plan" => &plan }
        })
        .unwrap_or_default()
    }
}
