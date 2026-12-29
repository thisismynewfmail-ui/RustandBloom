//! Weapons in conversation: what somebody would call one, what comes to mind about them when two people stop to
//! talk, what is said back, and what is different afterwards.
//!
//! The words are in `life/lines.rs`. Here is worked out who is speaking, about which weapon, how well they know it and
//! what was once done to them with such a thing ([`Matter`]), so that a line can say *not the arm again* and mean it.
//! Nobody calls a thing by a name they could not know: whoever grew up with cartridges sees a revolver, somebody
//! else a gun of some sort, and what fell with the star is some sort of red lamp.
//!
//! What is said has consequences ([`Society::take_in`]). Whoever is told what a thing is knows a little more about
//! such things; whoever is sat with a while is a little less afraid; what is sold has changed hands.

use super::after;
use super::arms::Dread;
use super::folk;
use super::item::*;
use super::lines::{self, lines};
use super::med::Part;
use super::mind::Goal;
use super::person::{Id, *};
use super::society::Society;
use super::stage::{slung, Stage};
use super::talk::{Carried, Say, Topic};
use crate::anim::clip::Act;
use crate::genome::Pheno;
use crate::rng::{hash01, Rng};
use crate::time::DAY;
use bloom_arms::name::{called, has_own, vowel};
use bloom_arms::{Era, Load, Weapon};
use glam::Vec3;
use std::sync::Arc;

// ----------------------------------------------------------------------- what they would call it

/// "an arc thrower", "a whip".
pub fn art(n: &str) -> String {
    format!("{} {n}", if vowel(n) { "an" } else { "a" })
}

/// The name of a colour, as anybody would say it of a thing across the street.
fn colour(hex: u32) -> &'static str {
    let [r, g, b] = [16, 8, 0].map(|s| (hex >> s & 255) as f32 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let c = hi - lo;
    if hi < 0.22 { return "black" }
    if c < 0.10 { return if hi > 0.78 { "white" } else { "grey" } }
    let h = if hi == r { ((g - b) / c).rem_euclid(6.0) } else if hi == g { (b - r) / c + 2.0 } else { (r - g) / c + 4.0 } * 60.0;
    match h as i32 { 0..=14 | 345.. => "red", 15..=39 => if hi < 0.62 { "brown" } else { "copper" }, 40..=68 => if hi < 0.6 { "brown" } else { "yellow" }, 69..=165 => "green", 166..=255 => "blue", 256..=290 => "violet", _ => "pink" }
}

impl Person {
    /// Do they know whose work it is when they see it? Their own people's they grew up with, some callings see
    /// everybody's, and what they have had in their hands they remember.
    pub fn knows_make(&self, m: Maker) -> bool {
        let strange = matches!(m, Maker::Visitor | Maker::Elder | Maker::Husbandry);
        let trade = matches!(self.role, Role::Soldier | Role::Captain | Role::Guard | Role::Raider | Role::Smith | Role::Mechanic | Role::Engineer | Role::Trader | Role::Hunter | Role::Explorer);
        m == Maker::Nobody || self.lore.maker(m) > 0.12 || trade && !strange || Maker::of_people(self.arms_of()).iter().any(|q| q.0 == m && q.1 >= 0.15) || m == Maker::Husbandry && self.role == Role::Stock
    }

    /// The word they have for a kind of weapon.
    pub fn word_for(&self, c: Class) -> &'static str {
        let k = self.know(&Piece::plain(c).facts());
        match c {
            // (to whoever keeps cattle it is one, however well they know it; to the watch it is a tool of the trade)
            Class::Prod | Class::Stick if k < 0.45 || !self.role.armed() => "cattle prod",
            Class::Baton if k < 0.45 => "cattle prod",
            _ if !c.flies() || matches!(c, Class::Bow | Class::Crossbow | Class::Scatter) => c.name(),
            Class::Ray | Class::Rail | Class::Arc | Class::Emitter | Class::Flamer if k < 0.18 => "contraption",
            Class::Rotary | Class::Thumper | Class::Long if k < 0.25 => "big gun",
            _ if k < 0.22 => "gun",
            _ => c.name(),
        }
    }
    /// One of that kind, as they would put it into a sentence: "a revolver", "one of those cattle prods", "a gun of
    /// some sort".
    pub fn one_of(&self, c: Class) -> String {
        match self.word_for(c) { "cattle prod" => "one of those cattle prods".into(), "gun" => "a gun of some sort".into(), "contraption" => "one of those contraptions".into(), n => art(n) }
    }
    /// This one, seen on somebody else: its name if everybody has heard of it, whose work it is if they can tell, and
    /// if they have never seen the like, what it looks like.
    pub fn calls(&self, w: &Weapon) -> String {
        let p = &w.piece;
        if self.bag.iter().any(|s| s.piece == Some(*p)) {
            return called(w);
        }
        if !self.sees_weapon(w) {
            let what = ["lamp", "contraption", "box", "instrument", "ornament"][(p.seed >> 5) as usize % 5];
            let does = match p.load { Load::Hum => " that hums", Load::Star => " that glows", Load::Rime => " that smokes with cold", Load::Vitriol => " that drips", Load::Spark => " that crackles", _ => "" };
            return format!("some sort of {} {what}{does}", colour(p.hues()[0]));
        }
        if !self.knows_make(p.maker) {
            return self.one_of(p.class);
        }
        if p.story != 0 {
            return called(w);
        }
        match p.maker { Maker::Nobody => art(p.class.name()), m => format!("{} {}", art(self.word_for(p.class)), m.of()) }
    }

    /// What they would give for one they cannot get out of their head.
    pub fn bid(&self, w: &Weapon) -> f32 {
        let want = self.lore.wish.filter(|q| q.piece == Some(w.piece)).map_or(0.4, |q| q.want);
        round((w.value * (0.70 + 0.55 * want)).min(self.coins * 0.85)).min(self.coins.floor()).max(1.0)
    }
    /// And what somebody would have to be given for theirs. Nothing: it is not for sale.
    pub fn asks(&self, w: &Weapon, now: f64) -> Option<f32> {
        let arms = self.bag.iter().filter(|s| s.arms().is_some_and(|p| !p.class.is_tool())).count();
        // nobody sells what they do their work with, nor what they are fond of
        let fond = self.fancy(w, now);
        if self.role.armed() && arms < 2 || fond > 0.55 || !self.bag.iter().any(|s| s.piece == Some(w.piece)) {
            return None;
        }
        let poor = (1.0 - self.coins / 30.0).clamp(0.0, 1.0);
        Some(round(w.value * (1.0 + 0.6 * fond.max(0.0) + if has_own(&w.piece) { 0.1 } else { 0.0 } - 0.25 * poor + if self.has_tag("greedy") { 0.2 } else { 0.0 })).max(1.0))
    }
}

