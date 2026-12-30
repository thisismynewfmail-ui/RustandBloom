# My additions to the kit, put into whichever copy of the crate is named. Says what could not be found.
import sys
root = sys.argv[1]
bad = 0
def edit(path, pairs):
    global bad
    p = root + '/' + path
    s = open(p).read()
    for a, b in pairs:
        if b in s and (a not in s or a in b): continue      # there already
        if s.count(a) < 1:
            print('NOT FOUND in', path, ':', a[:90].replace('\n', ' | ')); bad += 1; continue
        s = s.replace(a, b, 1)
    open(p, 'w').write(s)

edit('src/rig.rs', [
('''/// What somebody wants of every part.
#[derive(Clone, Debug)]
pub struct Pose {''','''/// What is said of a hose or a chain just now. Whoever says nothing has it as it was made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slack {
    /// how much of it there is between its ends, in metres; the rest is wound up at the first of them (a drum), and comes out link by link. 0: it is tight.
    /// `None`: all of it
    pub long: Option<f32>,
    /// how far it rattles, metres
    pub live: f32,
    /// a wave runs along it: where it is, 0 the first end .. 1 the other, and how high it is, metres
    pub wave: [f32; 2],
}

/// What somebody wants of every part.
#[derive(Clone, Debug)]
pub struct Pose {'''),
('''    pub things: Vec<Rests>,
    pub heeds''','''    /// parts that are on nothing just now, or on somebody: where. (Measured as things are; what they ride on has to be made before them.)
    pub rides: Vec<(Id, Rests)>,
    /// one for each of `Rig::joins`
    pub cords: Vec<Slack>,
    pub things: Vec<Rests>,
    pub heeds'''),
('''was: vec![None; self.arms.len()], things: vec![],''','''was: vec![None; self.arms.len()], rides: vec![], cords: vec![Slack::default(); self.joins.len()], things: vec![],'''),
('''    pub fn arm(&self, name: &str) -> usize {''','''    /// Which of the hoses and chains is called that (`Pose::cords`).
    pub fn cord(&self, name: &str) -> usize {
        let first = self.bone(&format!("{name}.0"));
        self.joins.iter().position(|j| matches!(j, Join::Cord(c) if c.links.first() == Some(&first))).unwrap_or_else(|| panic!("no hose or chain is called {name:?}"))
    }
    pub fn arm(&self, name: &str) -> usize {'''),
('''        let own = |i: usize| Affine3A::from_scale_rotation_translation(p.grow[i], p.turn[i], p.slide[i]);
        for i in 0..self.bones.len() {''','''        let own = |i: usize| Affine3A::from_scale_rotation_translation(p.grow[i], p.turn[i], p.slide[i]);
        let mut rides = vec![0u16; if p.rides.is_empty() { 0 } else { self.bones.len() }];
        for (k, r) in p.rides.iter().enumerate() { rides[r.0 as usize] = k as u16 + 1; }
        for i in 0..self.bones.len() {'''),
('''                Role::Plain if i == BASE as usize => out.bones[0] = own(0),
''','''                Role::Plain if i == BASE as usize => out.bones[0] = own(0),
                Role::Plain if rides.get(i).is_some_and(|r| *r > 0) => out.bones[i] = self.between(&p.rides[rides[i] as usize - 1].1, p, who, &out.bones, 0) * own(i),
'''),
('''                Join::Cord(c) => self.string(c, k as u64, p, &mut out.bones),''','''                Join::Cord(c) => self.string(c, k, p, &mut out.bones),'''),
('''    fn lies(&self, i: usize, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
        let r = &p.things[i];
''','''    fn lies(&self, i: usize, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
        self.between(&p.things[i], p, who, bones, deep)
    }
    /// Where something is that is on its way from one place to another.
    fn between(&self, r: &Rests, p: &Pose, who: &[Body], bones: &[Affine3A], deep: u8) -> Affine3A {
'''),
('''            bones[i] = bones[on] * self.bones[i].rest * Affine3A::from_rotation_translation(Quat::from_rotation_x((deg * open).to_radians()), Vec3::Z * (far * open));''','''            // (each may be told something besides, for itself)
            bones[i] = bones[on] * self.bones[i].rest * Affine3A::from_rotation_translation(Quat::from_rotation_x((deg * open).to_radians()), Vec3::Z * (far * open)) * Affine3A::from_scale_rotation_translation(p.grow[i], p.turn[i], p.slide[i]);'''),
('''    fn string(&self, c: &Cord, seed: u64, p: &Pose, bones: &mut [Affine3A]) {
''','''    fn string(&self, c: &Cord, k: usize, p: &Pose, bones: &mut [Affine3A]) {
        let seed = k as u64;
        let now = p.cords.get(k).copied().unwrap_or_default();
        let all = now.long.map_or(c.long, |l| l.max(0.0));
'''),
('''            let sag = Vec3::NEG_Y * c.hang * (c.long - gap).max(0.0) * 0.75;''','''            let sag = Vec3::NEG_Y * c.hang * (all - gap).max(0.0) * 0.75;'''),
('''        if long < c.long {
            let (mut lo, mut hi) = (least, c.long * 1.5);
            for _ in 0..9 {
                let mid = (lo + hi) * 0.5;
                long = lay(mid);
                if long < c.long { lo = mid } else { hi = mid }
            }
        }
''','''        if long < all {
            let (mut lo, mut hi) = (least, all * 1.5);
            for _ in 0..9 {
                let mid = (lo + hi) * 0.5;
                long = lay(mid);
                if long < all { lo = mid } else { hi = mid }
            }
        }
        // (wound up, its links keep their size, and come out of the drum one after the other)
        let pitch = (c.long / n as f32).max(long / n as f32);
'''),
('''            let s = (i as f32 + 0.5) / n as f32 * long;
            let (mut q, d) = crate::shapes::along(&line, s);
            if c.live > 0.0 && p.rate > 0.0 {
                let t = i as f32 / n as f32;
                let much = c.live * p.rate * (t * (1.0 - t) * 4.0);
''','''            let s = if now.long.is_some() { long - (n as f32 - i as f32 - 0.5) * pitch } else { (i as f32 + 0.5) / n as f32 * long };
            if s < -0.5 * pitch {
                bones[*link as usize] = Affine3A::from_scale_rotation_translation(Vec3::splat(crate::station::GONE), Quat::IDENTITY, a);
                continue;
            }
            let (mut q, d) = crate::shapes::along(&line, s);
            let t = (s / long.max(0.01)).clamp(0.0, 1.0);
            if now.wave[1] != 0.0 {
                let u = 1.0 - ((t - now.wave[0]) / 0.16).abs();
                if u > 0.0 { q += (Vec3::Y - d * d.y).normalize_or(across(d).1) * now.wave[1] * u * u * (3.0 - 2.0 * u) * (t * (1.0 - t) * 14.0).min(1.0); }
            }
            let live = c.live * p.rate + now.live;
            if live > 0.0 {
                let much = live * (t * (1.0 - t) * 4.0);
'''),
])

