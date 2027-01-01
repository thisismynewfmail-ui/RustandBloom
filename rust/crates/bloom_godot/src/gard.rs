//! The gardener's tools, and the view beneath the skin.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::anim::clip::Act;
use bloom_core::body::wardrobe;
use bloom_core::civ::arch;
use bloom_core::life::garden;
use bloom_core::life::hands::{facing, Aim};
use bloom_core::life::item::{self, *};
use bloom_core::life::live::*;
use bloom_core::anim::Stance;
use bloom_core::life::med::Part;
use bloom_core::life::mind::{self, Goal};
use bloom_core::life::person::{Id, *};
use bloom_core::life::plant;
use bloom_core::life::ropes::End;
use bloom_core::life::sense;
use bloom_core::life::space;
use bloom_core::life::stage::CHORES;
use bloom_core::life::attire::Garb;
use bloom_core::life::tidings::Tone;
use bloom_core::world::block;
use bloom_core::world::chunk::Reader;
use glam::Vec3;
use godot::prelude::*;

fn f(d: &VarDictionary, k: &str, e: f64) -> f64 {
    d.get(k).and_then(|v| v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))).unwrap_or(e)
}
fn word(d: &VarDictionary, k: &str) -> String {
    d.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default()
}
fn part_named(n: &str) -> Part {
    match n { "ankles" => Part::FootR, "waist" => Part::Hips, "chest" => Part::Chest, _ => Part::HandR }
}
pub(crate) fn step_text(s: &Step, st: &bloom_core::life::stage::Stage) -> String {
    let who = |i: &Id| st.soc.p(*i).given.clone();
    match s {
        Step::Go { pace, .. } => format!("go there at a {}", format!("{pace:?}").to_lowercase()),
        Step::Near { who: w, .. } => format!("come up to {}", who(w)),
        Step::Take { who: w } => format!("take {} by the hand", who(w)),
        Step::Face(_) => "turn".into(),
        Step::Sit { .. } => "sit down".into(),
        Step::Lie { .. } => "lie down".into(),
        Step::Up => "get up".into(),
        Step::Do { act, secs, .. } => format!("{} for {secs:.0} s", act.name().replace('_', " ")),
        Step::Hold { right, .. } => if *right == 0 { "empty their hands".into() } else { format!("take the {}", item::def(*right).name) },
        Step::Talk { who: w, turns } => format!("talk with {}, {turns} turns", who(w)),
        Step::Order { of, .. } => format!("ask {} for something", who(of)),
        Step::Wait(s) => format!("wait {s:.0} s"),
        Step::Stay(s) => format!("{}, until it is time to go", format!("{s:?}").to_lowercase()),
        Step::Lock { shut, .. } => if *shut { "lock the door".into() } else { "unlock the door".into() },
        Step::Mingle { .. } => "fall in with somebody".into(),
        Step::Tell => "tell the watch, or whoever ought to know".into(),
        Step::Call => "ring for help".into(),
        Step::Toll => "ring the bell".into(),
        Step::Vain { .. } => "tries a door that will not open".into(),
        Step::Fetch { item: i, .. } => format!("see whether the {} is still there", item::def(*i).name),
        Step::Arm { .. } => "pick up the weapon that is lying there".into(),
        Step::Strip { who: w } => format!("see what {} had on them", who(w)),
        Step::Admire { .. } => "turn over what they have in their hands".into(),
        Step::Haggle { .. } => "see what there is in the way of weapons".into(),
        Step::Try { piece, theirs, .. } => if *theirs { format!("turn over the {}, which is theirs now", piece.class.name()) } else { format!("part with the {}", piece.class.name()) },
        Step::Goad { .. } => "get behind one of the animals with a stick".into(),
        Step::Rescue { who: w } => format!("get {} out of there", who(w)),
        Step::Usher { .. } => "see everybody out".into(),
        Step::Lamps { on, .. } => if *on { "light the lamps".into() } else { "put out the lamps".into() },
        Step::Sign { open, .. } => format!("turn the board to {}", if *open { "open" } else { "shut" }),
        Step::Key { shut, .. } => if *shut { "lock up".into() } else { "unlock".into() },
        Step::Rattle { .. } => "try the handle".into(),
        Step::Line { .. } => "wait in line at the door".into(),
        Step::Along { who: w, .. } => format!("see {} home", who(w)),
        Step::Sick => "be sick".into(),
        Step::Dress { garb } => format!("change into {}", match garb { Garb::Night => "what one sleeps in", Garb::Bath => "a towel", Garb::Best => "their best", Garb::Mourning => "black", Garb::Work | Garb::Uniform => "their work clothes", _ => "something decent" }),
        Step::Borrow { from } => format!("ask {} for a coat", who(from)),
        Step::Lend { to } => format!("lend {} a coat", who(to)),
        Step::Bear { who: w, what } => { use bloom_core::life::berth::Bear; match what {
            Bear::Kick => format!("put a boot to {}", who(w)),
            Bear::Home => format!("take {} home", who(w)),
            Bear::Into(..) => format!("put {} into something that has a place for a head", who(w)),
            Bear::Sell(_) => format!("get something for {}", who(w)),
            Bear::Aside => format!("put {} out of the way", who(w)),
            Bear::Heap(_) => format!("throw {} on the heap", who(w)),
            Bear::Return(o) => format!("bring {} back to {}", who(w), who(o)),
            Bear::Word => format!("have a word with {}", who(w)),
        } },
        Step::Lead { who: w } => format!("run a lead to {}", who(w)),
        Step::Cuff { who: w } => format!("hit {}", who(w)),
        Step::See => "see to what they have been shown".into(),
        Step::Regain { .. } => "fetch what has come off them".into(),
        Step::Refit { leg } => format!("put {} on again", if *leg { "the leg" } else { "the arm" }),
        Step::Claim { it, of, .. } => format!("tell {} whose {} is", who(of), who(it)),
        Step::Tells { who: w, what } => { use bloom_core::life::sayso::Order; match what {
            Order::Along => format!("tell {} to come along", who(w)),
            Order::Stay => format!("tell {} to wait there", who(w)),
            Order::Home => format!("send {} home", who(w)),
            Order::Off => format!("switch {} off", who(w)),
            Order::On => format!("switch {} on", who(w)),
            Order::Fill => format!("send {} to a socket", who(w)),
            Order::Food => format!("send {} out for something to eat", who(w)),
            Order::Say(o) if o == w => format!("say to {} what they were given to say", who(w)),
            Order::Say(o) => format!("give {} a word for {}", who(w), who(o)),
            Order::Fetch(o) if o == w => format!("ask {} to come home", who(w)),
            Order::Fetch(o) => format!("send {} for {}", who(w), who(o)),
            Order::NotIn => format!("tell {} to say that there is nobody in", who(w)),
        } },
        Step::Ask { what, .. } => match *what { "choose" => "have them come forward, one after another".into(), "wake" => "wake whoever is in there".into(), "answer" => "ring, and say who is there".into(), "way" => "ask the way".into(), w => format!("ask whoever is in there: {w}") },
        Step::Pay { price, .. } => format!("pay at the till, {price:.0}"),
        Step::Board(_) => "get on".into(),
        Step::Drive(_) => "drive there".into(),
        Step::Show { act, secs, .. } => format!("let it out: {} for {secs:.0} s", act.name().replace('_', " ")),
        Step::Handle { kind, .. } => format!("use the {}", bloom_core::world::props::DEFS[*kind as usize].name),
        Step::Grab { kind, .. } => format!("pick up the {}", bloom_core::world::props::DEFS[*kind as usize].name),
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- the gardener

    /// Stop time and weight, or let them go on.
    #[func]
    fn garden(&mut self, on: bool) {
        self.stage(|st| st.frozen = on);
    }
    #[func]
    fn god(&self, on: bool) {
        self.stage(|st| st.god = on);
    }
    #[func]
    fn is_god(&self) -> bool {
        self.stage(|st| st.god).unwrap_or(false)
    }

    /// What a ray from anywhere meets first: `kind at id cell next name`.
    #[func]
    fn pick(&mut self, from: Vector3, dir: Vector3, far: f32) -> VarDictionary {
        let a = self.stage(|st| {
            let a = st.aim(conv::g3(from), conv::g3(dir), far);
            let (name, sub) = st.label(&a);
            (a, name, sub)
        });
        let Some((a, name, sub)) = a else { return VarDictionary::new() };
        let mut d = vdict! { "name" => name.as_str(), "sub" => sub.as_str() };
        match &a {
            Aim::Person { id, at, .. } => {
                d.set("kind", "person");
                d.set("id", *id as i64);
                d.set("at", conv::v3(*at));
            }
            Aim::Block { cell, next, at, normal, .. } => {
                d.set("kind", "block");
                d.set("cell", Vector3i::new(cell.0, cell.1, cell.2));
                d.set("next", Vector3i::new(next.0, next.1, next.2));
                d.set("at", conv::v3(*at));
                d.set("normal", conv::v3(*normal));
            }
            Aim::Prop { prop, at, .. } => {
                d.set("kind", "prop");
                d.set("id", prop.id as i64);
                d.set("at", conv::v3(*at));
            }
            Aim::Thing { id, .. } => {
                d.set("kind", "thing");
                d.set("id", *id as i64);
            }
            Aim::Beast { id, at, .. } => {
                d.set("kind", "beast");
                d.set("id", *id as i64);
                d.set("at", conv::v3(*at));
            }
            Aim::Wheels { id, at, .. } => {
                d.set("kind", "wheels");
                d.set("id", *id as i64);
                d.set("at", conv::v3(*at));
            }
            Aim::Nest { at, .. } => {
                d.set("kind", "nest");
                d.set("at", conv::v3(*at));
            }
            Aim::None => d.set("kind", "none"),
        }
        self.play.pointed(a);
        d
    }
    #[func]
    fn carry(&self, id: i64, at: Vector3) {
        self.stage(|st| st.carry(id as Id, conv::g3(at)));
    }
    #[func]
    fn let_go(&self, id: i64) {
        self.stage(|st| st.let_go(id as Id));
    }
    #[func]
    fn feet_of(&self, id: i64) -> Vector3 {
        self.stage(|st| st.get(id as Id).map(|a| conv::v3(a.pos))).flatten().unwrap_or_default()
    }
    #[func]
    fn turn_person(&self, id: i64, by: f32) {
        self.stage(|st| if let Some(a) = st.get_mut(id as Id) { a.yaw = wrap(a.yaw + by) });
    }
    /// Remove whatever was last pointed at.
    #[func]
    fn erase(&self) {
        let Some(a) = self.play.last_pointed() else { return };
        self.stage(|st| match a {
            Aim::Block { cell, .. } => { st.smash(cell, 0, false); }
            Aim::Prop { prop, .. } => { st.lift_prop(prop.id, (prop.pos[0].floor() as i32) >> 5, (prop.pos[2].floor() as i32) >> 5); }
            Aim::Thing { id, .. } => st.things.retain(|t| t.id != id),
            _ => {}
        });
    }
    #[func]
    fn stances() -> PackedStringArray {
        garden::STANCES.iter().map(|s| GString::from(s.0)).collect::<Vec<_>>().into()
    }
    #[func]
    fn trades() -> PackedStringArray {
        garden::roles().iter().map(|s| GString::from(s.0)).collect::<Vec<_>>().into()
    }
    /// Set a figure: a stance by name, and an act by name.
    #[func]
    fn pose(&self, id: i64, stance: GString, act: GString) {
        let s = garden::STANCES.iter().find(|s| s.0 == stance.to_string()).map_or(bloom_core::anim::Stance::Stand, |s| s.1);
        let seat = if s == bloom_core::anim::Stance::Sit { 0.45 } else { 0.0 };
        self.stage(|st| st.pose(id as Id, s, Act::from_name(&act.to_string()), seat));
    }
    #[func]
    fn waken(&self, id: i64) {
        self.stage(|st| st.waken(id as Id));
    }
    #[func]
    fn is_posed(&self, id: i64) -> bool {
        self.stage(|st| st.get(id as Id).is_some_and(|a| a.posed)).unwrap_or(false)
    }
    #[func]
    fn set_age(&self, id: i64, years: f32) {
        self.stage(|st| {
            let id = id as Id;
            if st.soc.p(id).made() {
                // (it was grown when it was made)
                return;
            }
            st.set_age(id, years);
            let clock = st.soc.clock;
            let (key, tall, level) = {
                let p = st.soc.p_mut(id);
                let ph = p.pheno();
                let s = bloom_core::body::shape::Shape::new(&ph, &bloom_core::body::shape::Condition { age: p.age(&clock), fat: p.fat, muscle: p.muscle, pregnant: 0.0 });
                (p.look_key() ^ (years * 4.0) as u64, s.h / 32.0, bloom_core::life::live::Level::of(&s))
            };
            if let Some(a) = st.get_mut(id) {
                a.look_key = key;
                (a.tall, a.level) = (tall, level);
                a.bulk.h = tall;
            }
        });
    }
    /// Change something about somebody: any need or feeling by name, or `coins blood
    /// muscle fat heal kill ill drunk like`, or something done to a part of them, `hurt forearm_l edge`.
    #[func]
    fn tweak(&self, id: i64, what: GString, v: f32) {
        let id = id as Id;
        let w = what.to_string();
        self.stage(|st| {
            let now = st.soc.clock.t;
            match w.as_str() {
                // (there is nothing in an android to be ill with)
                "blood" | "ill" | "drunk" | "fat" | "muscle" if st.soc.p(id).made() => {}
                "heal" if st.soc.p(id).made() => {
                    st.make_good(id);
                    if let Some(a) = st.get_mut(id) {
                        a.react = React::None;
                        a.stance = bloom_core::anim::Stance::Stand;
                    }
                }
                "coins" => st.soc.p_mut(id).coins = v,
                "blood" => st.soc.p_mut(id).body.blood = v,
                "muscle" => st.soc.p_mut(id).muscle = v,
                "fat" => st.soc.p_mut(id).fat = v,
                "ill" => st.soc.p_mut(id).body.ill = v,
                "drunk" => st.soc.p_mut(id).body.drunk = v,
                "like" => st.soc.p_mut(id).tie_mut(PLAYER, now).like = v * 2.0 - 1.0,
                "wanted" => st.soc.p_mut(id).wanted = v,
                "heal" => {
                    st.soc.p_mut(id).body = Default::default();
                    if let Some(a) = st.get_mut(id) {
                        a.react = React::None;
                        a.stance = bloom_core::anim::Stance::Stand;
                    }
                }
                "kill" => st.kill(id, 0, "an act of god"),
                // (`hurt forearm_l edge`, and how hard: 9 is a fist, 60 a rifle, 200 an axe swung by somebody large)
                n if n.starts_with("hurt ") => {
                    let mut q = n.split(' ').skip(1);
                    if let (Some((part, _)), Some(how)) = (q.next().and_then(crate::rig::part_of), q.next().and_then(crate::rig::harm_of)) { st.harm(id, part, how, v); }
                }
                "crowded" => st.soc.p_mut(id).crowded = v.clamp(0.0, 1.0),
                n if Needs::NAMES.contains(&n) => { let p = st.soc.p_mut(id); let d = v - p.need.get(n); p.need.add(n, d); }
                n => {
                    let p = st.soc.p_mut(id);
                    let d = v - p.mood.get(n);
                    p.mood.add(n, d);
                    // felt now, not only in general: it shows at once
                    if let Some(a) = st.get_mut(id) {
                        let d = v - a.heat.get(n);
                        a.heat.add(n, d);
                        a.show_t = a.show_t.min(0.6);
                    }
                }
            }
            let k = st.soc.p(id).look_key();
            if let Some(a) = st.get_mut(id) {
                a.look_key = k;
            }
        });
    }
    /// Somebody new: `culture male age role`.
    #[func]
    fn conjure(&self, o: VarDictionary, at: Vector3) -> i64 {
        let here = self.land.as_ref().and_then(|l| l.town_at(at.x as i32, at.z as i32)).map_or(0, |t| t.place);
        let role = garden::roles().into_iter().find(|r| r.0 == word(&o, "role")).map_or(Role::None, |r| r.1);
        let male = o.get("male").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
        self.stage(|st| {
            let id = st.soc.conjure(f(&o, "culture", 0.0) as u8, male, f(&o, "age", 25.0) as f32, here, role, conv::g3(at).into());
            st.put_here(id, conv::g3(at));
            id as i64
        })
        .unwrap_or(0)
    }
    /// Put somebody into what they have for an occasion: `Work`, `Night`, `Best`, ...
    #[func]
    fn put_into(&self, id: i64, garb: GString) -> bool {
        let g = match garb.to_string().as_str() { "Work" => Garb::Work, "Night" => Garb::Night, "Best" => Garb::Best, "Bath" => Garb::Bath, "Mourning" => Garb::Mourning, _ => Garb::Day };
        self.stage(|st| {
            let ok = st.soc.change(id as Id, g);
            let k = st.soc.p(id as Id).look_key();
            if let Some(a) = st.get_mut(id as Id) {
                a.look_key = k;
            }
            ok
        })
        .unwrap_or(false)
    }
    /// Every kind of creature there is.
    #[func]
    fn creatures() -> PackedStringArray {
        bloom_core::life::beast::KINDS.iter().map(|k| GString::from(k.name)).collect::<Vec<_>>().into()
    }
    #[func]
    fn loose_beast(&self, kind: i64, at: Vector3) -> i64 {
        self.stage(|st| { let seed = st.rng.next_u64(); st.spawn(kind as u8, conv::g3(at), seed) as i64 }).unwrap_or(0)
    }
    /// Where the nearest building of a kind stands, of any people or of one: its door, the
    /// middle of it, how big it is, and whose it is.
    #[func]
    fn lot_near(&self, what: GString, culture: i64) -> VarDictionary {
        let (Some(land), me, w) = (&self.land, self.play.pos, what.to_string()) else { return VarDictionary::new() };
        let best = land
            .towns
            .iter()
            .filter(|t| culture < 0 || t.culture as i64 == culture)
            .flat_map(|t| t.lots.iter().enumerate().filter(|l| land.stands((t.place, l.0 as u16)) && l.1.arch().name == w).map(move |(i, l)| ((l.stand.x as f32 - me.x).hypot(l.stand.z as f32 - me.z), t, i, l)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, t, i, l)) = best else { return VarDictionary::new() };
        let (sw, sd) = l.stand.span();
        let name = self.stage(|st| st.soc.lots.get(&(t.place, i as u16)).map_or(String::new(), |f| f.name.clone())).unwrap_or_default();
        vdict! { "town" => t.place as i64, "lot" => i as i64, "entry" => Vector3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5), "mid" => Vector3::new(l.stand.x as f32 + sw as f32 * 0.5, l.stand.y as f32, l.stand.z as f32 + sd as f32 * 0.5), "size" => Vector2::new(sw as f32, sd as f32), "name" => name.as_str(), "place" => land.history.places[t.place as usize].name.as_str() }
    }
    /// The nearest quarter of a kind (`Night`, `Homes`, ...): a spot in its street, which way that runs, and what it is called.
    #[func]
    fn quarter_near(&self, kind: GString) -> VarDictionary {
        let (Some(land), me, k) = (&self.land, self.play.pos, kind.to_string()) else { return VarDictionary::new() };
        let mut v: Vec<(f32, u16, usize)> = land.towns.iter().flat_map(|t| t.wards.iter().enumerate().filter(|w| format!("{:?}", w.1.kind) == k).map(move |(i, w)| ((w.x as f32 - me.x).hypot(w.z as f32 - me.z), t.place, i))).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t, w) in v {
            let t = &land.towns[t as usize];
            // the longest stretch of street in it, by the houses people go to in the evening if there are any
            let q = &t.wards[w];
            let merry = |x: f32, z: f32| t.lots.iter().filter(|l| bloom_core::life::hours::merry(l.order.works_as()) && (l.entry[0] as f32 - x).hypot(l.entry[2] as f32 - z) < 26.0).count() as f32;
            let best = t.streets.iter().filter(|s| s.name > 0).flat_map(|s| (1..4).map(move |i| { let f = i as f32 / 4.0; (s, s.a[0] + (s.b[0] - s.a[0]) * f, s.a[1] + (s.b[1] - s.a[1]) * f) })).filter(|(_, x, z)| t.ward_ix(*x as i32, *z as i32) == Some(w))
                .max_by(|a, b| { let s = |q2: &(&bloom_core::civ::town::Street, f32, f32)| merry(q2.1, q2.2) * 20.0 - (q2.1 - q.x as f32).hypot(q2.2 - q.z as f32) + q2.0.half * 2.0; s(a).total_cmp(&s(b)) });
            let Some((s, x, z)) = best else { continue };
            let d = Vector3::new(s.b[0] - s.a[0], 0.0, s.b[1] - s.a[1]).normalized();
            return vdict! { "at" => Vector3::new(x, land.level(x, z), z), "along" => d, "name" => q.name.as_str(), "town" => land.history.places[t.place as usize].name.as_str(), "place" => t.place as i64 };
        }
        VarDictionary::new()
    }
    /// How a building stands just now: is it open, locked, lit, and what does its board say?
    #[func]
    fn premises(&self, town: i64, lot: i64) -> VarDictionary {
        self.stage(|st| {
            let l = (town as u16, lot as u16);
            let Some(f) = st.soc.lots.get(&l) else { return VarDictionary::new() };
            let (hours, open) = (bloom_core::life::hours::board(f), st.soc.keeps_open(l, st.soc.clock.t));
            let (barred, manned, inside) = (st.soc.barred(l), st.soc.attended(l), st.soc.present(l).count());
            let door = st.front_door(l);
            let bolted = door.and_then(|d| st.store.get(d.0, d.1, d.2)).is_some_and(|s| block::meta(s) & 16 != 0);
            let (all, lit) = st.lit_in(l);
            let board = st.board_of(l).map_or(-1.0, |q| q.fill);
            vdict! { "hours" => hours.as_str(), "open" => open, "barred" => barred, "forgotten" => st.soc.ajar.contains(&l), "manned" => manned, "inside" => inside as i64, "door" => door.map_or(Vector3::ZERO, |d| Vector3::new(d.0 as f32 + 0.5, d.1 as f32, d.2 as f32 + 0.5)), "bolted" => bolted, "lamps" => all as i64, "lit" => lit as i64, "board" => board }
        })
        .unwrap_or_default()
    }
    /// Somebody carries a bench into the nearest house that stands empty and has room for it, or failing that into any house, and it
    /// is a shop from then on: its lot, its door, and where the bench is.
    #[func]
    fn open_shop(&self, bench: GString) -> VarDictionary {
        let (Some(k), me) = (block::by_name(&bench.to_string()).map(block::id), self.play.pos) else { return VarDictionary::new() };
        self.stage(|st| {
            let far = |e: [i32; 3]| (e[0] as f32 - me.x).hypot(e[2] as f32 - me.z);
            let t = st.soc.land.towns.iter().filter(|t| t.culture < 9 && t.lots.len() > 8).min_by(|a, b| { let d = |t: &bloom_core::civ::town::Town| ((t.x0 + t.n / 2) as f32 - me.x).hypot((t.z0 + t.n / 2) as f32 - me.z); d(a).total_cmp(&d(b)) })?.clone();
            let empty = st.soc.standing_empty(t.place as usize);
            let mut v: Vec<(bool, f32, u16)> = t.lots.iter().enumerate().filter(|(i, l)| st.soc.land.stands((t.place, *i as u16)) && l.order.fit.is_none() && l.arch().cat == arch::Cat::Home).map(|(i, l)| (!empty.contains(&(i as u16)), far(l.entry), i as u16)).collect();
            v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            let new = v.into_iter().take(12).find_map(|q| st.fit_out((t.place, q.2), k))?;
            let l = &t.lots[new.1 as usize];
            let f = l.order.fit?;
            let (x, z) = l.stand.cell(f.at[0] as i32, f.at[2] as i32);
            let (sw, sd) = l.stand.span();
            Some(vdict! {
                "town" => new.0 as i64, "lot" => new.1 as i64, "name" => st.soc.lots.get(&new).map_or("", |f| f.name.as_str()), "entry" => Vector3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5),
                "mid" => Vector3::new(l.stand.x as f32 + sw as f32 * 0.5, l.stand.y as f32, l.stand.z as f32 + sd as f32 * 0.5), "bench" => Vector3::new(x as f32 + 0.5, (l.stand.y + f.at[1] as i32) as f32, z as f32 + 0.5),
                "size" => Vector2::new(sw as f32, sd as f32), "place" => st.soc.land.history.places[new.0 as usize].name.as_str(),
            })
        })
        .flatten()
        .unwrap_or_default()
    }
    /// Where in the street most people are standing or walking about together, among those one could see from here: where that is, how
    /// many they are, and which way the street is open to look at them from.
    #[func]
    fn thickest(&self) -> VarDictionary {
        let Some(land) = self.land.clone() else { return VarDictionary::new() };
        self.stage(|st| {
            let v: Vec<Vec3> = st.live.iter().flatten().filter(|a| a.id > PLAYER).map(|a| a.pos).filter(|p| land.lot_at(p.x.floor() as i32, p.z.floor() as i32).is_none()).collect();
            let near = |c: Vec3| v.iter().filter(move |p| (**p - c).length() < 9.0);
            let best = v.iter().copied().max_by_key(|c| near(*c).count())?;
            let (n, sum) = near(best).fold((0, Vec3::ZERO), |a, p| (a.0 + 1, a.1 + *p));
            let mid = sum / n as f32;
            // from wherever there is the longest look at them
            let mut r = Reader::new(&st.store);
            let open = |r: &mut Reader, k: i32| {
                let d = Vec3::new((k as f32 * 0.3927).cos(), 0.0, (k as f32 * 0.3927).sin());
                (4..15).take_while(|i| { let q = mid + d * *i as f32 + Vec3::Y * 1.4; block::passable(r.get(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32)) }).count()
            };
            let k = (0..16).max_by_key(|k| (open(&mut r, *k), -*k))?;
            Some(vdict! { "at" => conv::v3(mid), "n" => n as i64, "from" => Vector3::new((k as f32 * 0.3927).cos(), 0.0, (k as f32 * 0.3927).sin()) })
        })
        .flatten()
        .unwrap_or_default()
    }
    /// Who is out for the evening within so many metres, in the street or in a house that is open to anybody, and what for: how many
    /// of each, whether one can see them or not.
    #[func]
    fn out_and_about(&self, r: f32) -> VarDictionary {
        use bloom_core::life::mind::Goal::*;
        let (me, Some(t)) = (self.play.pos, self.here()) else { return VarDictionary::new() };
        self.stage(|st| {
            let mut n: std::collections::BTreeMap<String, i64> = Default::default();
            // (in a small town the harbour begins two houses on, and that is another quarter with other hours)
            let ward = |x: f32, z: f32| st.soc.land.towns[t as usize].ward_ix(x as i32, z as i32);
            let here = ward(me.x, me.z);
            for i in &st.soc.towns[t as usize].folk {
                let Some(e) = st.soc.errands[*i as usize].as_ref().filter(|e| matches!(e.goal, Drinkup | Fun | Revel | Busk)) else { continue };
                // (whoever sits in a friend's kitchen is not in the street, and a couple on their own doorstep is not out for the evening)
                if e.lot.is_some_and(|l| arch::ARCHES[st.soc.drawn(l) as usize].cat == arch::Cat::Home) {
                    continue;
                }
                let w = st.get(*i).map_or_else(|| st.soc.whereabouts(*i), |a| a.pos.into());
                if (w[0] - me.x).hypot(w[2] - me.z) < r && ward(w[0], w[2]) == here {
                    *n.entry(format!("{:?}", e.goal)).or_insert(0) += 1;
                }
            }
            let mut d = VarDictionary::new();
            n.into_iter().for_each(|(k, v)| d.set(k.as_str(), v));
            d
        })
        .unwrap_or_default()
    }
    /// Where the nearest machine of a kind is bolted down, and which way it faces.
    #[func]
    fn gear_near(&self, what: i64) -> VarDictionary {
        use bloom_core::civ::canvas::MarkKind;
        let (Some(land), me) = (&self.land, self.play.pos) else { return VarDictionary::new() };
        let mut near: Vec<(f32, u16, u16)> = land.towns.iter().flat_map(|t| t.lots.iter().enumerate().filter(|l| l.1.geared && l.1.plot == 0).map(|(i, l)| ((l.stand.x as f32 - me.x).hypot(l.stand.z as f32 - me.z), t.place, i as u16))).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t, li) in near {
            let p = land.raise(t, li);
            let l = &land.towns[t as usize].lots[li as usize];
            if let Some(m) = p.plan.c.marks.iter().find(|m| m.kind == MarkKind::Machine(what as u8)) {
                let (x, z) = l.stand.point(m.at.0 as f32 + 0.5, m.at.2 as f32 + 0.5);
                return vdict! { "at" => Vector3::new(x, (l.stand.y + m.at.1) as f32, z), "dir" => l.stand.dir(m.dir as u8) as i64, "entry" => Vector3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5), "place" => land.history.places[t as usize].name.as_str() };
            }
        }
        VarDictionary::new()
    }
    /// Put up a hut round the player with a bench in it, as anybody might with an
    /// afternoon and some planks.
    #[func]
    fn show_hut(&self, bench: GString) -> bool {
        let Some(k) = block::by_name(&bench.to_string()) else { return false };
        let c = self.play.pos.floor().as_ivec3();
        self.stage(|st| {
            for y in -1..4 {
                for x in -3..=3 {
                    for z in -3..=3 {
                        let edge = x == -3 || x == 3 || z == -3 || z == 3;
                        let b = match y { -1 => block::BIRCH, 3 => block::ROOF_WOOD, _ if edge => if y == 1 && (x == 0) != (z == 0) && x != 0 { block::WINDOW } else { block::OAK }, _ => block::AIR };
                        space::put(&st.store, c.x + x, c.y + y, c.z + z, b);
                    }
                }
            }
            for (y, m) in [(0, 2), (1, 10)] {
                space::put(&st.store, c.x, c.y + y, c.z + 3, block::st(block::DOOR_OAK, m));
            }
            space::put(&st.store, c.x, c.y, c.z - 2, block::st(k, 0));
            for x in -3..=3 {
                for z in -3..=3 {
                    if let Some(q) = st.store.col((c.x + x) >> 5, (c.z + z) >> 5) { q.write().rebuild_top() }
                    st.changed((c.x + x, c.y + 1, c.z + z));
                }
            }
            st.at_bench = Some((c.x, c.y, c.z - 2));
            if let Some(t) = st.reckon((c.x, c.y, c.z - 2)) {
                st.toast(Tone::Word, t);
                return true;
            }
            false
        })
        .unwrap_or(false)
    }
    /// Bed out a row of flowers before the player, each crossed from the last, full grown.
    #[func]
    fn show_garden(&self, ahead: Vector3, n: i64) {
        let (at, dir) = (self.play.pos, conv::g3(ahead).normalize_or(Vec3::NEG_Z));
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        self.stage(|st| {
            let mut have = vec![st.soc.wildflower(100, 100), st.soc.wildflower(9000, 200), st.soc.wildflower(200, 9000)];
            for i in 0..n.clamp(1, 60) {
                let (a, b) = (have[st.rng.below(have.len())], have[st.rng.below(have.len())]);
                if let Some(x) = st.soc.cross(a, b, PLAYER) {
                    have.push(x);
                }
                let p = at + dir * (1.4 + (i / 9) as f32 * 0.7) + side * ((i % 9) as f32 - 4.0) * 0.45;
                let y = space::footing(&mut Reader::new(&st.store), p.x, p.y + 1.2, p.z).0;
                let x = *have.last().expect("three to begin with");
                if st.bed_out(Vec3::new(p.x, y, p.z), x) {
                    if let Some(b) = st.beds.last_mut() {
                        b.since -= bloom_core::time::DAY * 30.0;
                    }
                }
            }
            st.grow_things(9.0);
        });
    }
    /// Set so many builders to work on the nearest free plot. Says where its door will be.
    #[func]
    fn call_crew(&self, near: Vector3, hands: i64) -> Vector3 {
        self.stage(|st| st.call_crew(conv::g3(near), hands.clamp(1, 12) as usize).map(|l| Vec3::from(st.soc.entry(l)))).flatten().map_or(Vector3::ZERO, conv::v3)
    }
    /// How far along the building site nearest a point is, 0..1; less than nothing if there is none.
    #[func]
    fn site_near(&self, near: Vector3) -> f32 {
        let p = conv::g3(near);
        self.stage(|st| {
            let v = st.soc.towns.iter().enumerate().flat_map(|(t, s)| s.sites.iter().map(move |s| ((t as u16, s.lot), s.done)));
            v.map(|(l, d)| ((Vec3::from(st.soc.entry(l)) - p).length(), d)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(-1.0, |v| v.1)
        })
        .unwrap_or(-1.0)
    }
    /// A brick tank of water ahead with a floodgate in its face, held shut or let go.
    #[func]
    fn show_flood(&self, ahead: Vector3, open: bool) {
        let (at, dir) = (self.play.pos, conv::g3(ahead).normalize_or(Vec3::NEG_Z));
        // square it up with the grid
        let d = if dir.x.abs() > dir.z.abs() { (dir.x.signum() as i32, 0) } else { (0, dir.z.signum() as i32) };
        let s = (-d.1, d.0);
        let o = at.floor().as_ivec3();
        self.stage(|st| {
            let cell = |f: i32, r: i32, y: i32| (o.x + d.0 * f + s.0 * r, o.y + y, o.z + d.1 * f + s.1 * r);
            for f in 7..=11 {
                for r in -2i32..=2 {
                    for y in 0..5 {
                        let edge = f == 7 || f == 11 || r.abs() == 2;
                        let b = if edge && y < 4 { if f == 7 && r == 0 && y == 1 { block::SLUICE } else { block::DARK_BRICK } } else if y == 0 { block::DARK_BRICK } else if y < 4 { block::WATER } else { block::AIR };
                        let c = cell(f, r, y);
                        space::put(&st.store, c.0, c.1, c.2, b);
                        st.changed(c);
                    }
                }
            }
            if open {
                st.work_gate(cell(7, 0, 1));
            }
        });
    }
    /// A row of saplings that took years ago: one of each cross.
    #[func]
    fn show_grove(&self, ahead: Vector3, n: i64) {
        let (at, dir) = (self.play.pos, conv::g3(ahead).normalize_or(Vec3::NEG_Z));
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        self.stage(|st| {
            for i in 0..n.clamp(1, 12) as i32 {
                let p = at + dir * (13.0 + (i % 2) as f32 * 7.0) + side * (i as f32 - (n - 1) as f32 * 0.5) * 8.0;
                let y = space::footing(&mut Reader::new(&st.store), p.x, p.y + 3.0, p.z).0;
                let c = (p.x.floor() as i32, y.floor() as i32, p.z.floor() as i32);
                let k = plant::Kin { form: (i as u8 * 3 + 1) % plant::KINDS.len() as u8, leaf: (i as u8 * 5 + 2) % plant::KINDS.len() as u8, vigour: 8 + i as u8 % 8 };
                space::put(&st.store, c.0, c.1, c.2, block::SAPLING);
                st.sow(c, k.pack());
                if let Some(s) = st.sown.get_mut(&c) {
                    s.since -= bloom_core::time::DAY * 400.0;
                }
            }
            for _ in 0..n * 40 {
                st.grow_things(9.0);
            }
        });
    }
    /// Bring the night shift down on the player.
    #[func]
    fn raid(&self) -> i64 {
        let at = self.play.pos;
        self.stage(|st| st.send_raid(at) as i64).unwrap_or(0)
    }

    /// Ring the bell of the town a point is in. False where there is none.
    #[func]
    fn toll_at(&self, at: Vector3) -> bool {
        let Some(t) = self.land.as_ref().and_then(|l| l.town_at(at.x as i32, at.z as i32)).map(|t| t.place) else { return false };
        self.stage(|st| st.soc.toll(t, PLAYER)).is_some()
    }
    /// Everybody in the town a point is in feels something all at once. Says how many.
    #[func]
    fn stir(&self, at: Vector3, what: GString, v: f32) -> i64 {
        let Some(t) = self.land.as_ref().and_then(|l| l.town_at(at.x as i32, at.z as i32)).map(|t| t.place) else { return 0 };
        let who = self.stage(|st| st.soc.towns[t as usize].folk.clone()).unwrap_or_default();
        let n = who.len() as i64;
        for id in who {
            self.tweak(id as i64, what.clone(), v);
        }
        n
    }
    /// Let the seasons go by so many times as fast as the calendar has them, from the one it is
    /// now; once is with the calendar again.
    #[func]
    fn race(&mut self, times: f32) {
        if let Some(c) = self.stage(|st| {
            st.soc.clock.race(times);
            st.soc.clock
        }) {
            self.clock = c;
        }
    }
    /// Bring the night shift down on somewhere else than the player.
    #[func]
    fn raid_at(&self, at: Vector3) -> i64 {
        self.stage(|st| st.send_raid(conv::g3(at)) as i64).unwrap_or(0)
    }

    /// The buildings a people puts up: names in the order `raise_house` takes them.
    #[func]
    fn designs(culture: i64) -> VarArray {
        (0..arch::COUNT as u16).filter(|a| arch::builds(culture as u8, *a)).map(|a| vdict! { "arch" => a as i64, "name" => arch::title(a, culture as u8), "least" => arch::ARCHES[a as usize].tier.0 as i64, "most" => arch::ARCHES[a as usize].tier.1 as i64 }.to_variant()).collect()
    }
    #[func]
    fn raise_house(&self, arch_ix: i64, culture: i64, tier: i64, seed: i64, at: Vector3i, turn: i64) -> VarArray {
        self.stage(|st| {
            let (c, s) = st.raise_house(arch_ix as u16, culture as u8, tier as u8, seed as u64, (at.x, at.y, at.z), (turn & 3) as u8);
            varray![Vector3i::new(c.0, c.1, c.2), Vector2i::new(s.0, s.1)]
        })
        .unwrap_or_default()
    }
    /// How much ground a design would take up, before turning.
    #[func]
    fn house_size(arch_ix: i64, culture: i64, tier: i64, seed: i64) -> Vector2i {
        let (w, d) = bloom_core::civ::plan::footprint(&bloom_core::civ::plan::Order { arch: arch_ix as u16, culture: culture as u8, tier: tier as u8, seed: seed as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
        Vector2i::new(w, d)
    }
    #[func]
    fn fill(&self, a: Vector3i, b: Vector3i, name: GString) -> i64 {
        let s = block::by_name(&name.to_string()).unwrap_or(0);
        self.stage(|st| st.fill((a.x, a.y, a.z), (b.x, b.y, b.z), s) as i64).unwrap_or(0)
    }
    #[func]
    fn blocks() -> PackedStringArray {
        block::BLOCKS.iter().filter(|b| matches!(b.kind, block::Kind::Mat | block::Kind::Glass | block::Kind::Liquid | block::Kind::Leaves)).map(|b| GString::from(b.name)).collect::<Vec<_>>().into()
    }
    /// The number of a block, which is also the number of the item one lays it with.
    #[func]
    fn block_id(name: GString) -> i64 {
        block::by_name(&name.to_string()).map_or(0, |s| block::id(s) as i64)
    }
    /// Stand a piece of furniture.
    #[func]
    fn stand(&self, item_id: i64, at: Vector3, turn: f32, culture: i64, tier: i64) -> bool {
        let id = item_id as u16;
        self.stage(|st| match item::prop_of(id) {
            Some(k) => {
                let seed = st.rng.next_u64() as u32;
                st.stand_prop(bloom_core::world::props::Prop { id: 0, kind: k, pos: [at.x, at.y, at.z], yaw: turn, culture: culture as u8, tier: tier as u8, seed, fill: 1.0, owner: 0 })
            }
            None => {
                st.drop_at(Stack::new(id, 1), conv::g3(at) + Vec3::Y * 0.3, Vec3::ZERO);
                true
            }
        })
        .unwrap_or(false)
    }
    /// Which way a yaw faces, 0..3 from north.
    #[func]
    fn quarter(yaw: f32) -> i64 {
        facing(yaw) as i64
    }
    #[func]
    fn undress(&self, id: i64, slot: GString, off: bool) -> bool {
        let k = wardrobe::ALL_SLOTS.iter().copied().find(|k| format!("{k:?}") == slot.to_string());
        k.is_some_and(|k| self.stage(|st| st.undress(id as Id, k, off)).unwrap_or(false))
    }

    // ------------------------------------------------------------- ropes

    /// Tie somebody by `wrists waist chest ankles` to a point. Returns the rope's number.
    #[func]
    fn tie(&self, id: i64, part: GString, to: Vector3, len: f32, chain: bool) -> i64 {
        self.stage(|st| st.tie(End::At(conv::g3(to)), End::Body(id as Id, part_named(&part.to_string())), len, chain) as i64).unwrap_or(0)
    }
    #[func]
    fn rope_length(&self, rope: i64, len: f32) {
        self.stage(|st| if let Some(r) = st.ropes.iter_mut().find(|r| r.id == rope as u32) { r.len = len.clamp(0.3, 24.0) });
    }
    #[func]
    fn untie(&self, rope: i64) {
        self.stage(|st| st.untie(rope as u32));
    }
    /// Every rope there is; nothing at all when the simulation is in the middle of something.
    #[func]
    fn ropes(&self) -> Variant {
        let Some(st) = self.sim.as_ref().and_then(|s| s.stage.try_lock()) else { return Variant::nil() };
        let mut v: VarArray = st.ropes
            .iter()
            .map(|r| {
                let pts: PackedVector3Array = r.pts.iter().map(|p| conv::v3(*p)).collect::<Vec<_>>().into();
                let who = r.ends.iter().find_map(|e| if let End::Body(i, _) = e { Some(*i as i64) } else { None }).unwrap_or(0);
                let tails: PackedVector3Array = r.tails(&st).into_iter().flatten().map(conv::v3).collect::<Vec<_>>().into();
                vdict! { "id" => r.id as i64, "pts" => &pts, "tails" => &tails, "chain" => r.chain, "len" => r.len, "strain" => r.strain, "who" => who }.to_variant()
            })
            .collect();
        // (the line of a rod is one too, for whoever draws them: from its tip to the cork)
        if let Some(l) = &st.line {
            let y = &st.you;
            let on = Vec3::new(y.look.x, 0.0, y.look.z).normalize_or(Vec3::NEG_Z);
            let tip = y.eye + on * 1.1 + Vec3::Y * 0.9 - on.cross(Vec3::Y) * 0.22;
            let sag = if l.bite > 0.0 { 0.0 } else { 0.10 * (l.at - tip).length() };
            let dip = Vec3::Y * if l.bite > 0.0 { -0.16 + 0.08 * (st.time * 19.0).sin() } else { 0.03 * (st.time * 2.1).sin() };
            let mut pts: Vec<Vector3> = (0..=10).map(|k| k as f32 / 10.0).map(|k| conv::v3(tip.lerp(l.at + dip + Vec3::Y * 0.12, k) - Vec3::Y * sag * (1.0 - (2.0 * k - 1.0).powi(2)))).collect();
            pts.push(conv::v3(l.at + dip - Vec3::Y * 0.06));
            v.push(&vdict! { "id" => 0, "pts" => &PackedVector3Array::from(pts), "tails" => &PackedVector3Array::new(), "chain" => false, "len" => 0.0, "strain" => if l.bite > 0.0 { 1.0 } else { 0.0 }, "who" => 0, "thin" => 0.22 }.to_variant());
        }
        v.to_variant()
    }
    /// What is at a spot, by its name.
    #[func]
    fn block_at(&self, at: Vector3) -> GString {
        let Some(t) = &self.terrain else { return GString::new() };
        let store = t.bind().store.clone();
        store.get(at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32).map_or(GString::new(), |s| GString::from(block::BLOCKS[(block::id(s) as usize).min(block::BLOCKS.len() - 1)].name))
    }
    /// For testing: three blocks one on another in the air, that nobody else would have put there.
    #[func]
    fn show_marks(&self, at: Vector3) {
        self.stage(|st| {
            for (k, b) in [block::RED_BRICK, block::OAK_LOG, block::GLASS].into_iter().enumerate() {
                let c = (at.x.floor() as i32, at.y.floor() as i32 + k as i32, at.z.floor() as i32);
                space::put(&st.store, c.0, c.1, c.2, b);
                st.changed(c);
            }
        });
    }

    // ------------------------------------------------------------- under the skin

    /// How the whole machine is running.
    #[func]
    fn vitals(&self) -> VarDictionary {
        let Some(sim) = &self.sim else { return VarDictionary::new() };
        let ms = sim.out.lock().ms;
        let Some(st) = sim.stage.try_lock() else { return VarDictionary::new() };
        let bodies = st.live.iter().flatten().count();
        let (sites, ropes) = (st.soc.towns.iter().map(|t| t.sites.len()).sum::<usize>(), st.ropes.len());
        let mut d = vdict! {
            "ms" => ms, "bodies" => bodies as i64, "souls" => st.soc.count() as i64, "lost" => st.lost as i64, "found" => st.found as i64, "things" => st.things.len() as i64, "ropes" => ropes as i64, "sites" => sites as i64,
            "pace" => st.soc.pace, "beasts" => st.beasts() as i64, "machines" => st.machines() as i64, "strewn" => st.bits.len() as i64,
        };
        let chores: VarArray = CHORES.iter().zip(st.laps.now.iter().zip(&st.laps.worst)).map(|(n, (a, b))| vdict! { "name" => *n, "now" => *a, "worst" => *b }.to_variant()).collect();
        d.set("chores", &chores);
        drop(st);
        if let Some(t) = &self.terrain {
            let t = t.bind();
            d.set("columns", t.store.cols.read().len() as i64);
            d.set("waiting", t.waiting() as i64);
        }
        let (n, parts) = self.quick.count();
        d.set("moving", n as i64);
        d.set("parts", parts as i64);
        d
    }

    /// One head, opened: what it senses, how it weighs things, what it means to do.
    #[func]
    fn inner(&self, id: i64) -> VarDictionary {
        let Some(sim) = &self.sim else { return VarDictionary::new() };
        let Some(st) = sim.stage.try_lock() else { return VarDictionary::new() };
        let id = id as Id;
        let s = &st.soc;
        if id < 2 || id as usize >= s.people.len() {
            return VarDictionary::new();
        }
        let p = s.p(id);
        let mut d = vdict! { "name" => p.name().as_str(), "status" => s.status(id).as_str() };
        let m = s.moment(id);
        if let Some(ph) = &p.pheno {
            let net = &s.nets[(p.culture as usize).min(s.nets.len() - 1)];
            let t = net.think(mind::senses(p, ph, &s.clock, &m));
            let arr = |v: &[f32]| PackedFloat32Array::from(v.to_vec());
            d.set("x", &arr(&t.x));
            d.set("h", &arr(&t.h));
            d.set("y", &arr(&t.y));
            let (a, b, ..) = net.weights();
            d.set("a", &arr(a));
            d.set("b", &arr(b));
            d.set("learned", net.seen as i64);
            d.set("surprise", net.surprise);
            let w: VarArray = mind::weigh(p, ph, &s.clock, &m, &t).into_iter().take(7).map(|(g, v, why)| vdict! { "goal" => g.text(), "v" => v, "why" => why }.to_variant()).collect();
            d.set("weigh", &w);
        }
        let Some(a) = st.get(id) else { return d };
        d.set("eye", conv::v3(a.eye()));
        d.set("look", conv::v3(a.look()));
        d.set("feet", conv::v3(a.pos));
        d.set("lit", a.lit);
        d.set("react", format!("{:?}", a.react).split([' ', '{']).next().unwrap_or(""));
        d.set("stance", format!("{:?}", a.stance).as_str());
        d.set("act", a.act.name());
        d.set("focus", conv::v3(a.focus.at));
        d.set("pull", if a.focus.until > st.time { a.focus.pull } else { 0.0 });
        if let Some(q) = &a.spotted {
            d.set("spotted", format!("{}, {:.0} m", q.what, (q.at - a.eye()).length()).as_str());
        }
        if let Some(q) = &a.face {
            let left = q.find.and_then(|(t, k)| s.towns.get(t as usize)?.finds.iter().find(|f| f.id == k)).map_or(String::new(), |f| format!("; {:.0} left of it", f.left));
            d.set("face", format!("{} at {}, {}, {} ({:?}, {:.0} s){left}", block::BLOCKS[block::id(q.what) as usize].name, q.at[0], q.at[1], q.at[2], q.phase, q.t).to_lowercase().as_str());
        }
        let seen: VarArray = a.seen.iter().map(|q| vdict! { "id" => q.id as i64, "name" => if q.id == PLAYER { "you".to_string() } else if (q.id as usize) < s.people.len() { s.p(q.id).given.clone() } else { st.beast(q.id).map_or("something".into(), |c| c.kind().name.to_string()) }.as_str(), "at" => conv::v3(q.at), "sure" => q.sure, "clear" => q.clear }.to_variant()).collect();
        d.set("seen", &seen);
        // (a touch glows where it landed: at the height that part of them is, whoever they are, and as they are standing, sitting or lying)
        let up = |q: Part| { let l = &a.level; let k = match a.stance { Stance::Sit => l.sit, Stance::Floor => l.floor, Stance::Kneel => l.kneel, Stance::Crouch => l.crouch, Stance::Crawl => l.crawl, _ => l.stand }; part_height(q) * k / l.stand.max(0.1) };
        let side = |q: Part| match q { Part::EyeR | Part::UpArmR | Part::ForeArmR | Part::HandR | Part::ThighR | Part::ShinR | Part::FootR => 0.16, Part::EyeL | Part::UpArmL | Part::ForeArmL | Part::HandL | Part::ThighL | Part::ShinL | Part::FootL => -0.16, _ => 0.0 };
        let felt: VarArray = a.felt.iter().map(|q| { let (much, who) = bloom_core::life::touch::told(s, a, q); vdict! { "part" => q.part.name(), "kind" => format!("{:?}", q.kind).as_str(), "force" => q.force, "t" => q.t, "minds" => much, "who" => who.as_str(), "at" => conv::v3(a.lie.map_or(a.pos + Vec3::Y * (a.low() + a.seat + a.tall * up(q.part)) + Vec3::new(a.yaw.cos(), 0.0, -a.yaw.sin()) * side(q.part), |l| l.transform_point3(Vec3::Y * 0.2))) }.to_variant() }).collect();
        d.set("felt", &felt);
        let way: PackedVector3Array = a.way.iter().skip(a.wi).map(|w| conv::v3(w.at)).collect::<Vec<_>>().into();
        d.set("way", &way);
        let plan: PackedStringArray = a.plan.iter().take(6).map(|q| GString::from(&step_text(q, &st))).collect::<Vec<_>>().into();
        d.set("plan", &plan);
        let eyes = p.body.eyes();
        d.set("eyes", Vector2::new(eyes[1], eyes[0]));
        if let Some(f) = a.wield.facts() {
            let w = &a.wield;
            let what = format!("{:?}", w.what).split('(').next().unwrap_or("").to_lowercase();
            d.set("arm", format!("{}, {what}{}{}, knows it {:.0}%", f.name, if f.load > 0 { format!(", {} of {} in it", w.load, f.load) } else { String::new() }, if w.jammed { ", stuck" } else { "" }, p.know(&f) * 100.0).as_str());
        }
        // ---- where they take themselves to be
        d.set("room", a.scene.room as i64);
        d.set("free", a.scene.free);
        d.set("doors", a.scene.doors.len() as i64);
        d.set("alike", a.scene.alike as i64);
        d.set("crowded", p.crowded);
        d.set("ploy", format!("{:?}", a.ploy).split([' ', '(', '{']).next().unwrap_or("").to_lowercase().as_str());
        let held = p.plight.as_deref();
        d.set("sure", held.map_or(0.0, |q| q.sure));
        d.set("hope", held.map_or(1.0, |q| q.hope));
        let mut signs: Vec<_> = held.map(|q| q.signs.clone()).unwrap_or_default();
        signs.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let signs: VarArray = signs.iter().map(|(k, v)| vdict! { "text" => k.text(), "v" => *v }.to_variant()).collect();
        d.set("signs", &signs);
        d.set("word", p.word.as_ref().map_or(String::new(), |w| s.tell(&w.m)).as_str());
        d
    }
    /// What is going up near the player: the next blocks to be laid (`cells`), and the next to be cleared away (`dig`).
    #[func]
    fn building_sites(&self) -> VarArray {
        let Some(l) = &self.land else { return VarArray::new() };
        let r = l.rising.read();
        r.iter()
            .filter_map(|(k, r)| {
                let at = r.cells.first()?.0;
                let d = (at[0] as f32 - self.play.pos.x).hypot(at[2] as f32 - self.play.pos.z);
                (d < 90.0).then(|| {
                    let next = |air: bool, n: usize| -> PackedVector3Array { r.cells.iter().zip(&r.laid).filter(|c| !*c.1 && (c.0 .1 == block::AIR) == air).take(n).map(|c| Vector3::new(c.0 .0[0] as f32, c.0 .0[1] as f32, c.0 .0[2] as f32)).collect::<Vec<_>>().into() };
                    let (cells, dig) = (next(false, 260), next(true, 160));
                    let done = r.laid.iter().filter(|b| **b).count() as f32 / r.laid.len().max(1) as f32;
                    vdict! { "lot" => Vector2i::new(k.0 as i32, k.1 as i32), "cells" => &cells, "dig" => &dig, "done" => done }.to_variant()
                })
            })
            .collect()
    }
    /// Have the nearest empty plot built on, starting now.
    #[func]
    fn break_ground(&self) -> GString {
        let (x, z) = (self.play.pos.x, self.play.pos.z);
        self.stage(|st| {
            let land = st.soc.land.clone();
            let t = land.town_at(x as i32, z as i32)?;
            let (_, k) = t.lots.iter().enumerate().filter(|(i, l)| l.plot > 0 && !land.stands((t.place, *i as u16)) && !st.soc.towns[t.place as usize].sites.iter().any(|s| t.lots[s.lot as usize].plot == l.plot)).map(|(i, l)| ((l.stand.x as f32 - x).hypot(l.stand.z as f32 - z), i)).min_by(|a, b| a.0.total_cmp(&b.0))?;
            st.soc.break_ground(t.place, k as u16, 0.5);
            Some(GString::from(&format!("a {}", arch::title(t.lots[k].order.arch, t.culture))))
        })
        .flatten()
        .unwrap_or_default()
    }

    #[func]
    fn sense_names() -> PackedStringArray {
        mind::SENSES.iter().map(|s| GString::from(*s)).collect::<Vec<_>>().into()
    }
    #[func]
    fn goal_names() -> PackedStringArray {
        Goal::ALL.iter().map(|g| GString::from(&format!("{g:?}"))).collect::<Vec<_>>().into()
    }
    /// How well something is seen at an angle from the line of sight, and how far.
    #[func]
    fn vision(ang: f32) -> Vector2 {
        Vector2::new(sense::field(ang), sense::SIGHT)
    }
    /// People who failed to get where they were going: from, to.
    #[func]
    fn woes(&self) -> PackedVector3Array {
        self.stage(|st| st.woes.iter().flat_map(|w| [conv::v3(w.1), conv::v3(w.2)]).collect::<Vec<_>>()).unwrap_or_default().into()
    }
}

/// Where on a standing body a part is, as a share of its height.
fn part_height(p: Part) -> f32 {
    match p {
        Part::Head => 0.90, Part::EyeR | Part::EyeL => 0.82, Part::Neck => 0.75, Part::Chest => 0.66, Part::Belly => 0.56, Part::Hips => 0.50,
        Part::UpArmR | Part::UpArmL => 0.66, Part::ForeArmR | Part::ForeArmL => 0.56, Part::HandR | Part::HandL => 0.48, Part::ThighR | Part::ThighL => 0.36, Part::ShinR | Part::ShinL => 0.16, Part::FootR | Part::FootL => 0.03,
    }
}