/// As near as people reckon who are talking money: the more of it, the rounder.
pub fn round(n: f32) -> f32 {
    let to = match n { n if n < 20.0 => 1.0, n if n < 100.0 => 5.0, n if n < 1000.0 => 10.0, _ => 100.0 };
    (n / to).round() * to
}
/// What `id` would want of `to` for this one, whether it hangs on them or in the shop they are minding.
pub fn asked(s: &Society, id: Id, to: Id, w: &Weapon) -> Option<f32> {
    let (q, me) = (s.p(id), s.p(to));
    if q.bag.iter().any(|x| x.piece == Some(w.piece)) {
        return q.asks(w, s.clock.t);
    }
    shelf(s, id).any(|p| p == w.piece).then(|| {
        // (as over the counter: what it fetches in this town, and who is asking)
        let i = id_of(w.piece.class);
        let local = (s.towns[q.town as usize].market.price(i) / def(i).value.max(0.01)).clamp(0.4, 3.5);
        let like = q.tie(to).map_or(0.0, |t| t.like);
        round(w.value * local * (1.32 - 0.26 * me.skill(Skill::Trade) - 0.16 * like + if q.has_tag("greedy") { 0.12 } else { 0.0 })).max(1.0)
    })
}
/// So many, in words, as people say prices: round, where it is a lot.
pub fn count(n: f32) -> String {
    const ONES: [&str; 20] = ["nothing", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let n = round(n.max(0.0)) as u32;
    let small = |n: u32| match n { 0..=19 => ONES[n as usize].to_string(), _ if n % 10 == 0 => TENS[(n / 10) as usize].into(), _ => format!("{}-{}", TENS[(n / 10) as usize], ONES[(n % 10) as usize]) };
    let many = |n: u32| if n == 1 { "a".to_string() } else { small(n) };
    match n {
        0..=99 => small(n),
        100..=999 => if n % 100 == 0 { format!("{} hundred", many(n / 100)) } else { format!("{} hundred and {}", many(n / 100), small(n % 100)) },
        1000..=19_999 => if n % 1000 == 0 { format!("{} thousand", many(n / 1000)) } else { format!("{} thousand {} hundred", many(n / 1000), small(n % 1000 / 100)) },
        _ => "more than I can count".into(),
    }
}
/// How long ago, as one would mention it.
pub fn ago(days: f64) -> String {
    match days { d if d < 0.05 => "just now".into(), d if d < 0.5 => "a few hours ago".into(), d if d < 1.5 => "yesterday".into(), d if d < 6.5 => format!("{} days ago", count(d.round() as f32)), d if d < 13.0 => "last week".into(), d if d < 40.0 => "some weeks ago".into(), d if d < 72.0 => "last year".into(), _ => "years ago".into() }
}
/// A part of somebody, as they would say where it hurts.
pub fn place(p: Part) -> &'static str {
    match p {
        Part::Head => "head", Part::EyeR | Part::EyeL => "eye", Part::Neck => "neck", Part::Chest => "chest", Part::Belly => "belly", Part::Hips => "hip",
        Part::UpArmR | Part::ForeArmR | Part::UpArmL | Part::ForeArmL => "arm", Part::HandR | Part::HandL => "hand", Part::ThighR | Part::ShinR | Part::ThighL | Part::ShinL => "leg", Part::FootR | Part::FootL => "foot",
    }
}
/// With what, when nobody can say which: "a bullet", "current".
pub fn with_what(h: How) -> &'static str {
    match h {
        How::Blunt => "their fists", How::Edge => "a blade", How::Point => "something with a point on it", How::Shock => "one of those cattle prods", How::Gun | How::Heavy => "a gun", How::Bow => "an arrow", How::Shot => "a shotgun", How::Club => "a club", How::Crush => "something heavy",
        How::Whip => "a whip", How::Fire => "fire", How::Cold => "something so cold it burnt", How::Acid => "acid", How::Plasma | How::Beam => "a light", How::Sonic => "a noise", How::Force => "something nobody could see", How::Toxin => "a needle", How::Blast => "a bomb",
    }
}
/// What is in it, to somebody who might buy it.
fn boast_of(l: Load) -> &'static str {
    match l {
        Load::Plain => "it goes where it's pointed", Load::Spark => "it bites again after it's bitten", Load::Ember => "whatever it hits, it lights", Load::Rime => "it freezes them where they stand", Load::Vitriol => "it goes on eating long after it's landed", Load::Star => "it burns like something off a star",
        Load::Hum => "you feel it in your teeth before you hear it", Load::Shove => "it puts them on the other side of the street", Load::Sting => "one scratch, and wait", Load::Burst => "it goes off, and then it goes off again", Load::Marrow => "it's fed on something, and I've never asked what",
    }
}

// ----------------------------------------------------------------------- what is being talked about

/// Who is speaking, and about what, as far as they can tell.
pub struct Matter<'a> {
    pub me: &'a Person,
    pub you: &'a Person,
    /// the other one's number; 0 is nobody in particular
    pub b: Id,
    /// which one it is about, if that can be told, and if not, which kind
    pub w: Option<Arc<Weapon>>,
    pub class: Option<Class>,
    /// how well they would manage with it
    pub know: f32,
    /// what was done to them with such a thing, how often, and whether it was whoever they are talking to
    pub sore: Option<Dread>,
    pub times: u16,
    pub yours: bool,
    pub like: f32,
    pub known: f32,
    kin: Kin,
    /// "arm" or "leg", when it is about one that will not answer
    pub limb: &'a str,
    nature: Arc<Pheno>,
    k: Say,
    s: &'a Society,
    now: f64,
}

/// The weapon somebody means, among those one of them has on them.
fn meant(p: &Person, x: &str, k: Say, me: &Person) -> Option<Arc<Weapon>> {
    let v: Vec<(&Stack, Arc<Weapon>)> = p.bag.iter().filter_map(|s| Some((s, s.facts()?))).collect();
    let dearest = |v: &mut dyn Iterator<Item = &(&Stack, Arc<Weapon>)>| v.max_by(|a, b| a.1.value.total_cmp(&b.1.value)).map(|q| q.1.clone());
    if !x.is_empty() {
        return v.iter().find(|q| q.1.name == x).map(|q| q.1.clone()).or_else(|| dearest(&mut v.iter().filter(|q| q.1.piece.class.name() == x)));
    }
    match k {
        Say::Dry => dearest(&mut v.iter().filter(|q| q.1.piece.class.flies() && q.0.data == 0)).or_else(|| dearest(&mut v.iter().filter(|q| q.1.piece.class.flies()))),
        Say::Jam => v.iter().filter(|q| q.1.piece.class.flies()).max_by(|a, b| a.1.jam.total_cmp(&b.1.jam)).map(|q| q.1.clone()),
        // the strangest of them, whatever that is
        Say::What | Say::Puzzle | Say::Oops | Say::Dunno => v.iter().filter(|q| !q.1.piece.class.is_tool()).min_by(|a, b| me.know(&a.1).total_cmp(&me.know(&b.1))).map(|q| q.1.clone()),
        _ => dearest(&mut v.iter()),
    }
}
/// What stands for sale behind whoever is minding a shop, if any of it is weapons.
pub fn shelf(s: &Society, a: Id) -> impl Iterator<Item = Piece> + '_ {
    let q = s.p(a);
    q.post.and_then(|p| s.lots.get(&(p.town, p.lot))).filter(|f| folk::sells(f.trade) && (f.owner == a || f.staff.contains(&a))).into_iter().flat_map(|f| f.stock.iter().filter_map(|x| x.piece)).filter(|p| !p.class.is_tool())
}