edit('src/body.rs', [
('''    /// what is being done to their face
    pub mask: Mask,
}
''','''    /// what is being done to their face
    pub mask: Mask,
    /// how far their hands are shut, left and right, 0 open .. 1 a fist; `None`: as they like
    pub fist: [Option<f32>; 2],
    /// parts in which nothing hears them any more (`Part::bit`): those hang, whatever the rest of them does
    pub numb: u8,
}
'''),
('''        let stir = |k: u64, r: f32| crate::dice::stir(now * r, k) * h.fight;
''','''        let stir = |k: u64, r: f32| crate::dice::stir(now * r, k) * h.fight;
        let lives = |p: Part| if h.numb & p.bit() != 0 { 0.0 } else { 1.0 };
'''),
('''            let free = root + (hangs + Vec3::new(stir(seed, 2.1), stir(seed + 1, 1.8) * 0.8 + h.fight * 0.25, stir(seed + 2, 2.4)) * 0.75).normalize() * (u + f) * 0.93;''','''            let l = lives(Part::of(sh));
            let free = root + (hangs + Vec3::new(stir(seed, 2.1), stir(seed + 1, 1.8) * 0.8 + h.fight * 0.25, stir(seed + 2, 2.4)) * 0.75 * l).normalize() * (u + f) * (0.93 + 0.06 * (1.0 - l));'''),
('''            let free = root + (hangs + Vec3::new(stir(seed, 1.9), stir(seed + 1, 1.5) * 0.7 + h.fight * 0.2, stir(seed + 2, 2.2)) * 0.6).normalize() * (u + f) * 0.95;''','''            let l = lives(Part::of(hi));
            let free = root + (hangs + Vec3::new(stir(seed, 1.9), stir(seed + 1, 1.5) * 0.7 + h.fight * 0.2, stir(seed + 2, 2.2)) * 0.6 * l).normalize() * (u + f) * (0.95 + 0.04 * (1.0 - l));'''),
])

