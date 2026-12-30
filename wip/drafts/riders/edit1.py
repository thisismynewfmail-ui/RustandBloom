import sys,re
R=sys.argv[1]+'/rust/crates/bloom_core/src/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
# ---- the make
ed('life/drive/makes.rs',
 ("""    HandCart "handcart" Hands 60.0""","""    // whoever has been made into two wheels (`life::wrought::ride`): what is here holds for the first of five builds, and nobody else fits on behind
    Roadster "roadster" Legs 15.0 [8.6 0.9] 1.7 5.5 [18.0 36.0 58.0] (-18.0 17.0 0.0 11.0 11.0 1.6) 46.0
        hull [[-4.0, 4.0, -28.0, 4.0, 32.0, 28.0]];
        seats [s(0.0, 5.0, 8.0, 22.5, Pedals)]; 6 -1.0, 48.0 0.45 0;
    HandCart "handcart" Hands 60.0"""),
)
# ---- what a vehicle knows
ed('life/drive/fleet.rs',
 ("""    /// time since the last sound of each sort
    #[serde(skip)]
    pub hush: f32,
}""","""    /// time since the last sound of each sort
    #[serde(skip)]
    pub hush: f32,
    /// what whoever it was made out of makes of the road (`life::wrought::ride`)
    #[serde(skip)]
    pub mind: crate::life::wrought::ride::Mind,
}"""),
 ("""told: vec![], news: true, auto: None, hush: 0.0,
        }""","""told: vec![], news: true, auto: None, hush: 0.0, mind: Default::default(),
        }"""),
 ("""as u8 as f32) / self.spec().mass.max(60.0)
    }""","""as u8 as f32) / self.built().mass.max(60.0)
    }"""),
 ("""        Body { make: self.make, laden: self.laden(), power, top: 0.0, held, down: self.down }""","""        let own = self.is_somebody();
        Body { make: self.make, laden: self.laden(), power, top: if own { self.flat_out() } else { 0.0 }, pull: if own { self.built().pull / self.spec().pull } else { 1.0 }, held, down: self.down }"""),
 ("""    pub fn unpack(&mut self) -> &mut Bag {
        let n = self.spec().cargo;""","""    pub fn unpack(&mut self) -> &mut Bag {
        let n = self.built().room;"""),
)
ed('life/drive/motion.rs',
 ("""    pub top: f32,
    /// somebody holds it up""","""    pub top: f32,
    /// how hard it pulls away, against what is said of its make
    pub pull: f32,
    /// somebody holds it up"""),
 ("""        let pull = spec.pull / b.laden;
        if go > 0.02 {""","""        let pull = spec.pull * b.pull / b.laden;
        if go > 0.02 {"""),
 ("""    m.pose(&Body { make, laden: 1.0, power: 0.0, top: 0.0, held: false, down: false }, &mut at, lie);""","""    m.pose(&Body { make, laden: 1.0, power: 0.0, top: 0.0, pull: 1.0, held: false, down: false }, &mut at, lie);"""),
 ("""    let b = Body { make, laden: 1.0, power: 0.0, top: 0.0, held: false, down: false };""","""    let b = Body { make, laden: 1.0, power: 0.0, top: 0.0, pull: 1.0, held: false, down: false };"""),
)
ed('life/drive/tests.rs',
 ("""        Body { make: self.make, laden: 1.1, power: self.power, top: 0.0, held: true, down: false }""","""        Body { make: self.make, laden: 1.1, power: self.power, top: 0.0, pull: 1.0, held: true, down: false }"""),
)
ed('life/drive/roll.rs',
 ("""        let body = Body { make: m, laden: 1.0, power: 0.0, top: 0.0, held: false,""","""        let body = Body { make: m, laden: 1.0, power: 0.0, top: 0.0, pull: 1.0, held: false,"""),
 ("""                v.want = Want { go: 0.0, turn: v.want.turn * 0.5, hold: false };
            }""","""                v.want = Want { go: 0.0, turn: v.want.turn * 0.5, hold: false };
            }
            // ---- and what the wheels themselves have to say to that
            self.she_has_a_say(&mut v, dt);"""),
 ("""        self.jolts_heads(v, speed);
        if let Bang::Wall""","""        self.jolts_heads(v, speed);
        self.it_goes_through_her(v, speed);
        if let Bang::Wall"""),
 ("""    fn unyard(&mut self, id: Vid) {""","""    pub(in crate::life) fn unyard(&mut self, id: Vid) {"""),
)
ed('life/drive/driver.rs',
 ("""        let top = if spec.power == Power::Beast { self.team_pace(v) } else { spec.top[0] * 0.9 };""","""        let top = if spec.power == Power::Beast { self.team_pace(v) } else { v.flat_out() * 0.9 };"""),
 ("""        v.bell = 0.7;
        if v.spec().power != Power::Legs {
            return;
        }""","""        v.bell = 0.7;
        if v.spec().power != Power::Legs || self.she_calls_out(v) {
            return;
        }"""),
)
# ---- what one does with it
ed('life/drive/ride.rs',
 ("""        if tools && v.harm.works > 0.9 && (free || v.owner == 0) { out.push(Verb::Strip) }""","""        // (nobody takes somebody apart for the iron)
        if tools && v.harm.works > 0.9 && (free || v.owner == 0) && !v.is_somebody() { out.push(Verb::Strip) }"""),
 ("""        if v.down { say.push("on its side".into()) }""","""        if let Some(w) = self.soc.page(v.wrought) {
            // (whose arms those are, and which number)
            say.push(if w.who != 0 && self.soc.p(w.who).wakeful() { "awake".into() } else { "dark".into() });
        }
        if v.down { say.push("on its side".into()) }"""),
 ("""        (v.title(), say.join(", "))
    }""","""        let name = self.soc.page(v.wrought).map(|w| if w.keeps && !w.plate.is_empty() { format!("{}, {} No. {}", w.plate, v.title(), w.no) } else { format!("{} No. {}", v.title(), w.no) });
        (name.unwrap_or_else(|| v.title()), say.join(", "))
    }"""),
 ("""                let Some(seat) = seat else { return Then::Say("There is no room.".into()) };""","""                let Some(seat) = seat else { return Then::Say("There is no room.".into()) };
                if v.is_somebody() && self.soc.too_young(PLAYER) {
                    return Then::Say(crate::life::wrought::NOT_FOR_YOU.into());
                }"""),
 ("""                if seat == 0 && wronged != 0 {
                    self.caught(wronged, price * 0.2);
                    said = Some(format!("This is not your {}.", spec.name));
                }""","""                if seat == 0 && wronged != 0 {
                    self.caught(wronged, price * 0.2);
                    said = Some(format!("This is not your {}.", spec.name));
                }
                if seat == 0 { self.somebody_gets_on(id, PLAYER, wronged != 0) }"""),
 ("""        if !has_lantern(v.make, v.tier) {
            return Some("There is no lantern on it.");
        }""","""        if v.is_somebody() {
            return self.she_shuts_her_eyes(id);
        }
        if !has_lantern(v.make, v.tier) {
            return Some("There is no lantern on it.");
        }"""),
 ("""        v.owner == PLAYER || lent || house || v.owner == 0 && v.house.is_none() || v.owner != 0 && v.owner == me.partner""","""        v.owner == PLAYER || lent || house || v.owner == 0 && v.house.is_none() || v.owner != 0 && v.owner == me.partner"""),
)
ed('life/drive/trip.rs',
 ("""any(|v| v.make == Make::Bicycle && self.ready(v) && apart(v.pos.into(), at) < 70.0);""","""any(|v| matches!(v.make, Make::Bicycle | Make::Roadster) && self.ready(v) && apart(v.pos.into(), at) < 70.0);"""),
 ("""        if let Some(d) = &p.droid {
            // (pedals, and a wheel)""","""        // (nobody who is not grown rides on anybody)
        if make == Make::Roadster && !p.adult(&self.clock) {
            return false;
        }
        if let Some(d) = &p.droid {
            // (pedals, and a wheel)"""),
 ("""            let Some(v) = self.fleet.get(id) else { continue };
            let (owner, house, far, tier) = (v.owner, v.house, (v.pos - v.spot.0).length(), v.tier);
            if owner == PLAYER || v.thief == PLAYER {
                continue;
            }""","""            let Some(v) = self.fleet.get(id) else { continue };
            let (owner, house, far, tier) = (v.owner, v.house, (v.pos - v.spot.0).length(), v.tier);
            if owner == PLAYER || v.thief == PLAYER {
                continue;
            }
            // (one of them has a mind of her own as to where that is, and gets there by herself: `Stage::they_slip_away`)
            let own = v.is_somebody();"""),
 ("""            let home = far > 14.0 && !self.fleet.stands(""","""            let home = !own && far > 14.0 && !self.fleet.stands("""),
)
# ---- a head that is part of it
ed('life/aboard.rs',
 ("""    const HANDCART: [Nook; 6]""","""    // (her own neck, before the handlebar, and nobody else's: she turns with the wheel. As in `droid/wrought/roadster.rs`)
    const ROADSTER: [Nook; 1] = [nook(0.0, 31.2, -17.2, false, 0)];
    const HANDCART: [Nook; 6]"""),
 ("""        Make::HandCart => &HANDCART,""","""        Make::Roadster => &ROADSTER,
        Make::HandCart => &HANDCART,"""),
 ("""        let q = if k.back { q * Quat::from_rotation_y(std::f32::consts::PI) } else { q };""","""        let q = if k.back { q * Quat::from_rotation_y(std::f32::consts::PI) } else { q };
        if self.is_somebody() {
            let (stem, turn) = (Vec3::from(STEM.0), Quat::from_rotation_x(STEM.1) * Quat::from_rotation_y(self.m.steer) * Quat::from_rotation_x(-STEM.1));
            return Some(Affine3A::from_rotation_translation(q * turn, self.point((stem + turn * (Vec3::from(k.at) - stem)).into())));
        }"""),
 ("""        nooks(self.make).get(i as usize).is_none_or(|k| k.seat != 0 && self.crew.get(k.seat).is_some_and(|c| *c != 0))""","""        // (and where somebody is part of the thing there is no room for anybody else's head)
        self.is_somebody() || nooks(self.make).get(i as usize).is_none_or(|k| k.seat != 0 && self.crew.get(k.seat).is_some_and(|c| *c != 0))"""),
 ("""!matches!(v.make, Make::Coach | Make::Bicycle) &&""","""!matches!(v.make, Make::Coach | Make::Bicycle | Make::Roadster) &&"""),
 ("""        // (inside of a coach they roll about among the cushions, and that is all)""","""        // (whoever is part of it goes nowhere: what it does to her is another matter, `it_goes_through_her`)
        if v.is_somebody() {
            return;
        }
        // (inside of a coach they roll about among the cushions, and that is all)"""),
 ("""            let (gone, sat, by) = self.soc.fleet.get(v).map_or((true, false, 0), |q| (q.down, q.sat_on(i), q.crew.iter().copied().find(|c| *c != 0).unwrap_or(0)));""","""            let own = self.soc.fleet.get(v).is_some_and(|q| q.is_somebody());
            let (gone, sat, by) = self.soc.fleet.get(v).map_or((true, false, 0), |q| (q.down && !own, q.sat_on(i) && !own, q.crew.iter().copied().find(|c| *c != 0).unwrap_or(0)));"""),
 ("""use crate::world::carts::heaped;""","""use crate::world::carts::{heaped, STEM};"""),
 ("""    fn it_goes_along() {
        for m in Make::ALL {""","""    fn it_goes_along() {
        for m in Make::ALL.iter().filter(|m| **m != Make::Roadster) {"""),
)
ed('life/porter.rs',
 ("""                Berth::Rig(..) | Berth::Line(..) => v.push(Verb::Take),""","""                // (a head that is part of what it is on is not lifted out of it)
                Berth::Rig(..) if d.into.is_some() => {}
                Berth::Rig(..) | Berth::Line(..) => v.push(Verb::Take),"""),
)
ed('life/finders.rs',
 ("""                // somebody has left it on somebody's cart
                Berth::Rig(v, _) => {""","""                // (whoever is part of one is where she belongs)
                Berth::Rig(..) if d.into.is_some() => {}
                // somebody has left it on somebody's cart
                Berth::Rig(v, _) => {"""),
)
ed('life/clockwork.rs',
 ("""        Berth::Rig(..) | Berth::Line(..) => Perch::Rig,
        Berth::Wrought(n) => Perch::Wrought(n),""","""        Berth::Rig(..) => d.into.map_or(Perch::Rig, Perch::Wrought),
        Berth::Line(..) => Perch::Rig,
        Berth::Wrought(n) => Perch::Wrought(n),"""),
)
ed('life/wreck.rs',
 ("""        self.stir(id);
        // (whatever pulled it is free to go)
        self.herd.iter_mut().filter(|b| b.hitch == id).for_each(|b| b.hitch = 0);
        self.soc.fleet.scrap(id);
        if owner != 0 {""","""        self.stir(id);
        // (whatever pulled it is free to go)
        self.herd.iter_mut().filter(|b| b.hitch == id).for_each(|b| b.hitch = 0);
        // (and so is whoever was the thing itself)
        let was = self.soc.fleet.scrap(id);
        if let Some(v) = was.filter(|v| v.is_somebody()) { self.is_broken_out_of(&v) }
        if owner != 0 {"""),
)
ed('life/berth.rs',
 ("""    /// Struck by somebody who meant it, or by something that did not mean anything.""","""    /// What it is part of has run into something, so fast. It is not thrown anywhere; and it costs whoever is in it what a fall at that pace would.
    pub(super) fn is_knocked_where_it_is(&mut self, id: Id, by: Id, at: Vec3, from: Vec3, speed: f32) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        if let Some(mut l) = a.lay.take() {
            (l.by, l.t) = (by, 0.0);
            self.knocked(&mut a, &mut l, &Knock { speed, at, from, on: Vec3::Y, who: 0 });
            a.lay = Some(l);
        }
        self.live[i] = Some(a);
    }

    /// Struck by somebody who meant it, or by something that did not mean anything."""),
)
ed('world/carts.rs',
 ("""        Make::Bicycle => bicycle(&mut k, d),""","""        Make::Bicycle => bicycle(&mut k, d),
        Make::Roadster => roadster(&mut k, d),"""),
 ("""        Make::Bicycle => return if d.load > 0.02""","""        Make::Roadster => return flat,
        Make::Bicycle => return if d.load > 0.02"""),
 ("""/// A mudguard: so many short plates round a wheel,""","""/// What stands there of one of those that are somebody (`droid/wrought/roadster.rs` draws them as they are) until she has been drawn: the plain iron of it, and where other bicycles have a tube two rods.
fn roadster(k: &mut Shop, d: &Dress) {
    use crate::droid::wrought::roadster::{AXLES, HUB, STEP, TREAD, WHEEL};
    let iron = hue(0x4B494B);
    let (bb, head, post) = (Vec3::from(HUB), Vec3::from(STEM.0), v(0.0, 23.0, 6.6));
    let axle = v(0.0, WHEEL, AXLES[1]);
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        for q in [-1.0f32, 1.0] {
            m.rod(head + v(q * 0.6, -1.6, 0.5), bb + v(q * 1.9, 0.0, 0.0), 1.6, "steel_dark", iron);
            m.rod(axle + v(q * 1.9, 0.0, 0.0), bb + v(q * 1.5, 0.0, 0.0), 0.95, "steel_dark", iron);
            m.rod(axle + v(q * 1.9, 0.0, 0.0), post + v(q * 0.9, -1.2, 0.0), 0.85, "steel_dark", iron);
        }
        m.rod(bb, v(0.0, 26.0, 7.4), 1.5, "steel_dark", iron);
        m.t(0.0, 26.2, 9.4, 5.6, 1.5, 5.4, "leather", hue(0x604838));
        m.t(0.0, 26.2, 4.8, 2.4, 1.3, 5.0, "leather", hue(0x604838));
    });
    let (at, tilt) = STEM;
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = lean(v(0.0, WHEEL, AXLES[0]));
        for q in [-1.0f32, 1.0] {
            m.rod(v(q * 1.75, -7.4, 0.0), hub + v(q * 1.75, 0.0, 0.0), 1.05, "steel_dark", iron);
            m.rod(v(q * 0.6, 5.6, 0.4), v(q * 8.2, 7.4, 0.6), 1.05, "steel_dark", iron);
            m.rod(v(q * 8.2, 7.4, 0.3), v(q * 8.2, 7.4, 6.2), 1.4, "leather", hue(0x604838));
        }
        m.rod(v(0.0, -9.0, 0.0), v(0.0, 6.2, 0.0), 1.2, "steel_dark", iron);
    });
    k.part(Joint::Crank, HUB, 0.0, |m| {
        for q in [-1.0f32, 1.0] { m.t(q * 4.9, q * STEP * 0.5 - 3.6, 0.0, 0.95, 7.2, 1.3, "steel_dark", iron); }
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(Joint::Pedal(i as u8), [q * TREAD, bb.y + q * STEP, 0.0], 0.0, |m| m.t(0.0, -0.6, 0.0, 3.0, 1.2, 3.4, "steel_dark", iron));
    }
    for (i, z) in [(0u8, AXLES[0]), (2, AXLES[1])] {
        k.part(Joint::Wheel(i), [0.0, WHEEL, z], 0.0, |m| spoked(m, WHEEL, d.make.spec().axle[5], 1.4, 12));
    }
}

/// A mudguard: so many short plates round a wheel,"""),
)
# ---- the page, and what the stage keeps in mind
ed('life/wrought/mod.rs',
 ("""pub mod helps;
""","""pub mod helps;
pub mod ride;
"""),
 ("""    /// for how many nights nobody has found it
""","""    /// of whoever goes about or drives by herself: since when she has liked whoever has her well enough to stay with them; 0, as long as she does not
    #[serde(skip_serializing_if = "never")]
    pub fond: f64,
    /// for how many nights nobody has found it
"""),
 ("""fn nought(v: &u8) -> bool {
    *v == 0
}""","""fn nought(v: &u8) -> bool {
    *v == 0
}
fn never(v: &f64) -> bool {
    *v == 0.0
}"""),
 ("""            last: (if of != 0 { self.whereabouts(of) } else { [0.0; 3] }, 0), missed: 0,""","""            last: (if of != 0 { self.whereabouts(of) } else { [0.0; 3] }, 0), fond: 0.0, missed: 0,"""),
 ("""//! * `acts.rs`:""","""//! * `ride.rs`: whoever has been made into two wheels;
//! * `acts.rs`:"""),
)
ed('life/wrought/acts.rs',
 ("""    pub(super) laid: (u32, f32),
}""","""    pub(super) laid: (u32, f32),
    /// who has not gone home yet tonight (`ride`), by number; and what is about to be answered: when, who says it, to whom, what, and how loud
    pub(super) goes_home: Vec<u32>,
    pub(super) says: Vec<(f32, Id, Id, String, f32)>,
    /// the world's clock, the last time that anybody looked about: when it has jumped, whoever plays has had their eyes shut
    pub(super) last: f64,
}"""),
)
ed('life/wrought/whereis.rs',
 ("""        self.a_night_with_a_needle();""","""        self.a_night_with_a_needle();
        self.they_go_home();"""),
 ("""        let turn = (self.time * 20.0) as u32;
        let mut seen: Vec<(Found, Id)> = vec![];""","""        let turn = (self.time * 20.0) as u32;
        // ---- whoever is on wheels has a will of her own as to where she is in the morning
        let slept = { let now = self.soc.clock.t; let was = std::mem::replace(&mut self.unsaid.last, now); was > 0.0 && now - was > 0.5 * HOUR };
        self.it_is_answered();
        if slept || turn % 20 == 7 { self.they_slip_away(slept) }
        if turn % 10 == 9 { self.she_stands_at_the_door() }
        if turn % 200 == 111 { self.soc.they_fetch_theirs() }
        let mut seen: Vec<(Found, Id)> = vec![];"""),
)