impl<'a> Matter<'a> {
    /// `a` to `b`, about the one called `x`, or whichever fits.
    pub fn between(s: &'a Society, a: Id, b: Id, k: Say, x: &'a str) -> Matter<'a> {
        use Say::*;
        let (me, you, now) = (s.p(a), s.p(b), s.clock.t);
        let mine = matches!(k, Warn | Mine | Puzzle | Dry | Jam | Oops | Offer | Boast | Huff | Explain | Dunno | Kept | Low | Done);
        let about = matches!(k, Still | Dreamt | Asleep | Struck | Flinch | After | Same | Console | Numb | Burning | Never | Unrest);
        let mut w = if about { None } else { meant(if mine { me } else { you }, x, k, me) };
        if w.is_none() && !about && !x.is_empty() {
            // on neither of them: then it is in the shop, or it has just changed hands
            w = [a, b].into_iter().flat_map(|i| shelf(s, i)).map(|p| p.facts()).find(|f| f.name == x).or_else(|| meant(if mine { you } else { me }, x, k, me));
        }
        if w.is_none() && matches!(k, Covet | Want | Nice | Tease) {
            // (somebody else's wish, when one is laughed at for it)
            w = if k == Tease { you } else { me }.lore.wish.and_then(|q| q.piece).map(|p| p.facts()).filter(|f| x.is_empty() || f.name == x || f.piece.class.name() == x);
        }
        let class = w.as_ref().map(|w| w.piece.class).or_else(|| Class::ALL.iter().copied().find(|c| c.name() == x));
        // which of the things that have been done to them this is about
        let harm = class.map(|c| c.base().harm);
        let like = |d: &Dread| d.now(now) * if d.class.is_some() && d.class == class { 1.0 } else if Some(d.how) == harm { 0.7 } else { 0.12 };
        let sore = if k == Struck { me.lore.dread.iter().max_by(|a, b| a.when.total_cmp(&b.when)) } else { me.lore.dread.iter().max_by(|a, b| like(a).total_cmp(&like(b))) }.copied();
        let class = class.or(if about { sore.and_then(|d| d.class) } else { None });
        let know = w.as_ref().map_or_else(|| class.map_or(0.0, |c| me.know(&Piece::plain(c).facts())), |w| me.know(w));
        let t = me.tie(b).copied().unwrap_or(Tie::new(b, now));
        Matter { me, you, b, w, class, know, sore, times: sore.map_or(0, |d| d.times), yours: b != 0 && sore.is_some_and(|d| d.by == b), like: t.like, known: t.known, kin: t.kin, limb: if k == Numb && !x.is_empty() { x } else { "arm" }, nature: me.nature(), k, s, now }
    }

    /// Would anybody use this word of them?
    pub fn is(&self, t: &str) -> bool {
        let q = &self.nature.temper;
        self.me.has_tag(t)
            || match t {
                "anxious" => q.neuro > 0.82 && q.self_control < 0.5,
                "steady" => q.self_control > 0.74 && q.neuro < 0.45,
                "hot-tempered" => q.aggro > 0.84,
                "gentle" => q.aggro < 0.18 && q.agree > 0.6,
                "kind" => q.agree > 0.82 && q.empathy > 0.6,
                "shy" => q.extra < 0.14,
                "curious" => q.open > 0.86,
                "clever" => q.learn > 0.88,
                _ => false,
            }
    }
    // ---- trades, in the lumps they come in
    fn does(&self, v: &[Role]) -> bool { v.contains(&self.me.role) }
    pub fn law(&self) -> bool { self.me.role.law() && self.me.role != Role::Soldier }
    pub fn fights(&self) -> bool { self.does(&[Role::Soldier, Role::Gladiator, Role::Raider, Role::Hunter, Role::Trainer]) }
    pub fn smith(&self) -> bool { self.does(&[Role::Smith, Role::Mechanic, Role::Engineer]) }
    pub fn healer(&self) -> bool { self.does(&[Role::Medic, Role::Nurse, Role::Apothecary]) }
    pub fn holy(&self) -> bool { self.does(&[Role::Priest, Role::Monk]) }
    pub fn feeds(&self) -> bool { self.does(&[Role::Baker, Role::Cook, Role::Butcher, Role::Miller, Role::Dairy, Role::Brewer]) }
    pub fn sells(&self) -> bool { self.does(&[Role::Keeper, Role::Trader, Role::Banker, Role::Jeweller, Role::Dealer]) }
    pub fn reads(&self) -> bool { self.does(&[Role::Teacher, Role::Scholar, Role::Librarian, Role::Scribe, Role::Clerk, Role::Printer]) }
    pub fn pours(&self) -> bool { self.does(&[Role::Barkeep, Role::Barista, Role::Waiter]) }
    pub fn rules(&self) -> bool { self.does(&[Role::Mayor, Role::Ruler, Role::Judge]) }
    pub fn idle(&self) -> bool { self.does(&[Role::Beggar, Role::Wanderer, Role::None]) }
    pub fn land(&self) -> bool { self.does(&[Role::Farmer, Role::Herder, Role::Beekeeper, Role::Gardener]) }
    pub fn plays(&self) -> bool { self.does(&[Role::Minstrel, Role::Actor, Role::Dancer, Role::Painter]) }
    pub fn digs(&self) -> bool { self.does(&[Role::Miner, Role::Mason, Role::Labourer, Role::Builder]) }
    // ---- weapons, likewise
    pub fn harm(&self) -> Option<How> { self.w.as_ref().map(|w| w.harm).or(self.class.map(|c| c.base().harm)) }
    pub fn flies(&self) -> bool { self.class.is_some_and(|c| c.flies()) }
    pub fn gun(&self) -> bool { self.harm().is_some_and(|h| h.lead()) }
    pub fn shock(&self) -> bool { self.harm() == Some(How::Shock) }
    pub fn fire(&self) -> bool { self.class == Some(Class::Flamer) }
    pub fn big(&self) -> bool { matches!(self.class, Some(Class::Rotary | Class::Thumper | Class::Rail)) }
    pub fn string(&self) -> bool { matches!(self.class, Some(Class::Bow | Class::Crossbow)) }
    pub fn blade(&self) -> bool { matches!(self.harm(), Some(How::Edge | How::Point)) }
    pub fn blunt(&self) -> bool { matches!(self.harm(), Some(How::Club | How::Crush | How::Blunt)) }
    pub fn star(&self) -> bool { self.w.as_ref().is_some_and(|w| w.era == Era::Star) }
    pub fn rough(&self) -> bool { self.w.as_ref().is_some_and(|w| w.piece.grade == 0 || matches!(w.piece.maker, Maker::Gutter | Maker::Tarnish | Maker::Nobody)) }
    pub fn of(&self, m: Maker) -> bool { self.w.as_ref().is_some_and(|w| w.piece.maker == m) }
    /// they can tell whose work it is
    pub fn knows(&self) -> bool { self.w.as_ref().is_some_and(|w| self.me.knows_make(w.piece.maker)) }
    /// it has a name that is nobody else's
    pub fn own_name(&self) -> bool { self.w.as_ref().is_some_and(|w| has_own(&w.piece)) }
    pub fn peculiar(&self) -> bool { self.w.as_ref().is_some_and(|w| w.piece.load != Load::Plain || w.piece.quirk[0] != 0) }
    // ---- and what was done to them
    pub fn sore_from(&self, h: How) -> bool { self.sore.is_some_and(|d| d.how == h) }
    pub fn sore_lead(&self) -> bool { self.sore.is_some_and(|d| d.how.lead()) }
    pub fn hand(&self) -> bool { self.sore.is_some_and(|d| matches!(place(d.part), "arm" | "hand")) }
    pub fn leg(&self) -> bool { self.sore.is_some_and(|d| matches!(place(d.part), "leg" | "foot")) }
    /// how long ago
    pub fn days(&self) -> f64 { self.sore.map_or(1e6, |d| (self.now - d.when) / DAY) }
    /// it can be heard doing nothing
    pub fn hums(&self) -> bool { self.w.as_ref().is_some_and(|w| w.piece.load == Load::Hum || w.era == Era::Star) || matches!(self.class, Some(Class::Arc | Class::Emitter)) }
    /// somebody did it, and did not only happen to be there
    pub fn blame(&self) -> bool { self.sore.is_some_and(|d| d.by != 0 && d.by != self.me.id) }
    pub fn who_known(&self) -> bool { !self.yours && self.blame() && self.sore.is_some_and(|d| d.by == PLAYER || d.by != 0 && self.me.tie(d.by).is_some_and(|t| t.known > 0.06)) }
    pub fn have_known(&self) -> bool { self.me.lore.wish.is_some_and(|q| q.whose != 0 && q.whose != self.me.id && q.whose != self.b && (q.whose == PLAYER || self.me.tie(q.whose).is_some_and(|t| t.known > 0.06))) }
    pub fn kin_child(&self) -> bool { self.kin == Kin::Child }
    pub fn kin_spouse(&self) -> bool { matches!(self.kin, Kin::Spouse | Kin::Sweetheart) }

    /// With what, as they would put it.
    pub fn with(&self) -> String {
        match self.sore { Some(Dread { class: Some(c), .. }) => self.me.one_of(c), Some(d) => with_what(d.how).into(), None => self.class.map_or("one of those".into(), |c| self.me.one_of(c)) }
    }
    /// The words in braces that only make sense here.
    fn fill(&self, t: &str) -> String {
        let mut o = String::with_capacity(t.len() + 24);
        let mut rest = t;
        while let Some(a) = rest.find('{') {
            o += &rest[..a];
            let Some(b) = rest[a..].find('}') else { break };
            let k = &rest[a + 1..a + b];
            let w = self.w.as_ref();
            let word = match k {
                "thing" => match (w, self.class) { (Some(w), _) if !self.me.sees_weapon(w) => "thing".to_string(), (_, Some(c)) => self.me.word_for(c).into(), _ => "thing".into() },
                "a" => w.map_or_else(|| self.class.map_or("something".into(), |c| self.me.one_of(c)), |w| self.me.calls(w)),
                "kind" => w.map_or_else(|| self.class.map_or("something".into(), |c| art(c.name())), |w| if has_own(&w.piece) { format!("{} called {}", art(w.piece.class.name()), called(w)) } else { called(w) }),
                "name" => w.map_or_else(|| self.class.map_or("this".into(), |c| art(c.name())), |w| called(w)),
                "feed" => self.class.map_or("shot", |c| match feed(c) { ROUND | HEAVY_ROUND => "cartridges", SHELL => "shells", POWDER_SHOT => "powder", STAR_JAR => "jars", CELL => "cells", FUEL => "fuel", BOMB => "bombs", ARROW => "arrows", _ => "nerve" }).into(),
                "does" => w.map_or("it does what it's for".into(), |w| if w.piece.load != Load::Plain { boast_of(w.piece.load).to_string() } else { bloom_arms::quirk::at(w.piece.quirk[0]).map_or("it goes where it's pointed", |q| q.line).to_string() }),
                "price" => w.map_or("a fair bit".into(), |w| count(self.price(w))),
                "part" => self.sore.map_or("arm", |d| place(d.part)).into(),
                "with" => self.with(),
                "who" => self.sore.map_or("somebody".into(), |d| if self.yours { "you".into() } else { whom(self.s, self.me.id, d.by) }),
                "have" => self.me.lore.wish.map_or("somebody".into(), |q| whom(self.s, self.me.id, q.whose)),
                "ago" => ago(self.sore.map_or(0.0, |d| (self.now - d.when) / DAY)),
                "times" => match self.times { 0 | 1 => "once".into(), 2 => "twice".into(), n if n < 13 => format!("{} times", count(n as f32)), _ => "more times than I'll say".into() },
                "limb" => self.limb.into(),
                "adult" => self.me.sort().into(),
                "mate" => self.s.p(self.me.partner).given.clone(),
                // the rest is known to whoever put the question
                _ => format!("{{{k}}}"),
            };
            o += &word;
            rest = &rest[a + b + 1..];
        }
        o + rest
    }
    /// What is being asked for it, or else offered.
    fn price(&self, w: &Weapon) -> f32 {
        let has = |i: Id| i != 0 && (self.s.p(i).bag.iter().any(|s| s.piece == Some(w.piece)) || shelf(self.s, i).any(|p| p == w.piece));
        let (me, you) = (self.me.id, self.b);
        if has(me) { asked(self.s, me, you, w).unwrap_or(round(w.value * 1.25)) } else if self.k == Say::Dear && has(you) { asked(self.s, you, me, w).unwrap_or(round(w.value * 1.25)) } else { self.me.bid(w) }
    }
}