edit('src/score.rs', [
('''    /// something has gone wrong with what is being made, and for good; the machine says what the numbers mean
    Wrong(u8),
}''','''    /// something has gone wrong with what is being made, and for good; the machine says what the numbers mean
    Wrong(u8),
    /// a part is drawn apart from them on its wires, and is the n-th thing from now on, but it is still theirs: it feels and does what they want, and can be put back
    /// ([`Deed::Fit`]) or taken for good ([`Deed::Off`], the same number). It bends as if it were on; all of it stands where the thing does
    Loose(Part, u8),
}'''),
('''/// What a chamber does with whoever is in it.
#[derive(Clone, Debug)]''','''/// What a chain or a hose is told.
#[derive(Clone, Debug, Default)]
struct CordPart {
    long: Option<Track>,
    live: Vec<(f32, f32, f32)>,
    /// from when, how long, how high, and does it come back the other way?
    waves: Vec<(f32, f32, f32, bool)>,
}
/// What a chamber does with whoever is in it.
#[derive(Clone, Debug)]'''),
('''    mask: MaskPart,
}
/// What is done to a face, thread by thread''','''    mask: MaskPart,
    fist: [Vec<(f32, f32, Option<f32>)>; 2],
    numb: Vec<(f32, Part, bool)>,
}
/// What is done to a face, thread by thread'''),
('''    shakes: Vec<Shake>,
    things: Vec<ThingPart>,
''','''    shakes: Vec<Shake>,
    rides: Vec<(Id, Vec<Key<Lay>>)>,
    cords: Vec<(usize, CordPart)>,
    things: Vec<ThingPart>,
'''),
('''shakes: vec![], things: vec![], loose: vec![],''','''shakes: vec![], rides: vec![], cords: vec![], things: vec![], loose: vec![],'''),
('''    // ------------------------------------------------------------- arms

    pub fn hand(&self, arm: usize) -> Hand {''','''    /// A part leaves its joint and goes wherever it is told from then on: to a place on somebody, on a thing, on another part. Whatever is on it goes along. Until it is
    /// told for the first time it is where it was made; what it rides on has to be made before it. Says when it is there.
    #[allow(clippy::too_many_arguments)]
    pub fn rides(&mut self, rig: &Rig, b: Id, t: f32, long: f32, at: Spot, turn: Quat, e: Ease, arc: [f32; 3]) -> f32 {
        let i = self.rides.iter().position(|r| r.0 == b).unwrap_or_else(|| {
            let q = &rig.bones[b as usize];
            let (_, turn, at) = q.rest.to_scale_rotation_translation();
            self.rides.push((b, vec![Key { t: 0.0, v: Lay { at: Spot::On(q.on, at), turn, arc: Vec3::ZERO }, e: Ease::Line }]));
            self.rides.len() - 1
        });
        let k = &mut self.rides[i].1;
        if t <= 0.0 && long <= 0.0 && k.len() == 1 { k[0].v = Lay { at, turn, arc: Vec3::ZERO }; return 0.0; }
        let l = *k.last().expect("it is somewhere");
        let t = t.max(l.t);
        k.push(Key { t, v: Lay { arc: Vec3::ZERO, ..l.v }, e: Ease::Line });
        k.push(Key { t: t + long.max(0.01), v: Lay { at, turn, arc: arc.into() }, e });
        self.until(t + long);
        t + long
    }
    /// Back to its joint, as it was made.
    pub fn returns(&mut self, rig: &Rig, b: Id, t: f32, long: f32, e: Ease, arc: [f32; 3]) -> f32 {
        let q = &rig.bones[b as usize];
        let (_, turn, at) = q.rest.to_scale_rotation_translation();
        self.rides(rig, b, t, long, Spot::On(q.on, at), turn, e, arc)
    }
    /// A part is not there, or is there again.
    pub fn shown(&mut self, b: Id, t: f32, long: f32, yes: bool) {
        let v = if yes { 0.0 } else { -1.0 };
        if t <= 0.0 && long <= 0.0 { self.set(b, Dof::Size, v) } else { self.go(b, Dof::Size, t, long.max(0.01), v, Ease::Soft); }
    }

    // ------------------------------------------------------------- chains and hoses

    fn cord(&mut self, c: usize) -> &mut CordPart {
        let i = self.cords.iter().position(|q| q.0 == c).unwrap_or_else(|| { self.cords.push((c, CordPart::default())); self.cords.len() - 1 });
        &mut self.cords[i].1
    }
    /// The drum at the first end of a chain ([`Rig::cord`]) turns until so many metres of it are out; 0: until it is tight, and tight from then on, wherever its other end goes.
    #[allow(clippy::too_many_arguments)]
    pub fn pays(&mut self, rig: &Rig, c: usize, t: f32, long: f32, metres: f32, e: Ease) -> f32 {
        let all = match &rig.joins[c] { crate::rig::Join::Cord(c) => c.long, _ => 0.0 };
        let k = self.cord(c).long.get_or_insert_with(|| Track(vec![Key { t: 0.0, v: all, e: Ease::Line }]));
        if t <= 0.0 && long <= 0.0 { k.0[0].v = metres; return 0.0; }
        k.go(t, long, metres, e);
        self.until(t + long);
        t + long
    }
    /// It rattles, so far.
    pub fn rattles(&mut self, c: usize, t: f32, long: f32, metres: f32) {
        self.cord(c).live.push((t, long, metres));
    }
    /// It is flicked: a wave runs along it, from its first end to the other, or back.
    pub fn whips(&mut self, c: usize, t: f32, long: f32, high: f32, back: bool) -> f32 {
        self.cord(c).waves.push((t, long, high, back));
        self.until(t + long);
        t + long
    }

    // ------------------------------------------------------------- arms

    pub fn hand(&self, arm: usize) -> Hand {'''),
('''    /// One of their joints is held fast there, from `t` on, or let go (`firm` 0).''','''    /// A hand of theirs shuts, 0 .. 1 a fist, or is left to them again: 0 their left, 1 their right.
    pub fn fist(&mut self, who: u8, side: usize, t: f32, long: f32, to: Option<f32>) {
        self.holds[who as usize].fist[side].push((t, long, to));
        self.until(t + long);
    }
    /// From then on nothing in that part hears them any more: it hangs. Or it does again.
    pub fn numbs(&mut self, who: u8, p: Part, t: f32, gone: bool) {
        self.holds[who as usize].numb.push((t, p, gone));
    }
    /// One of their joints is held fast there, from `t` on, or let go (`firm` 0).'''),
('''        self.cues.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.fx.sort_by''','''        for h in &mut self.holds {
            for f in &mut h.fist { f.sort_by(|a, b| a.0.total_cmp(&b.0)); }
            h.numb.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        self.cues.sort_by(|a, b| a.t.total_cmp(&b.t));
        self.fx.sort_by'''),
('''            match c.what { What::Deed(Deed::Off(q, k)) if k == i => p = Some(q), What::Deed(Deed::Fit(k)) if k == i => p = None, _ => {} }
        }
        p
    }''','''            match c.what { What::Deed(Deed::Off(q, k) | Deed::Loose(q, k)) if k == i => p = Some(q), What::Deed(Deed::Fit(k)) if k == i => p = None, _ => {} }
        }
        p
    }
    /// What is drawn apart from them just then and is theirs all the same ([`Deed::Loose`]): which part, which thing.
    pub fn apart(&self, t: f32) -> Vec<(Part, u8)> {
        let mut v: Vec<(Part, u8)> = vec![];
        for c in self.cues.iter().take_while(|c| c.t <= t) {
            match c.what { What::Deed(Deed::Loose(p, k)) => v.push((p, k)), What::Deed(Deed::Off(_, k) | Deed::Fit(k)) => v.retain(|q| q.1 != k), _ => {} }
        }
        v
    }'''),
('''    /// What is on somebody then who had `has` when it began.
    pub fn left(&self, has: u8, t: f32) -> u8 {
        self.cues.iter().take_while(|c| c.t <= t).fold(has, |h, c| match c.what {
            What::Deed(Deed::Off(p, _)) => h & !p.bit(),
            What::Deed(Deed::Fit(k)) => h | self.loose.iter().find(|l| l.0 == k).map_or(0, |l| l.1.bit()),
            _ => h,
        })
    }''','''    /// What is on somebody then who had `has` when it began. What has been drawn apart from them and is still theirs is not on them: see [`Score::apart`].
    pub fn left(&self, has: u8, t: f32) -> u8 {
        let mut apart: Vec<(Part, u8)> = vec![];
        self.cues.iter().take_while(|c| c.t <= t).fold(has, |h, c| match c.what {
            What::Deed(Deed::Off(p, k) | Deed::Loose(p, k)) => { apart.push((p, k)); h & !p.bit() }
            What::Deed(Deed::Fit(k)) => h | self.loose.iter().find(|l| l.0 == k).map(|l| l.1).or(apart.iter().find(|q| q.1 == k).map(|q| q.0)).map_or(0, |p| p.bit()),
            _ => h,
        })
    }'''),
('''        p.things = self.things.iter().map(|q| {''','''        for (c, q) in &self.cords {
            let Some(o) = p.cords.get_mut(*c) else { continue };
            if let Some(l) = &q.long { o.long = Some(l.at(t)); }
            for (t0, long, far) in &q.live {
                let u = (t - t0) / long.max(0.01);
                if (0.0..1.0).contains(&u) { o.live += far * (u * 7.0).min((1.0 - u) * 7.0).min(1.0); }
            }
            for (t0, long, high, back) in &q.waves {
                let u = (t - t0) / long.max(0.01);
                if (0.0..1.0).contains(&u) { o.wave = [if *back { 1.0 - u } else { u }, *high]; }
            }
        }
        for (b, keys) in &self.rides {
            let k = keys.partition_point(|k| k.t <= t).max(1);
            let a = &keys[k - 1];
            let r = match keys.get(k) {
                Some(b) => Rests { from: (a.v.at, a.v.turn), to: (b.v.at, b.v.turn), mix: b.e.at((t - a.t) / (b.t - a.t).max(1e-4)), arc: b.v.arc, grow: 1.0 },
                None => Rests { from: (a.v.at, a.v.turn), to: (a.v.at, a.v.turn), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 },
            };
            p.rides.retain(|q| q.0 != *b);
            p.rides.push((*b, r));
        }
        p.things = self.things.iter().map(|q| {'''),
('''            out.neck = h.neck;
            out.block = h.block;
''','''            out.neck = h.neck;
            out.block = h.block;
            out.fist = [thread(&h.fist[0], t), thread(&h.fist[1], t)];
            for (_, p, gone) in h.numb.iter().take_while(|n| n.0 <= t) { if *gone { out.numb |= p.bit() } else { out.numb &= !p.bit() } }
'''),
])