/// Somebody who is not here, as this one would speak of them.
pub fn whom(s: &Society, by: Id, who: Id) -> String {
    let q = s.p(who);
    let known = s.p(by).tie(who).is_some_and(|t| t.known > 0.06 || t.kin != Kin::None);
    if who == 0 { "somebody".into() } else if known { q.given.clone() } else if who == PLAYER { "that traveller".into() } else if q.made() { format!("some {}", q.sort()) } else if q.role.law() { "one of the watch".into() } else if matches!(q.role, Role::None | Role::Child | Role::Stock) { "somebody I didn't know".into() } else { format!("some {}", q.role.title()) }
}

// ----------------------------------------------------------------------- saying it

/// Put into words by `a`, for `b`. `{you}`, `{kin}` and their like are still open: `talk::line` knows those.
pub fn said(s: &Society, a: Id, b: Id, k: Say, x: &str, r: &mut Rng) -> String {
    if !s.p(a).adult(&s.clock) {
        return r.pick(lines::small(k)).to_string();
    }
    let m = Matter::between(s, a, b, k, x);
    let p = lines(k, &m);
    let w: Vec<f32> = p.v.iter().map(|l| l.0).collect();
    let l = if p.v.is_empty() { "..." } else { p.v[r.weighted(&w)].1 };
    let l = match k {
        // what it is, and then what it does
        Say::Explain => m.class.map_or(l.to_string(), |c| format!("{l} {}", r.pick(lines::lesson(c)))),
        // whoever knows about such things has something to say about this one in particular
        Say::Advise => match &m.w {
            Some(w) if w.piece.load != Load::Plain && r.chance(0.4) => r.pick(lines::of_load(w.piece.load)).to_string(),
            Some(w) if m.knows() && r.chance(0.6) => r.pick(lines::of_maker(w.piece.maker)).to_string(),
            _ => l.to_string(),
        },
        _ => l.to_string(),
    };
    m.fill(&l)
}

/// What gets out of somebody at the moment it is done to them, when it was done with something they will remember it by.
pub fn cry(s: &Society, a: Id, b: Id, r: &mut Rng) -> Option<String> {
    let last = s.p(a).lore.dread.iter().map(|d| d.when).fold(-1e18, f64::max);
    (s.clock.t - last < 0.5).then(|| said(s, a, b, Say::Struck, "", r))
}

/// With the teeth going: the words come in pieces.
pub fn chatter(t: &str, k: f32, r: &mut Rng) -> String {
    let mut out: Vec<String> = vec![];
    for (i, w) in t.split(' ').enumerate() {
        let c: Vec<char> = w.chars().collect();
        let head = c.iter().take_while(|c| c.is_alphabetic() && !"aeiouyAEIOUY".contains(**c)).count().min(2);
        let letters = c.iter().filter(|c| c.is_alphabetic()).count();
        if letters < 2 && i > 0 || !c.first().is_some_and(|c| c.is_alphabetic()) || !r.chance(if i == 0 { 0.5 + 0.5 * k } else { 0.25 + 0.45 * k }) {
            out.push(w.into());
            continue;
        }
        // "Nn-n-no", "a-again": the first of it over and over, and the last time all of it. A shouted word goes on being
        // shouted, and "I" and anybody's name keep their capital
        let loud = letters > 1 && c.iter().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase());
        let begins = out.last().is_none_or(|l| l.ends_with(['.', '!', '?']));
        let same = loud || !begins || c[0] == 'I' && c.get(1).is_none_or(|n| *n == '\'');
        let first: String = c[..head.max(1)].iter().collect();
        let low = |s: String| if same { s } else { s.to_lowercase() };
        let one = low(c[..1].iter().collect());
        let mut o = first.clone();
        if r.chance(0.35 * k) {
            o += &one;
        }
        if r.chance(0.55 * k) {
            o = format!("{o}-{one}");
        }
        out.push(format!("{o}-{}{}", low(first), c[head.max(1)..].iter().collect::<String>()));
    }
    out.join(" ")
}

/// With no breath to say it with: the words come one or two at a time.
pub fn gasp(t: &str, r: &mut Rng) -> String {
    let mut o = String::with_capacity(t.len() + 12);
    let mut run = 0;
    for w in t.split(' ') {
        if !o.is_empty() {
            let ended = o.ends_with(|c: char| !c.is_alphanumeric());
            run += 1;
            if !ended && (run >= 3 || r.chance(0.4)) {
                o += "...";
                run = 0;
            }
            o.push(' ');
        }
        o += w;
    }
    o
}

/// How loudly it is said, 0 .. 1.
pub fn loud(k: Say) -> f32 {
    match k { Say::Struck | Say::Burning | Say::Oops | Say::Dry | Say::Warn => 1.0, Say::Covered | Say::Again | Say::Jam | Say::Flinch | Say::PutAway => 0.75, Say::After => 0.95, Say::Numb => 0.6, Say::Still | Say::Dreamt | Say::Console | Say::Same | Say::Asleep => 0.35, _ => 0.5 }
}
/// What the hands do meanwhile; and what those of whoever is listening do.
pub fn gesture(k: Say, r: &mut Rng) -> Act {
    match k {
        Say::What | Say::Nice | Say::Explain => Act::Point,
        Say::Boast | Say::Mine => Act::Preen,
        Say::Dunno | Say::Huff => Act::Shrug,
        Say::Kept | Say::Low | Say::Dear | Say::Tease | Say::Ugly => Act::ShakeHead,
        Say::Done | Say::Oh => Act::Nod,
        Say::Still => *r.pick(&[Act::RubNeck, Act::HugSelf, Act::Gesture]),
        Say::Dreamt | Say::Unrest => Act::HugSelf,
        Say::Console | Say::Same => Act::HoldHands,
        Say::Away | Say::Flinch | Say::After => Act::BackOff,
        _ => *r.pick(&[Act::Gesture, Act::Explain]),
    }
}
pub fn listen(k: Say) -> Option<Act> {
    match k { Say::Still | Say::Dreamt => Some(Act::ShakeHead), Say::Ugly | Say::Low => Some(Act::CrossArms), Say::Covet | Say::Boast => Some(Act::Think), _ => None }
}

/// Do they know enough about weapons to be asked for advice?
pub fn knows_arms(q: &Person) -> bool {
    matches!(q.role, Role::Soldier | Role::Captain | Role::Guard | Role::Raider | Role::Smith | Role::Hunter | Role::Explorer | Role::Gladiator | Role::Trader) || q.lore.hands.iter().any(|h| h.1 > 0.35)
}
/// What somebody says first to the player, if there is a weapon between them and good morning.
pub fn first_words(s: &Society, id: Id, c: &Carried, r: &mut Rng) -> Option<Topic> {
    let (q, now) = (s.p(id), s.clock.t);
    let like = q.tie(PLAYER).map_or(0.0, |t| t.like);
    let arms = |k: Say, x: &str| Some(Topic::Arms(k, x.to_string()));
    if let Some(w) = c.yours.map(|p| p.facts()) {
        let (sees, dread) = (q.sees_weapon(&w), q.flinches(&w, now));
        if c.level {
            return arms(if !sees { Say::What } else if dread > 0.18 { Say::Again } else if like > 0.35 { Say::Elsewhere } else { Say::Covered }, &w.name);
        }
        if dread > 0.2 || c.out && sees && like < 0.3 && !w.piece.class.is_tool() && !q.role.armed() && r.chance(0.6) {
            return arms(Say::Away, &w.name);
        }
        // it only hangs there; but they have eyes in their head
        if !sees && r.chance(if c.out { 0.7 } else { 0.3 }) {
            return arms(Say::What, &w.name);
        }
        if sees && like > -0.2 && q.adult(&s.clock) && q.fancy(&w, now) > 0.42 && r.chance(0.35) {
            return arms(Say::Nice, &w.name);
        }
    }
    (after::dread_of(q, PLAYER, now) > 0.16).then(|| Topic::Arms(Say::Flinch, String::new()))
}

impl Stage {
    /// What there is to see of weapons between the player and somebody they are about to talk to.
    pub fn carried(&self, id: Id) -> Carried {
        let best = |v: [Option<Piece>; 2]| v.into_iter().flatten().max_by(|a, b| a.facts().value.total_cmp(&b.facts().value));
        let hand = self.you.arm.map(|g| g.piece);
        let mine = self.shade(PLAYER).and_then(|s| Some((s.eye, s.arm?)));
        let level = self.get(id).zip(mine).is_some_and(|(a, (eye, g))| g.at(eye, a.pos + Vec3::Y * a.tall * 0.66) || g.at(eye, a.eye()));
        let theirs = self.get(id).and_then(|a| a.wield.piece).filter(|p| !p.class.is_tool()).or_else(|| best(slung(self.soc.p(id), None)));
        Carried { yours: hand.or_else(|| best(slung(self.soc.p(PLAYER), None))), out: hand.is_some(), level, theirs, head: self.in_hand(PLAYER).filter(|i| *i != id).unwrap_or(0), part: self.part_in_hand().filter(|l| l.limb.soul == 0).map(|l| l.limb), forward: self.has_come_forward(id) }
    }
}

// ----------------------------------------------------------------------- two people stop to talk

/// What about weapons would come up between these two just now, and how readily. Grown people only.
pub fn on_mind(s: &Society, a: Id, b: Id) -> Vec<(f32, Topic)> {
    let (x, y, now) = (s.p(a), s.p(b), s.clock.t);
    let mut v: Vec<(f32, Topic)> = vec![];
    if b < PLAYER || !x.adult(&s.clock) || !y.adult(&s.clock) {
        return v;
    }
    let t = x.tie(b).copied().unwrap_or(Tie::new(b, now));
    let near = (0.25 + 0.6 * t.trust.max(0.0) + 0.5 * t.like.max(0.0) + if t.kin == Kin::None { 0.0 } else { 0.3 }).min(1.4);
    let is = |q: &str| x.has_tag(q) as u8 as f32;
    let mut add = |w: f32, k: Say, n: String| if w > 0.04 { v.push((w, Topic::Arms(k, n))) };
    // ---- what was done to them. Not to whoever did it
    let worst = x.lore.dread.iter().filter(|d| d.by != b).map(|d| (d.now(now), d)).max_by(|p, q| p.0.total_cmp(&q.0));
    if let Some((k, d)) = worst.filter(|w| w.0 > 0.14) {
        add(2.0 * k * near * (1.0 + 0.3 * is("outgoing") - 0.5 * is("reserved")), Say::Still, d.class.map_or(String::new(), |c| c.name().into()));
        if x.memory.iter().any(|m| m.act == Deed::Nightmare && m.by == a && now - m.when < 0.9 * DAY) {
            add(1.5 * near, Say::Dreamt, d.class.map_or(String::new(), |c| c.name().into()));
        }
    }
    // ---- what the other one carries, for all to see
    let mut seen = 0.0f32;
    for p in slung(y, None).into_iter().flatten() {
        let w = p.facts();
        let dread = x.flinches(&w, now);
        if dread > 0.22 {
            add(3.0 * dread, Say::Away, p.class.name().into());
            continue;
        }
        if !x.sees_weapon(&w) || x.know(&w) < 0.12 && p.class.flies() {
            add(1.1 + 0.7 * is("curious"), Say::What, w.name.clone());
            continue;
        }
        seen += 1.0;
        let k = x.fancy(&w, now);
        if k > 0.34 {
            let wish = x.lore.wish.is_some_and(|q| q.piece == Some(p));
            add(1.0 + k, Say::Nice, w.name.clone());
            if wish && y.role != Role::Guard && x.coins > 15.0 {
                add(1.6 * k, Say::Want, w.name.clone());
            }
        } else if k < -0.4 {
            add((0.45 + 0.5 * is("blunt") + 0.4 * is("hot-tempered") + 0.3 * is("joker") - 0.35 * is("kind") - 0.4 * t.like).max(0.0), Say::Ugly, w.name.clone());
        }
    }
    // ---- one they cannot get out of their head
    if let Some(q) = x.lore.wish.filter(|q| q.want > 0.25 && q.whose != b) {
        add(0.9 * q.want * (0.5 + near), Say::Covet, q.piece.map_or(q.class.name().into(), |p| p.facts().name.clone()));
    }
    // ---- their own
    for p in slung(x, None).into_iter().flatten() {
        let k = x.fancy(&p.facts(), now);
        if k > 0.45 {
            add((k - 0.2) * (0.4 + 0.5 * is("vain") + 0.4 * is("outgoing")), Say::Boast, p.facts().name.clone());
        }
    }
    // ---- those who sell them, at work; and those who know about them
    let at_work = s.errands[a as usize].as_ref().is_some_and(|e| e.goal == Goal::Work && e.arrive <= now);
    if at_work {
        let best = shelf(s, a).map(|p| p.facts()).filter(|w| w.value < y.coins * 1.6 + 20.0).map(|w| (y.fancy(&w, now) + 0.3 * hash01(b as u64, &[w.piece.seed as i64]), w)).max_by(|p, q| p.0.total_cmp(&q.0));
        if let Some((_, w)) = best {
            add(1.9, Say::Offer, w.name.clone());
        }
    }
    if matches!(x.role, Role::Soldier | Role::Captain | Role::Guard | Role::Smith | Role::Hunter | Role::Explorer | Role::Trader) && (seen > 0.0 || y.lore.wish.is_some()) {
        let n = slung(y, None).into_iter().flatten().next().or(y.lore.wish.and_then(|q| q.piece)).map_or(String::new(), |p| p.facts().name.clone());
        add(0.7, Say::Advise, n);
    }
    // ---- and what has been going on
    let town = &s.towns[x.town as usize];
    let bad = town.news.iter().rev().take(24).filter(|n| now - n.t < 4.0 * DAY && matches!(n.act, Deed::Shot | Deed::Killed | Deed::Shocked | Deed::Menaced)).count();
    add(0.28 * bad.min(4) as f32 * (1.0 + 0.5 * is("anxious")), Say::Unrest, String::new());
    v
}

/// What `a` says to something `b` has said about a weapon. Nothing in particular: then whatever is on their mind.
pub fn answer(s: &Society, a: Id, b: Id, k: Say, x: &str, r: &mut Rng) -> Option<Topic> {
    let (me, you, now) = (s.p(a), s.p(b), s.clock.t);
    if !me.adult(&s.clock) || !you.adult(&s.clock) {
        return None;
    }
    let like = me.tie(b).map_or(0.0, |t| t.like);
    let ph = me.nature();
    let t = &ph.temper;
    let arms = |k: Say| Some(Topic::Arms(k, x.to_string()));
    let mine = || meant(me, x, k, me);
    match k {
        Say::Nice => match mine() {
            Some(w) if (me.has_tag("greedy") || me.coins < 10.0) && me.asks(&w, now).is_some() && r.chance(0.5) => arms(Say::Offer),
            _ => if r.chance(0.8) { arms(Say::Boast) } else { Some(Topic::Thanks) },
        },
        Say::Ugly => arms(Say::Huff),
        // told by somebody who knows; or not
        Say::What => match mine() { Some(w) if me.know(&w) > 0.22 => Some(Topic::Arms(Say::Explain, w.name.clone())), Some(w) => Some(Topic::Arms(Say::Dunno, w.name.clone())), None => None },
        Say::Explain => arms(Say::Oh),
        Say::Dunno => Some(Topic::Laugh).filter(|_| r.chance(0.4)),
        Say::Want => {
            let w = mine()?;
            // it is not theirs to sell, or not for that
            match me.asks(&w, now) { None => arms(Say::Kept), Some(n) if you.bid(&w) >= n => arms(Say::Done), Some(_) => arms(if r.chance(0.7) { Say::Low } else { Say::Kept }) }
        }
        Say::Offer => {
            let w = meant(you, x, k, me).or_else(|| shelf(s, b).map(|p| p.facts()).find(|f| f.name == x))?;
            let k = me.fancy(&w, now);
            if me.flinches(&w, now) > 0.2 { Some(Topic::Arms(Say::Away, w.piece.class.name().into())) } else if k > 0.3 && me.coins > w.value { arms(Say::Dear) } else if k > 0.3 { arms(Say::Covet) } else { Some(Topic::Refuse) }
        }
        Say::Dear => arms(Say::Low),
        Say::Low | Say::Kept => arms(Say::Dear).filter(|_| r.chance(0.35)),
        Say::Boast => { let w = meant(you, x, k, me)?; let k = me.fancy(&w, now); if k > 0.2 { arms(Say::Nice) } else if k < -0.3 && like < 0.2 { arms(Say::Ugly) } else { Some(Topic::Laugh) } }
        Say::Covet => arms(if like < 0.4 || t.agree < 0.5 { Say::Tease } else { Say::Covet }).filter(|t| !matches!(t, Topic::Arms(Say::Covet, _))).or(Some(Topic::Dream)),
        Say::Still | Say::Dreamt => {
            // whoever has had the same done to them knows
            let same = you.lore.dread.iter().any(|d| d.now(now) > 0.1 && me.lore.dread.iter().any(|o| o.how == d.how && o.now(now) > 0.1));
            if same && r.chance(0.6) { arms(Say::Same) } else if like > -0.15 && r.chance(0.35 + 0.6 * t.empathy + 0.3 * like) { arms(Say::Console) } else { Some(Topic::Shock) }
        }
        Say::Same => arms(Say::Console),
        Say::Console => Some(Topic::Thanks),
        Say::Away => Some(if like < -0.2 || t.agree < 0.25 { Topic::Refuse } else { Topic::Sorry }),
        Say::Advise => Some(Topic::Noted(false)),
        Say::Unrest => arms(Say::Unrest).filter(|_| r.chance(0.5)).or(Some(Topic::Feeling)),
        _ => None,
    }
}