edit('src/doll.rs', [
('''    /// What moves each of their bones, by where their joints are.
    pub fn bones(&self, b: &Body) -> Vec<Affine3A> {''','''    /// What moves each of their bones, by where their joints are.
    pub fn bones(&self, b: &Body) -> Vec<Affine3A> {
        self.bones_with(b, [0.0; 2])
    }
    /// The same with their hands shut so far, left and right.
    pub fn bones_with(&self, b: &Body, fist: [f32; 2]) -> Vec<Affine3A> {'''),
('''            0..=23 => of(FIRST[i]),''','''            // (fingers, and a thumb across them)
            10 | 11 | 16 | 17 if fist[i / 16] > 0.0 => {
                let s = if i < 12 { 1.0 } else { -1.0 };
                let deg = fist[i / 16] * if i % 6 == 4 { 88.0 } else { 34.0 };
                of(FIRST[i]) * Affine3A::from_translation(self.rest[i]) * Affine3A::from_rotation_z((s * deg).to_radians()) * Affine3A::from_translation(-self.rest[i])
            }
            0..=23 => of(FIRST[i]),'''),
('''    pub fn rig(&self, b: &Body, press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        let m = self.bones(b);''','''    pub fn rig(&self, b: &Body, press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        self.rig_with(b, [0.0; 2], press)
    }
    /// The same with their hands shut so far, left and right.
    pub fn rig_with(&self, b: &Body, fist: [f32; 2], press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        let m = self.bones_with(b, fist);'''),
])