impl Society {
    /// What was said is different from what was only thought: something has come of it. `a` has said this to `b`.
    pub(super) fn take_in(&mut self, a: Id, b: Id, k: Say, x: &str) {
        if a < PLAYER || b < PLAYER || a == b || !self.p(a).adult(&self.clock) || !self.p(b).adult(&self.clock) {
            return;
        }
        let now = self.clock.t;
        let theirs = |s: &Society, who: Id| meant(s.p(who), x, k, s.p(a)).or_else(|| shelf(s, who).map(|p| p.facts()).find(|f| f.name == x));
        let either = |s: &Society| theirs(s, a).or_else(|| theirs(s, b));
        match k {
            // whoever is told what it is knows a little more about such things. Hands would teach them more
            Say::Explain | Say::Advise => {
                if let Some(w) = either(self).filter(|w| self.p(a).know(w) > self.p(b).know(w) - 0.1) {
                    self.p_mut(b).lore.learn(&w.piece, if k == Say::Explain { 0.10 } else { 0.03 });
                }
            }
            Say::Console | Say::Same => self.solace(b, a, 0.05),
            Say::Nice => {
                let q = self.p_mut(b);
                q.mood.joy = (q.mood.joy + 0.08).min(1.0);
                let t = q.tie_mut(a, now);
                t.like = (t.like + 0.02).min(1.0);
            }
            Say::Ugly => {
                let q = self.p_mut(b);
                q.mood.anger = (q.mood.anger + 0.12).min(1.0);
                let t = q.tie_mut(a, now);
                t.like = (t.like - 0.03).max(-1.0);
            }
            // (nobody sells the player anything by saying so: they are asked)
            Say::Done if a > PLAYER && b > PLAYER => {
                if let Some(w) = theirs(self, a) {
                    self.hand_over(a, b, w.piece, self.p(b).bid(&w));
                }
            }
            _ => {}
        }
    }

    /// One in particular goes from one bag to the other, or over the counter, for so many coins. False if it did not
    /// come to that.
    pub fn hand_over(&mut self, from: Id, to: Id, p: Piece, price: f32) -> bool {
        let (clock, now) = (self.clock, self.clock.t);
        if from == to || !self.p(to).adult(&clock) || !self.p(from).adult(&clock) || self.p(to).coins < price || !self.p(to).bag.slots.iter().any(|s| s.is_none()) {
            return false;
        }
        let at = |v: &[Option<Stack>]| v.iter().position(|s| s.as_ref().is_some_and(|s| s.piece == Some(p) && !s.locked()));
        let s = if let Some(i) = at(&self.p(from).bag.slots) {
            self.p_mut(from).coins += price;
            self.p_mut(from).bag.slots[i].take()
        } else if shelf(self, from).any(|q| q == p) {
            let l = self.p(from).post.map(|p| (p.town, p.lot)).unwrap_or_default();
            let Some(f) = self.lots.get_mut(&l) else { return false };
            (f.coins, f.took) = (f.coins + price, f.took + price);
            at(&f.stock.slots).and_then(|i| f.stock.slots[i].take())
        } else {
            None
        };
        let Some(s) = s else { return false };
        let _ = self.p_mut(to).bag.add(Stack { owner: 0, ..s });
        self.p_mut(to).coins -= price;
        let (n, town) = (called(&p.facts()), self.p(from).town);
        if self.p(to).lore.wish.is_some_and(|w| w.piece == Some(p) || w.class == p.class) {
            self.p_mut(to).lore.wish = None;
        }
        for (i, o) in [(from, to), (to, from)] {
            if i > PLAYER {
                self.p_mut(i).remember(Memory { when: now, act: if price > 0.0 { Deed::Traded } else { Deed::Gift }, by: from, to, place: town, feel: 0.25, sure: 1.0, from: 0, note: n.clone() });
                let t = self.p_mut(i).tie_mut(o, now);
                (t.like, t.trust) = ((t.like + 0.03).min(1.0), (t.trust + 0.03).min(1.0));
            }
        }
        true
    }

    /// The same without anybody to hear it: what comes of these two spending so long together, as far as weapons go.
    pub(super) fn talk_arms(&mut self, a: Id, b: Id, hours: f32) {
        let mut r = Rng::new(crate::rng::hash(self.seed, &[a as i64, b as i64, self.clock.t as i64, 0x5A7]));
        if !r.chance(0.25 + 0.2 * hours.min(2.0)) {
            return;
        }
        for (i, j) in [(a, b), (b, a)] {
            let v = on_mind(self, i, j);
            let k: Vec<f32> = v.iter().map(|q| q.0).chain([3.5]).collect();
            let Some((_, Topic::Arms(k, x))) = v.get(r.weighted(&k)).cloned() else { continue };
            self.take_in(i, j, k, &x);
            if let Some(Topic::Arms(k, x)) = answer(self, j, i, k, &x, &mut r) {
                self.take_in(j, i, k, &x);
            }
            return;
        }
    }
}

/// What a deed was done with, if that is what has been noted down with it: "one of those cattle prods" to somebody
/// who has never seen a baton, and to nobody in particular (0) what it was.
pub fn with_kind(s: &Society, id: Id, note: &str) -> Option<String> {
    let c = Class::ALL.iter().copied().find(|c| c.name() == note)?;
    Some(if id == 0 { art(c.name()) } else { s.p(id).one_of(c) })
}
/// And what the player has done to somebody, said to the player: "You shoot Ash with a revolver."
pub fn to_face(s: &Society, m: &Memory) -> Option<String> {
    let (n, with) = (&s.p(m.to).given, with_kind(s, 0, &m.note));
    let act = match m.act { Deed::Shocked => "shock", Deed::Shot => "shoot", Deed::Hit => "strike", Deed::Menaced => return with.map(|w| format!("You point {w} at {n}.")), _ => return None };
    Some(with.map_or_else(|| format!("You {act} {n}."), |w| format!("You {act} {n} with {w}.")))
}
/// And the deed in words, with what it was done with: "Ash used a baton on me".
pub fn did(m: &Memory, a: &str, b: &str, with: &str) -> Option<String> {
    Some(match m.act {
        Deed::Shocked => format!("{a} used {with} on {b}"),
        Deed::Menaced => format!("{a} pointed {with} at {b}"),
        Deed::Shot | Deed::Hit | Deed::Killed if m.by != 0 => format!("{a} {} {b} with {with}", m.act.verb()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::med::Part;
    use super::super::society::tests::world;
    use super::super::talk::{line, reply, topic, Ask, Choice, Parley, Upshot};
    use super::*;
    use bloom_arms::dice::Dice;
    use std::collections::{BTreeMap, HashSet};

    fn grown(s: &Society, n: usize, step: usize) -> Vec<Id> {
        s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.adult(&s.clock) && p.role != Role::Stock).step_by(step).take(n).map(|p| p.id).collect()
    }
    fn arm(s: &mut Society, id: Id, p: Piece) -> String {
        let q = s.p_mut(id);
        q.bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.arms().is_some())).for_each(|s| *s = None);
        let free = q.bag.slots.iter().position(|s| s.is_none());
        match free { Some(i) => q.bag.slots[i] = Some(Stack::armed(p)), None => q.bag.slots.push(Some(Stack::armed(p))) }
        p.facts().name.clone()
    }

    /// Whatever there is to be said, some hundreds of people say it in a good many ways, and every one of them is a
    /// sentence.
    #[test]
    fn nobody_is_at_a_loss() {
        let mut s = world(5);
        let ids = grown(&s, 420, 17);
        let mut r = Rng::new(11);
        let now = s.clock.t;
        let mut dice = Dice::new(5);
        // everybody carries something, and a third of them have had something done to them
        for (i, id) in ids.iter().copied().enumerate() {
            let m = Maker::ALL[i % 16];
            let cs = m.makes();
            let p = Piece::forge(m, cs[i % cs.len()].0, (i % 4) as u8, &mut dice);
            arm(&mut s, id, p);
            if i % 3 == 0 {
                let how = [How::Shock, How::Gun, How::Fire, How::Whip, How::Edge, How::Sonic, How::Cold][i % 7];
                let part = [Part::ForeArmL, Part::ThighR, Part::Chest, Part::HandR, Part::Neck][i % 5];
                let by = ids[(i + 7) % ids.len()];
                for _ in 0..1 + i % 2 {
                    s.p_mut(id).brand(how, Some(&p), part, by, 0.5, now - (i % 9) as f64 * DAY);
                }
            }
        }
        let mut few = vec![];
        for k in Say::ALL {
            let mut all: BTreeMap<String, u32> = BTreeMap::new();
            for (i, a) in ids.iter().copied().enumerate() {
                let b = ids[(i * 5 + 3) % ids.len()];
                if a == b {
                    continue;
                }
                let x = if k == Say::Numb { ["arm", "leg"][i % 2].to_string() } else { [String::new(), s.p(b).bag.iter().find_map(|q| q.facts()).map_or(String::new(), |f| f.name.clone())][i % 2].clone() };
                let l = line(&s, a, b, &Topic::Arms(k, x), &mut r);
                assert!(!l.contains(['{', '}']) && !l.contains("  ") && l.len() > 2 && l.chars().count() < 190, "{k:?}: {l}");
                assert!(l.ends_with(['.', '?', '!']), "{k:?}: {l}");
                *all.entry(l).or_default() += 1;
            }
            let most = all.values().max().copied().unwrap_or(0);
            eprintln!("{k:?}: {} different, the commonest {most} times; {}", all.len(), all.keys().step_by((all.len() / 4).max(1)).take(4).cloned().collect::<Vec<_>>().join(" | "));
            if all.len() < 20 || most > 60 {
                few.push((k, all.len(), most));
            }
        }
        assert!(few.is_empty(), "too few ways of saying it: {few:?}");
    }

    /// Forty people in one street with a rifle in their faces, one after the other.
    #[test]
    fn no_two_in_a_street_say_the_same() {
        let mut s = world(5);
        let town = (0..s.towns.len()).max_by_key(|t| s.towns[*t].folk.len()).expect("a town");
        let c = s.clock;
        let v: Vec<Id> = s.towns[town].folk.iter().copied().filter(|i| !s.p(*i).made() && s.p(*i).adult(&c) && s.p(*i).role != Role::Stock).take(41).collect();
        let n = arm(&mut s, v[40], Piece::plain(Class::Rifle));
        let mut r = Rng::new(2);
        for k in [Say::Covered, Say::Nice, Say::Struck] {
            let said: HashSet<String> = v[..40].iter().map(|a| s.small_talk(*a, v[40], &Topic::Arms(k, n.clone()), &mut r)).collect();
            // (whoever has just been hit does not think up something new)
            assert!(said.len() >= if k == Say::Struck { 26 } else { 38 }, "{k:?}: only {} of 40: {said:?}", said.len());
        }
    }

    /// "Not the arm again": where it was, how often and who did it are what they say it was.
    #[test]
    fn not_the_arm_again() {
        let mut s = world(5);
        let ids = grown(&s, 40, 9);
        let (now, stick) = (s.clock.t, Piece::plain(Class::Stick));
        let mut r = Rng::new(3);
        let (mut arms, mut yours, mut when) = (0, 0, 0);
        for a in ids.iter().copied() {
            s.p_mut(a).brand(How::Shock, Some(&stick), Part::ForeArmR, PLAYER, 0.6, now - 3.0 * DAY);
            for _ in 0..12 {
                let l = said(&s, a, PLAYER, Say::Again, "shock stick", &mut r);
                assert!(!["the leg", "my leg", "my chest", "their teeth"].iter().any(|w| l.contains(w)), "{l}");
                arms += l.contains("arm") as u32;
                yours += l.to_lowercase().contains("you ") as u32;
                when += l.contains("three days ago") as u32;
            }
        }
        eprintln!("the arm {arms}, you {yours}, when {when}, of {}", ids.len() * 12);
        assert!(arms > 60 && yours > 80 && when > 20);
        // and as it is done to them, with their teeth going
        s.p_mut(ids[0]).brand(How::Shock, Some(&stick), Part::ForeArmR, PLAYER, 0.6, now);
        s.p_mut(ids[0]).body.shock = 0.9;
        let v: Vec<String> = (0..12).map(|_| line(&s, ids[0], PLAYER, &Topic::Pain, &mut r)).collect();
        eprintln!("{v:#?}");
        assert!(v.iter().filter(|l| l.contains('-')).count() > 8 && v.iter().any(|l| l.to_lowercase().contains("again")));
    }

    #[test]
    fn a_word_in_pieces_is_still_a_word() {
        let mut r = Rng::new(7);
        for t in ["No more. No more!", "Stop! STOP! Please!", "Again? AGAIN?", "I said I'd DO it!"] {
            for _ in 0..30 {
                let c = chatter(t, 1.0, &mut r);
                // what is left without the repeats is what was meant
                let back = c.split(' ').map(|w| w.rsplit('-').next().unwrap_or(w)).collect::<Vec<_>>().join(" ");
                assert_eq!(back.to_lowercase(), t.to_lowercase(), "{c}");
            }
        }
        eprintln!("{} / {}", chatter("No more. Not the arm.", 0.9, &mut r), gasp("I can't stand on it.", &mut r));
    }

    /// Nobody under eighteen has anything to say about weapons but what is it, help, and I am going.
    #[test]
    fn children_ask_or_run() {
        let mut s = world(5);
        let c = s.clock;
        let kids: Vec<Id> = s.people.iter().skip(2).filter(|p| p.alive() && (5.0..18.0).contains(&p.age(&c))).step_by(5).take(60).map(|p| p.id).collect();
        let man = grown(&s, 1, 50)[0];
        let n = arm(&mut s, man, Piece::plain(Class::Rifle));
        let mut r = Rng::new(4);
        for k in Say::ALL {
            for a in kids.iter().copied() {
                let l = said(&s, a, man, k, &n, &mut r);
                assert!(lines::small(k).contains(&l.as_str()), "{l}");
                assert!(on_mind(&s, a, man).is_empty() && on_mind(&s, man, a).is_empty() && answer(&s, a, man, k, &n, &mut r).is_none());
            }
        }
        // and nothing changes hands
        let p = Piece::plain(Class::Rifle);
        assert!(!s.hand_over(man, kids[0], p, 0.0));
        assert!(!s.p(kids[0]).bag.iter().any(|q| q.arms().is_some_and(|p| !p.class.is_tool())));
    }

    /// Everybody has their own word for it, and none has a word they could not have.
    #[test]
    fn a_lamp_a_gun_a_revolver() {
        let s = world(5);
        let of = |c: u8, role: Role| s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&s.clock) && p.culture == c && p.role == role).expect("one of those");
        let farmer = of(0, Role::Farmer);
        let guard = of(3, Role::Guard);
        let mut d = Dice::new(1);
        let star = Piece::forge(Maker::Visitor, Class::Ray, 2, &mut d);
        assert!(farmer.calls(&star.facts()).starts_with("some sort of"), "{}", farmer.calls(&star.facts()));
        assert_eq!(farmer.one_of(Class::Stick), "one of those cattle prods");
        let rev = Piece::forge(Maker::Union, Class::Revolver, 1, &mut d);
        let l = guard.calls(&rev.facts());
        eprintln!("{} | {} | {}", farmer.calls(&star.facts()), farmer.calls(&rev.facts()), l);
        assert!(l.contains("revolver") && l.contains("Union Arms"), "{l}");
        assert!(!farmer.calls(&rev.facts()).contains("Union"));
        assert_eq!((count(0.4), count(27.0), count(132.0), count(1400.0)), ("nothing".into(), "twenty-five".into(), "a hundred and thirty".into(), "a thousand four hundred".into()));
        assert_eq!((ago(0.0).as_str(), ago(1.0).as_str(), ago(3.2).as_str(), ago(300.0).as_str()), ("just now", "yesterday", "three days ago", "years ago"));
    }

    /// Asked what it is, somebody who knows says so, and the one who asked knows a little more. An admired one is
    /// praised, and one that is wanted badly enough changes hands.
    #[test]
    fn talk_comes_of_talk() {
        let mut s = world(5);
        let ids = grown(&s, 200, 11);
        let now = s.clock.t;
        let mut r = Rng::new(9);
        let knows = ids.iter().copied().find(|i| s.p(*i).role == Role::Guard).expect("a guard");
        let asks = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&s.clock) && matches!(p.role, Role::Baker | Role::Farmer | Role::Tailor) && p.culture == 0 && p.know(&Piece::plain(Class::Carbine).facts()) < 0.5).expect("somebody who does not").id;
        let p = Piece::plain(Class::Carbine);
        let n = arm(&mut s, knows, p);
        s.p_mut(knows).lore.learn(&p, 0.6);
        let was = s.p(asks).know(&p.facts());
        let t = answer(&s, knows, asks, Say::What, &n, &mut r);
        assert!(matches!(&t, Some(Topic::Arms(Say::Explain, _))), "{t:?}");
        for _ in 0..6 {
            let l = s.small_talk(knows, asks, t.as_ref().expect("an answer"), &mut r);
            assert!(l.contains("carbine"), "{l}");
        }
        assert!(s.p(asks).know(&p.facts()) > was, "nothing learnt");
        // ---- a sale between two of them
        let a = ids[3];
        let mut d = Dice::new(3);
        // (somebody who has one that they are not fond of)
        let (b, p) = ids[4..].iter().copied().find_map(|b| (0..40).map(|_| Piece::forge(Maker::Hob, Class::Revolver, 2, &mut d)).find(|p| s.p(b).fancy(&p.facts(), now) < 0.3 && s.p(b).flinches(&p.facts(), now) == 0.0).map(|p| (b, p))).expect("one of all these");
        let n = arm(&mut s, b, p);
        s.p_mut(b).role = Role::Baker;
        let w = p.facts();
        s.p_mut(a).coins = w.value * 20.0;
        s.p_mut(a).lore.wish = Some(super::super::arms::Wish { class: p.class, maker: Some(p.maker), piece: Some(p), want: 1.0, since: now, whose: b });
        let had = s.p(a).coins + s.p(b).coins;
        let t = answer(&s, b, a, Say::Want, &n, &mut r).expect("something");
        assert!(matches!(t, Topic::Arms(Say::Done, _)), "{t:?}: asks {:?}, bids {}", s.p(b).asks(&w, now), s.p(a).bid(&w));
        s.small_talk(b, a, &t, &mut r);
        assert!(s.p(a).bag.iter().any(|q| q.piece == Some(p)) && !s.p(b).bag.iter().any(|q| q.piece == Some(p)) && s.p(a).lore.wish.is_none());
        assert!((s.p(a).coins + s.p(b).coins - had).abs() < 0.01, "money comes from somewhere");
        // ---- and it is on people's minds without anybody asking
        let mut said = 0;
        for i in ids.iter().copied() {
            let q = s.p(i).ties.iter().map(|t| t.who).find(|b| *b > 1 && s.p(*b).alive());
            let Some(o) = q else { continue };
            s.p_mut(o).body = Default::default();
            arm(&mut s, o, Piece::forge(Maker::Verrier, Class::Rifle, 4, &mut d));
            for _ in 0..6 {
                let t = topic(&s, i, o, &mut r);
                if let Topic::Arms(k, x) = &t {
                    said += 1;
                    let l = line(&s, i, o, &t, &mut r);
                    let back = reply(&s, o, i, &t, &mut r);
                    let m = line(&s, o, i, &back, &mut r);
                    if said % 40 == 1 {
                        eprintln!("{} ({}): {l}\n    {} ({}): {m}    [{k:?} {x}]", s.p(i).given, s.p(i).role.title(), s.p(o).given, s.p(o).role.title());
                    }
                }
            }
        }
        assert!(said > 100, "only {said}");
    }

    /// With the player: what it costs, less than that, and done.
    #[test]
    fn a_bargain_is_struck() {
        let mut s = world(5);
        let mut r = Rng::new(6);
        let now = s.clock.t;
        let me = &mut s.people[PLAYER as usize];
        me.died = None;
        me.born = now - 26.0 * 48.0 * DAY;
        me.coins = 900.0;
        me.bag.slots.resize(20, None);
        let ids = grown(&s, 60, 13);
        let mut d = Dice::new(8);
        let (mut sold, mut kept) = (0, 0);
        for id in ids {
            let p = Piece::forge(Maker::Union, Class::Pistol, 1, &mut d);
            s.p_mut(PLAYER).coins = 900.0;
            s.p_mut(PLAYER).bag.slots.iter_mut().for_each(|s| *s = None);
            arm(&mut s, id, p);
            let had = s.p(PLAYER).coins + s.p(id).coins;
            let seen = Carried { theirs: Some(p), ..Default::default() };
            let mut t = Parley::open_armed(&s, id, false, seen, &mut r);
            let c = t.choices(&s).into_iter().find(|c| c.ask == Ask::PartWith).expect("one may ask");
            t.say(&mut s, &c, &mut r);
            let Some(b) = t.bargain else { kept += 1; continue };
            assert!(t.said.last().is_some_and(|l| l.1.to_lowercase().contains(&count(b.price))), "{} is not in {:?}", count(b.price), t.said.last());
            let c = t.choices(&s).into_iter().find(|c| c.ask == Ask::Haggle).expect("one may try");
            t.say(&mut s, &Choice { check: Some((Skill::Trade, 1.0)), ..c }, &mut r);
            let less = t.bargain.expect("still on the table").price;
            assert!(less < b.price || b.price < 3.0);
            let c = t.choices(&s).into_iter().find(|c| c.ask == Ask::Deal).expect("for that much");
            t.say(&mut s, &c, &mut r);
            assert!(t.acts.contains(&Upshot::Bought(less)) && s.p(PLAYER).bag.iter().any(|q| q.piece == Some(p)) && (s.p(PLAYER).coins + s.p(id).coins - had).abs() < 0.01);
            sold += 1;
        }
        eprintln!("{sold} sold, {kept} kept theirs");
        assert!(sold > 15 && kept > 3);
    }

    /// A rifle on the table changes what is said first; and putting it away is something one can say.
    #[test]
    fn first_words_to_somebody_with_a_rifle() {
        let mut s = world(5);
        let mut r = Rng::new(6);
        let now = s.clock.t;
        let me = &mut s.people[PLAYER as usize];
        me.died = None;
        me.born = now - 26.0 * 48.0 * DAY;
        me.bag.slots.resize(20, None);
        let p = Piece::plain(Class::Stick);
        arm(&mut s, PLAYER, p);
        let id = grown(&s, 80, 7).into_iter().find(|i| !s.p(*i).role.armed()).expect("somebody");
        let there = Carried { yours: Some(p), out: true, level: true, ..Default::default() };
        assert!(matches!(first_words(&s, id, &there, &mut r), Some(Topic::Arms(Say::Covered, _))));
        s.p_mut(id).brand(How::Shock, Some(&p), Part::ForeArmL, PLAYER, 0.7, now - DAY);
        assert!(matches!(first_words(&s, id, &there, &mut r), Some(Topic::Arms(Say::Again, _))));
        s.p_mut(id).mood.fear = 0.8;
        let mut t = Parley::open_armed(&s, id, false, Carried { level: false, ..there }, &mut r);
        assert!(matches!(first_words(&s, id, &t.arms, &mut r), Some(Topic::Arms(Say::Away, _))));
        let v = t.choices(&s);
        // (the mark on their arm is something to be asked about, too, even by whoever put it there)
        let mark = v.iter().find(|c| c.ask == Ask::Mark).expect("it shows").clone();
        assert!(mark.text.contains("arm"));
        let c = v.into_iter().find(|c| c.ask == Ask::Stow).expect("one may put it away");
        t.say(&mut s, &c, &mut r);
        assert!(t.acts.contains(&Upshot::Stow) && !t.arms.out && s.p(id).mood.fear < 0.5);
        t.say(&mut s, &mark, &mut r);
        eprintln!("{:#?}", t.said);
        assert!(t.said.last().is_some_and(|l| l.1.to_lowercase().contains("you")));
        assert!(!t.choices(&s).iter().any(|c| c.ask == Ask::Sit), "nobody wants to be comforted by whoever did it");
        // threatened with the very thing
        let odds = |t: &Parley| t.choices(&s).iter().find(|c| c.ask == Ask::Threaten).and_then(|c| c.check).map_or(0.0, |c| c.1);
        let (away, out) = (odds(&t), odds(&Parley { arms: there, ..t.clone() }));
        assert!(out > away + 0.25, "{away} {out}");
    }
}