edit('examples/mill.rs', [
('''            match (doll, &h.crush) {
                (Some(d), Some(c)) =>''','''            // (what has been drawn apart from them does as if it were on them, somewhere else)
            let fist = h.fist.map(|f| f.unwrap_or(0.0));
            let mut whole = b.clone();
            for (part, k) in st.score.as_ref().map(|s| s.apart(t)).unwrap_or_default() {
                let Some(x) = f.things.get(k as usize) else { continue };
                whole.has = part.bit();
                let q = whole.moved(*x * b.at(part.root()).inverse());
                match doll { Some(d) => { let mut r = d.rig_with(&q, fist, None); if part == bloom_mill::body::Part::Head { d.masked(&mut r, &h.mask); } dolls.push(r) } None => loose.extend(Figure { has: part.bit(), ..st.figure.clone() }.boxes(&q)) }
            }
            match (doll, &h.crush) {
                (Some(d), Some(c)) =>'''),
('''                (Some(d), None) => { let mut r = d.rig(&b, None); d.masked(&mut r, &h.mask);''','''                (Some(d), None) => { let mut r = d.rig_with(&b, fist, None); d.masked(&mut r, &h.mask);'''),
('''            let Some(part) = st.score.as_ref().and_then(|s| s.part_of(i as u8, t)) else { continue };
''','''            let Some(part) = st.score.as_ref().and_then(|s| if s.apart(t).iter().any(|q| q.1 == i as u8) { None } else { s.part_of(i as u8, t) }) else { continue };
'''),
])
print('kit:', 'all in' if bad == 0 else f'{bad} not found')
sys.exit(1 if bad else 0)
