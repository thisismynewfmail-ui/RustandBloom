#!/usr/bin/env python3
"""my lines in other people's files of bloom_core: wire.py <src folder> [droid|all]. Does nothing twice; says what it could not do."""
import sys, os
R = sys.argv[1]
ALL = len(sys.argv) < 3 or sys.argv[2] == 'all'
bad = []
class File:
    def __init__(self, p): self.p = os.path.join(R, p); self.s = open(self.p).read(); self.was = self.s
    def sub(self, a, b, mark=None, n=1):
        """a -> b, unless b (or the mark) is there already"""
        if (mark or b) in self.s: return
        if a not in self.s: bad.append((self.p, a[:100])); return
        self.s = self.s.replace(a, b, n) if n else self.s.replace(a, b)
    def done(self):
        if self.s != self.was: open(self.p, 'w').write(self.s); print('wired', self.p)

# ------------------------------------------------------------------------------------------------ droid/mod.rs
f = File('droid/mod.rs')
f.sub('pub mod pieces;\n', 'pub mod pieces;\npub mod pressed;\n')
f.sub('''    #[serde(default, skip_serializing_if = "bare")]
    pub on: [Option<Limb>; 4],
}
''', '''    #[serde(default, skip_serializing_if = "bare")]
    pub on: [Option<Limb>; 4],
    /// it has been pressed, rolled out or torn up, and what is `on` it is in it (`pressed.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<pressed::How>,
}
''')
f.sub('        Lump { limb, on: [None; 4] }\n', '        Lump { limb, on: [None; 4], pressed: None }\n')
f.sub('''        self.all().map(|l| l.worth()).sum()
    }
    pub fn key(&self) -> u64 {
        self.on.iter().fold(self.limb.key(), |k, l| splitmix(k.rotate_left(7) ^ l.map_or(1, |l| l.key())))
    }
''', '''        self.all().map(|l| l.worth()).sum::<f32>() * self.pressed.map_or(1.0, |h| h.worth())
    }
    pub fn key(&self) -> u64 {
        let k = self.on.iter().fold(self.limb.key(), |k, l| splitmix(k.rotate_left(7) ^ l.map_or(1, |l| l.key())));
        self.pressed.map_or(k, |h| splitmix(k ^ (0x9E55 << (h as u32 * 8))))
    }
''')
f.sub('''    pub fn label(&self) -> String {
        let n = self.on.iter().flatten().count();
''', '''    pub fn label(&self) -> String {
        if let Some(h) = self.pressed {
            return h.label(self);
        }
        let n = self.on.iter().flatten().count();
''')
f.sub('''    /// there is somebody in that head
    Somebody,
}
''', '''    /// there is somebody in that head
    Somebody,
    /// one of the two has been pressed: there is no socket left in it
    Pressed,
}
''')
f.sub('''            Wont::Somebody => "There is somebody in that head.",
''', '''            Wont::Somebody => "There is somebody in that head.",
            Wont::Pressed => "It has been pressed. There is no socket left in it that anything would close on, until an android factory has cut it open.",
''')
f.sub('(`life::double`) */ Copied }', '(`life::double`) */ Copied, /** pressed, rolled out or half melted (`pressed.rs`), and cut open again */ Pressed, Opened }')
f.sub('''}
fn full() -> f32 {''', '''    /// what there was of its body has been pressed into a block or a plate, and its head with it: what, and out of what (`pressed.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<pressed::Pressed>>,
}
fn full() -> f32 {''', mark='pub pressed: Option<Box<pressed::Pressed>>')
f.sub('charge: 1.0, away: 0.0, ', 'charge: 1.0, away: 0.0, pressed: None, ')
f.sub('''    pub fn would(&self, l: &Lump, socket: Seat) -> Result<(), Wont> {
''', '''    pub fn would(&self, l: &Lump, socket: Seat) -> Result<(), Wont> {
        if self.pressed.is_some() || l.pressed.is_some() {
            return Err(Wont::Pressed);
        }
''')
f.sub('let l = Lump { limb: self.torso.take()?, on: std::mem::take(&mut self.limbs) };', 'let l = Lump { limb: self.torso.take()?, on: std::mem::take(&mut self.limbs), pressed: None };')
f.sub('''    pub fn mass(&self) -> f32 {
        self.all().map(|(_, l)| l.mass()).sum()
    }
''', '''    pub fn mass(&self) -> f32 {
        self.all().map(|(_, l)| l.mass()).sum::<f32>() + self.pressed.as_ref().map_or(0.0, |q| q.mass())
    }
''')
f.sub('''    pub fn worth(&self) -> f32 {
        self.all().map(|(_, l)| l.worth()).sum()
    }
''', '''    pub fn worth(&self) -> f32 {
        self.all().map(|(_, l)| l.worth()).sum::<f32>() + self.pressed.as_ref().map_or(0.0, |q| q.worth())
    }
''')
f.sub('''                n += w;
            }
        }
        v / n
    }
''', '''                n += w;
            }
        }
        v / n * if self.pressed.is_some() { 0.5 } else { 1.0 }
    }
''')
f.sub('''        let sense = 0.35 + 0.65 * h.sound();
''', '''        let sense = (0.35 + 0.65 * h.sound()) * self.pressed.as_ref().map_or(1.0, |q| q.lets_in());
''')
f.sub('''        Seat::ALL.into_iter().fold(self.on as u64, |k, s| splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())))
    }
    /// Its body in one line''', '''        let k = Seat::ALL.into_iter().fold(self.on as u64, |k, s| splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
        self.pressed.as_ref().map_or(k, |q| splitmix(k ^ q.key()))
    }
    /// Its body in one line''')
f.sub('''        let h = self.head.model();
        let Some(t) = &self.torso else {''', '''        let h = self.head.model();
        if let Some(q) = &self.pressed {
            let who = crate::civ::phrase::an(h.name);
            return if q.how == pressed::How::Slag { format!("{who}, {}", q.about()) } else { format!("{}, with {who} in it: {}", q.about(), q.holds()) };
        }
        let Some(t) = &self.torso else {''')
f.done()

# ------------------------------------------------------------------------------------------------ droid/form.rs
f = File('droid/form.rs')
f.sub('''    pub charge: f32,
    pub dread: f32,
}

impl Figure {''', '''    pub charge: f32,
    pub dread: f32,
    /// all of it is one block, or a plate (`pressed.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<super::pressed::Pressed>>,
}

impl Figure {''')
f.sub('cast, on: d.on, charge, dread: d.dread }', 'cast, on: d.on, charge, dread: d.dread, pressed: d.pressed.clone() }')
f.sub('on: awake, charge: awake as u8 as f32, dread: 0.0 };', 'on: awake, charge: awake as u8 as f32, dread: 0.0, pressed: None };')
f.sub('''        Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())))
''', '''        let k = Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
        self.pressed.as_ref().map_or(k, |q| crate::rng::splitmix(k ^ q.key()))
''')
f.sub('''        let head = own(Seat::Head);
        let Some(torso) = own(Seat::Torso) else {''', '''        let head = own(Seat::Head);
        if let (Some(h), Some(q)) = (&head, &self.pressed) {
            return super::pressed::outline(h.clone(), self.head.as_ref().map_or(Class::Basic, |l| l.class), q);
        }
        let Some(torso) = own(Seat::Torso) else {''')
f.sub('''pub fn build(p: &PersonLook, f: &Figure) -> PersonMesh {
''', '''pub fn build(p: &PersonLook, f: &Figure) -> PersonMesh {
    if let Some(q) = &f.pressed {
        return super::pressed::build(p, f, q);
    }
''')
f.sub('''pub fn clenched(l: &Lump, q: &Loose) -> Vec<(Vec3, Vec3)> {
''', '''pub fn clenched(l: &Lump, q: &Loose) -> Vec<(Vec3, Vec3)> {
    if l.pressed.is_some() {
        // (there is nothing in it any more that could)
        return q.body.pos.iter().zip(&q.body.nrm).map(|(p, n)| (Vec3::from(*p), Vec3::from(*n))).collect();
    }
''')
f.sub('''pub fn loose_as(l: &Lump, pose: &Pose) -> Loose {
''', '''pub fn loose_as(l: &Lump, pose: &Pose) -> Loose {
    if let Some(how) = l.pressed {
        return super::pressed::loose(l, how);
    }
''')
f.done()

# ------------------------------------------------------------------------------------------------ droid/pieces.rs
f = File('droid/pieces.rs')
f.sub('cast, on: true, charge: 1.0, dread: 0.0 }', 'cast, on: true, charge: 1.0, dread: 0.0, pressed: None }', mark='dread: 0.0, pressed: None }', n=0)
f.done()

# ------------------------------------------------------------------------------------------------ body
f = File('body/shape.rs')
f.sub('''    pub odd: Option<std::sync::Arc<Odd>>,
''', '''    pub odd: Option<std::sync::Arc<Odd>>,
    /// all of it is one block, down to the ground, and so high up in it are the eyes, texels (`droid::pressed`)
    pub block: Option<f32>,
''')
f.sub('''            odd: None,
            torso,''', '''            odd: None,
            block: None,
            torso,''')
f.sub('''    /// Nothing but the head, standing on the end of its neck: everything else is where the ground is.
''', '''    /// How far the end of its neck stands out under the jaw, texels. (Whoever is a block has none.)
    pub fn stub(&self) -> f32 {
        if self.block.is_some() { 0.0 } else { 0.55 * self.head_h / 12.6 }
    }
    /// Nothing but the head, standing on the end of its neck: everything else is where the ground is.
''')
f.done()
f = File('body/skeleton.rs')
f.sub('''        set(B::Head, 0.0, s.chin + 0.5 * k, 0.4 * k);
''', '''        // (in a block it is wherever the eyes have got to)
        set(B::Head, 0.0, s.block.map_or(s.chin + 0.5 * k, |e| e - 3.4 * s.head_h / 13.0), 0.4 * k);
''')
f.done()
if not ALL:
    for b in bad: print('NOT FOUND', *b)
    sys.exit(len(bad) > 0)

# ------------------------------------------------------------------------------------------------ anim: a block does not lean, and does not rock
f = File('anim/gait.rs')
f.sub('let most = ((1.2 + 0.55 * s.head_h / 12.6) / (s.head_w', 'let most = ((1.2 + s.stub()) / (s.head_w')
f.sub('''        let r = g.lie * euler([cock.x, cock.y, cock.z]) * Quat::from_scaled_axis(shake.skull * 0.6);
''', '''        let mut skull = shake.skull * 0.6;
        if s.block.is_some() {
            // (all of it is one block. What goes through it when it is beside itself one can feel with a hand on it, and hardly see)
            cock = Vec3::new((t * 61.0).sin(), (t * 53.0 + 0.7).sin(), (t * 71.0 + 1.9).sin()) * (0.45 * beside * (16.0 / s.h.max(s.head_w)).min(1.0));
            skull = Vec3::ZERO;
        }
        let r = g.lie * euler([cock.x, cock.y, cock.z]) * Quat::from_scaled_axis(skull);
''')
f.sub('''    Vec3::new(0.0, s.h * 0.5, -0.35 * s.head_h / 13.0)
}
''', '''    Vec3::new(0.0, s.h * 0.5, if s.block.is_some() { 0.0 } else { -0.35 * s.head_h / 13.0 })
}
''')
f.done()
f = File('anim/laid.rs')
f.sub('''    Vec3::Y * (s.chin - 0.55 * s.head_h / 12.6)
''', '''    Vec3::Y * (s.chin - s.stub())
''')
f.sub('s.head_w * 0.5, s.head_d * 0.5, 0.55 * s.head_h / 12.6);', 's.head_w * 0.5, s.head_d * 0.5, s.stub());')
f.sub('''    Vec3::new(s.head_w, s.head_h + 0.55 * s.head_h / 12.6, s.head_d) / 32.0
''', '''    Vec3::new(s.head_w, if s.block.is_some() { s.h } else { s.head_h + s.stub() }, s.head_d) / 32.0
''')
f.sub('''    /// It is beside itself, and rocks:''', '''    /// Whoever has been pressed lies as they were put: they do not lean to what they look at, and when they are beside themselves there is no more to be seen
    /// of it than a shiver. (`droid::pressed`)
    #[test]
    fn a_block_does_not_lean() {
        use crate::droid::{code::Cast, form::Figure, pressed::How, Class, Droid};
        for (c, how) in [(Class::Basic, How::Cube), (Class::Labor, How::Cube), (Class::Fembot, How::Plate), (Class::Nandroid, How::Slag)] {
            let mut r = crate::rng::Rng::new(7);
            let mut d = Droid::new(c, 0, &mut r);
            assert!(d.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0) && !d.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0));
            let size = glam::Vec3::from(d.pressed.as_ref().expect("just now").size);
            let mut a = Animator::new(Figure::of(&d, Cast::plain(), 1.0).shape(), Style::of(false, 0.5, 0.4, 0.6), true, 3);
            let m = Make::of(&d, &Cast::plain());
            assert!((super::size(&a.shape) - size).abs().max_element() < 1e-3);
            for lie in ways() {
                let m = told(&m, &lie);
                let mut d = drive(&FLAT, &m, Stance::Stand);
                (d.pos, d.mood.fear, d.mood.sadness) = (lie.translation.into(), 1.0, 0.6);
                let mut most = 0.0f32;
                for f in 0..120 {
                    d.gaze = Some(d.pos + Vec3::new(1.5, 1.0, -0.5));
                    a.update(1.0 / 60.0, &d);
                    if f < 20 { continue; }
                    let at = drawn(&a, &node(&a, &lie, 0.0));
                    most = most.max(turn_of(&at).angle_between(turn_of(&lie)).to_degrees());
                    assert!((at.translation - lie.translation).length() < 0.02, "{c:?}: {} cm off", (at.translation - lie.translation).length() * 100.0);
                }
                assert!((0.04..1.2).contains(&most), "{c:?}: {most}");
            }
            // (and it looks out in front, somewhere between the ground and its upper edge)
            let eye = a.eye_pos() / 32.0;
            assert!(a.rest.at(B::Head).y > 0.0 && eye.is_finite());
        }
    }

    /// It is beside itself, and rocks:''', mark='fn a_block_does_not_lean')
f.done()

# ------------------------------------------------------------------------------------------------ life: how it falls, what it is called, what is done with it
f = File('life/tumble.rs')
f.sub('''    /// Whoever has nothing to stand on, as they are just now.
    pub fn of(d: &Droid, s: &Shape) -> Stone {
''', '''    /// Somebody who has been pressed, from the middle of the side they stand on; or a thing that has been, from the middle of it. It is flat, and hard, and lies
    /// where it comes down; and another will stand on it.
    pub fn slab(size: Vec3, mass: f32, stands: bool) -> Stone {
        let half = (size * 0.5).max(Vec3::splat(0.01));
        let r = (half.min_element() * 0.24).clamp(0.008, 0.05).min(half.min_element());
        let (i, mid) = (half - r, if stands { Vec3::Y * half.y } else { Vec3::ZERO });
        // (a hand's breadth apart, along the edges of it: a wall that long would be a thousand balls, and nobody would notice)
        let n = i.to_array().map(|v| if v < 0.008 { 1 } else { (2 + (2.0 * v / 0.15) as i32).min(9) });
        let along = |k: i32, n: i32, v: f32| if n == 1 { 0.0 } else { -v + 2.0 * v * k as f32 / (n - 1) as f32 };
        let rim = |k: i32, n: i32| k == 0 || k == n - 1;
        let mut balls = vec![];
        for x in 0..n[0] {
            for y in 0..n[1] {
                for z in 0..n[2] {
                    if rim(x, n[0]) as u8 + rim(y, n[1]) as u8 + rim(z, n[2]) as u8 >= 2 {
                        balls.push((mid + Vec3::new(along(x, n[0], i.x), along(y, n[1], i.y), along(z, n[2], i.z)), r));
                    }
                }
            }
        }
        let s = size.max(Vec3::splat(0.04));
        let gyre = Vec3::new(s.y * s.y + s.z * s.z, s.x * s.x + s.z * s.z, s.x * s.x + s.y * s.y) / 12.0;
        Stone { balls, heavy: mid, mass: mass.max(0.05), gyre, spring: 0.05, float: 0.3 }
    }
    /// Whoever has nothing to stand on, as they are just now.
    pub fn of(d: &Droid, s: &Shape) -> Stone {
        if let Some(q) = &d.pressed {
            return Stone::slab(q.size(), d.mass(), true);
        }
''')
f.sub('''        let half = l.bulk().1;
        if l.limb.seat == Seat::Head {''', '''        let half = l.bulk().1;
        if l.pressed.is_some() {
            return Stone::slab(half * 2.0, l.mass(), false);
        }
        if l.limb.seat == Seat::Head {''')
f.sub('''    /// Whoever walks into it moves it along; and it knows whom it has knocked against.
''', '''    /// Whoever has been pressed falls as a crate does: it comes to lie on one of its sides, not on an edge and not in the ground; and another comes to lie on it. A
    /// plate falls over.
    #[test]
    fn a_block_lies_flat_and_another_stands_on_it() {
        let floor = floor(8);
        let flat = |f: &Fall| [Vec3::X, Vec3::Y, Vec3::Z].iter().map(|a| (f.turn * *a).y.abs()).fold(0.0, f32::max);
        for (k, side) in [0.25f32, 0.5, 0.75, 1.0].into_iter().enumerate() {
            let s = Stone::slab(Vec3::splat(side), 700.0 * side.powi(3), true);
            assert!(s.balls.len() < 400, "{}", s.balls.len());
            for j in 0..6 {
                let mut f = Fall::new(Vec3::new(0.0, 1.2, 0.0), Quat::from_rotation_x(0.35 * j as f32) * Quat::from_rotation_z(0.2 * k as f32 + 0.21 * j as f32));
                f.vel = Vec3::new(0.8, 0.0, 0.3);
                let (t, _) = run(&s, &mut f, &floor, 15.0, &mut |_| false);
                assert!(t < 14.0 && flat(&f) > 0.985, "{side} m, thrown {j}: it stands on an edge after {t:.1} s: {f:?}");
                assert!((f.at.y + s.low(f.turn)).abs() < 0.015, "{side} m: {:.3} m over the ground", f.at.y + s.low(f.turn));
            }
            // ---- let down on another that lies there
            let mut b = floor.clone();
            b.push([-side * 0.5, 0.0, -side * 0.5, side * 0.5, side, side * 0.5]);
            let mut f = Fall::new(Vec3::new(0.05 * side, side + 0.06, -0.04 * side), Quat::from_rotation_y(0.3));
            let (t, _) = run(&s, &mut f, &b, 15.0, &mut |_| false);
            assert!(t < 5.0 && (f.at.y - side).abs() < 0.015 && flat(&f) > 0.999, "{side} m: {f:?}");
        }
        let s = Stone::slab(Vec3::new(0.6, 1.8, 0.025), 60.0, true);
        assert!(s.balls.len() < 400, "{}", s.balls.len());
        let mut f = Fall::new(Vec3::new(0.0, 0.3, 0.0), Quat::from_rotation_x(0.12));
        let (t, _) = run(&s, &mut f, &floor, 15.0, &mut |_| false);
        assert!(t < 14.0 && (f.turn * Vec3::Z).y.abs() > 0.99, "a plate stands by itself: {f:?}");
    }

    /// Whoever walks into it moves it along; and it knows whom it has knocked against.
''', mark='fn a_block_lies_flat_and_another_stands_on_it')
f.done()

f = File('life/made.rs')
f.sub('''        self.twin.iter_mut().for_each(|t| t.rename(re));
''', '''        self.twin.iter_mut().for_each(|t| t.rename(re));
        self.pressed.iter_mut().for_each(|q| q.rename(re));
''')
f.sub('''    pub fn bulk(&self) -> (Vec3, Vec3) {
''', '''    pub fn bulk(&self) -> (Vec3, Vec3) {
        if let Some(how) = self.pressed {
            let half = crate::droid::pressed::bulk(self, how);
            return (-half, half);
        }
''')
f.done()

f = File('anim/mod.rs')
f.sub('''    /// what has hold of them, if anything has; and how they were when it let go
    grip: Option<Box<held::Grip>>,
''', '''    /// half as broad as what they have between their hands, texels: nought, as long as that is no broader than a head
    pub broad: f32,
    /// what has hold of them, if anything has; and how they were when it let go
    grip: Option<Box<held::Grip>>,
''')
f.sub('''            works: None,
            grip: None,
''', '''            works: None,
            broad: 0.0,
            grip: None,
''')
f.done()

f = File('anim/servo.rs')
f.sub('''        Vec3::new(mid + side * ((p.x - mid) * side).max(HEAD), p.y, p.z)
''', '''        // (and what is broader is held out farther, or they would stand in it)
        let z = if self.broad > HEAD && matches!(a, A::Front) { p.z.min(-self.broad.min(9.0) - 5.5 * self.shape.s) } else { p.z };
        Vec3::new(mid + side * ((p.x - mid) * side).max(HEAD).max(self.broad), p.y, z)
''')
f.sub('''        let z = -Vec3::new(to.x, to.y * 0.55, to.z).normalize_or(Vec3::Z);
''', '''        let z = -Vec3::new(to.x, to.y * if self.broad > HEAD { 0.25 } else { 0.55 }, to.z).normalize_or(Vec3::Z);
''')
f.done()

f = File('life/mill/deeds.rs')
f.sub('''            [a] => { for x in parts { self.wires_left_over(l, &x); } It::Soul(*a) }
''', '''            [a] => { for x in parts { if !self.goes_in_with(*a, &x) { self.wires_left_over(l, &x); } } It::Soul(*a) }
''')
f.done()

f = File('life/double.rs')
f.sub('let x = Lump { limb: t, on: l.limbs };', 'let x = Lump { limb: t, on: l.limbs, pressed: None };')
f.sub('''            away: 0.0,
            twin: Some(Box::new(Twin {''', '''            away: 0.0,
            pressed: None,
            twin: Some(Box::new(Twin {''')
f.sub('''                Change::Copied => ("they made another of me, and I watched".into(), -0.3),
''', '''                Change::Copied => ("they made another of me, and I watched".into(), -0.3),
                Change::Pressed => (format!("the walls came, from all sides{by}, and were not in any hurry"), -0.95),
                Change::Opened => ("somebody cut along one side, and let the light in".into(), 0.6),
''')
f.sub('''        if d.price.is_some() {
            return Err("There is a ticket on that one.".into());
        }
        if self.being_copied(q.of)''', '''        if let Some(b) = d.block() {
            return Err(format!("They need the head by itself, and {given} is {}. That would have to be cut open first.", b.how.inside()));
        }
        if d.price.is_some() {
            return Err("There is a ticket on that one.".into());
        }
        if self.being_copied(q.of)''')
f.sub('''        if !q.alive() || q.droid.as_deref().is_none_or(|d| d.head.broken()) {
            return 0;
        }
        let l = q.home''', '''        if !q.alive() || q.droid.as_deref().is_none_or(|d| d.head.broken() || d.pressed.is_some()) {
            return 0;
        }
        let l = q.home''')
f.done()

f = File('life/bidding.rs')
f.sub('''                    Change::Scrapped => format!("Taken to pieces{}", by(p.by, "by")),
''', '''                    Change::Scrapped => format!("Taken to pieces{}", by(p.by, "by")),
                    Change::Pressed => format!("{}{}", capital(d.block().filter(|q| q.when == p.when).map_or("pressed", |q| q.how.done())), by(p.by, "by")),
                    Change::Opened => format!("Cut open again{}", by(p.by, "by the leave of")),
''')
f.done()

f = File('life/berth.rs')
f.sub('''        let trunk = self.soc.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some());
        let straps = berths::how_held(q.kind) == Some(Hold::Strapped);
''', '''        if let Some(b) = self.soc.p(id).droid.as_ref().and_then(|d| d.block()) {
            return Err(format!("{name} has no neck any more that a collar would close on. {} is {}, and can only be stood somewhere.", name, b.how.name()));
        }
        let trunk = self.soc.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some());
        let straps = berths::how_held(q.kind) == Some(Hold::Strapped);
''', mark='has no neck any more that a collar')
f.sub('''        let Some(head) = self.soc.p(id).droid.as_ref().map(|d| d.head) else { return false };
''', '''        let Some(ticket) = self.soc.p(id).droid.as_ref().map(|d| d.ticket()) else { return false };
''')
f.sub('''        bag.slots[i] = Some(Stack::part(Lump::from(head)));
        if sync''', '''        bag.slots[i] = Some(Stack::part(ticket));
        if sync''')
f.sub('''        if by == PLAYER && !self.soc.p(by).bag.iter().any(|s| soul_of(Some(s)) == Some(id)) && !self.ticket_for(by, id, true) {
''', '''        if let Some(q) = self.soc.p(id).droid.as_ref().and_then(|d| d.block()) {
            return Err(format!("There is no bag that {} goes into.", q.how.name()));
        }
        if by == PLAYER && !self.soc.p(by).bag.iter().any(|s| soul_of(Some(s)) == Some(id)) && !self.ticket_for(by, id, true) {
''')
f.sub('v.push(Lump { limb: t, on: d.limbs });', 'v.push(Lump { limb: t, on: d.limbs, pressed: None });')
f.sub('''    /// It falls, rolls, floats, and in the end lies there.
    fn falls(''', '''    /// Whoever has been pressed, and whatever has been, lies there as hard as a crate, and another will stand on it: those that have come to lie near a point, as boxes.
    /// (`but`: a thing that is not to stand on itself.)
    pub(super) fn blocks(&self, c: Vec3, far: f32, but: Option<u32>) -> Vec<[f32; 6]> {
        use crate::droid::pressed::box_of;
        let mut v: Vec<[f32; 6]> = self.near(c, far + 1.2).filter(|s| s.head && !s.kept).filter_map(|s| {
            let size = self.soc.p(s.id).droid.as_ref()?.block()?.size();
            let l = self.get(s.id)?.lay.as_deref().filter(|l| l.rest)?;
            Some(box_of(size, l.fall.turn, l.fall.at + l.fall.turn * Vec3::Y * size.y * 0.5))
        }).collect();
        v.extend(self.things.iter().filter(|t| t.rest && Some(t.id) != but && (t.pos - c).length_squared() < (far + 1.2).powi(2)).filter_map(|t| {
            let l = t.stack.lump.as_deref().filter(|l| l.pressed.is_some())?;
            t.turn.map(|(q, up)| box_of(l.bulk().1 * 2.0, q, t.pos + Vec3::Y * up))
        }));
        v
    }
    /// The top of whatever lies there that is a block, if that is what somebody is.
    pub(super) fn top_of(&self, id: Id) -> Option<Vec3> {
        self.soc.p(id).droid.as_ref()?.block()?;
        let l = self.get(id)?.lay.as_deref().filter(|l| l.rest)?;
        let mid = l.fall.at + l.fall.turn * l.stone.heavy;
        Some(Vec3::new(mid.x, l.fall.at.y + l.stone.high(l.fall.turn), mid.z))
    }

    /// It falls, rolls, floats, and in the end lies there.
    fn falls(''', mark='fn blocks(&self, c: Vec3')
f.sub('''        let boxes = self.hard(&mut r, c, far);
''', '''        let mut boxes = self.hard(&mut r, c, far);
        boxes.extend(self.blocks(c, far, None));
''')
f.sub('''        let v = self.hard(&mut r, at + Vec3::Y * tall * 0.5, tall + 0.5);
''', '''        let mut v = self.hard(&mut r, at + Vec3::Y * tall * 0.5, tall + 0.5);
        v.extend(self.blocks(at + Vec3::Y * tall * 0.5, tall + 0.5, None));
''')
f.sub('''            let boxes = self.hard(&mut r, pos, s.reach() + f.vel.length() * dt + 0.2);
''', '''            let far = s.reach() + f.vel.length() * dt + 0.2;
            let mut boxes = self.hard(&mut r, pos, far);
            boxes.extend(self.blocks(pos, far, Some(t.id)));
''')
f.sub('''        self.put_android(id, Berth::Held(by), at);
        self.on_stage(id);
''', '''        self.put_android(id, Berth::Held(by), at);
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()) {
            // (whatever stood on them does not any more)
            self.unsettle(at, 1.6);
        }
        self.on_stage(id);
''', mark='(whatever stood on them does not any more)')
f.sub('brow: Vec3::new(0.0, s.head_h * 0.50 / PX,', 'brow: Vec3::new(0.0, s.block.unwrap_or(s.head_h * 0.50) / PX,')
f.sub('''    fn stumbled_over(&self, l: &Lay, id: Id) -> bool {
''', '''    fn stumbled_over(&self, l: &Lay, id: Id) -> bool {
        if self.soc.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()) {
            // (nobody moves a block of steel by not looking)
            return false;
        }
''')
f.done()

f = File('life/carry.rs')
f.sub('''            Aim::Person { id, dist, side, .. } if who == 0 && *dist < REACH => {
''', '''            // (whoever is a block lies there as a crate does: something may stand on them)
            Aim::Person { id, dist, .. } if *dist < REACH && self.top_of(*id).is_some() => return self.top_of(*id).map(|at| Ok(Onto::Down(at))),
            Aim::Person { id, dist, side, .. } if who == 0 && *dist < REACH => {
''')
f.sub('p.droid.as_ref().is_some_and(|d| d.torso.is_none() && d.berth == Berth::Free) }', 'p.droid.as_ref().is_some_and(|d| d.torso.is_none() && d.pressed.is_none() && d.berth == Berth::Free) }')
f.done()
f = File('life/finders.rs')
f.sub('''        let only_head = d.torso.is_none();
''', '''        // (a cube with somebody in it goes into no lamp, on no heap of heads, and hurts whoever kicks it)
        let only_head = d.torso.is_none() && d.pressed.is_none();
''')
f.sub('let (awake, only_head) = (self.p(id).wakeful(), d.torso.is_none());', 'let (awake, only_head) = (self.p(id).wakeful(), d.torso.is_none() && d.pressed.is_none());')
f.done()

f = File('life/sense.rs')
f.sub('''    pub fn speak(&mut self, a: &mut Live, to: Id, text: String, loud: f32) {
''', '''    pub fn speak(&mut self, a: &mut Live, to: Id, text: String, loud: f32) {
        // (out of a block of steel it comes as if from the next room)
        let loud = loud * self.soc.p(a.id).droid.as_ref().and_then(|d| d.block()).map_or(1.0, |q| q.lets_out());
''')
f.done()

f = File('life/attended.rs')
f.sub('''        let whole = if d.torso.is_some() { "what is left is a head on a trunk" } else { "there is only a head left" };
''', '''        let whole = if let Some(q) = d.block() { q.how.left() } else if d.torso.is_some() { "what is left is a head on a trunk" } else { "there is only a head left" };
''')
f.done()
f = File('life/clockwork.rs')
f.sub('''            Perch::Left => if d.torso.is_none() {''', '''            Perch::Left if d.pressed.is_some() => format!("{}, awake", d.block().map_or("", |q| q.how.inside())),
            Perch::Left => if d.torso.is_none() {''')
f.sub('''    /// Only the head is left.
    pub fn bodiless(&self) -> bool {''', '''    /// There is a block round it, and that was its body.
    pub fn pressed(&self) -> bool {
        self.d.pressed.is_some()
    }
    /// Only the head is left.
    pub fn bodiless(&self) -> bool {''')
f.done()
f = File('life/dealings.rs')
f.sub('''            let head = d.is_some_and(|d| d.torso.is_none());
''', '''            let head = d.is_some_and(|d| d.torso.is_none() && d.pressed.is_none());
            let block = d.is_some_and(|d| d.pressed.is_some());
''')
f.sub('''                add(if head { 0.7 + 0.8 * uneasy + 0.6 * warm.max(0.0) } else { 0.0 }, i, &[''', '''                add(if block { 1.2 + 0.8 * uneasy + 0.8 * warm.max(0.0) } else { 0.0 }, i, &["There's a face in the side of it, and it blinks.", "Somebody folded {them}. Somebody stood there, and folded {them}, and then went home.", "It said good morning. It's as high as my knee, and it's got a sleeve sticking out of it, and it said good morning.", "If I stood on that, I'd be standing on {them}."]);
                add(if head { 0.7 + 0.8 * uneasy + 0.6 * warm.max(0.0) } else { 0.0 }, i, &[''', mark='add(if block {')
f.done()

f = File('life/society.rs')
f.sub('''            Deed::Unmade if m.by == 0 =>''', '''            Deed::Unmade if crate::droid::pressed::How::ALL.iter().any(|h| h.done() == m.note) => if m.by == 0 { format!("{y} was {} in {place}", m.note) } else { format!("{x} had {y} {} in {place}", m.note) },
            Deed::Unmade if m.by == 0 =>''')
f.done()

f = File('life/works.rs')
f.sub('''                told = (how != Leave::Own).then_some((Deed::Healed, 0.2 + 0.1 * own));
            }
            _ => {}
''', '''                told = (how != Leave::Own).then_some((Deed::Healed, 0.2 + 0.1 * own));
            }
            // (everything at once, and they were there for all of it: `life::pressed`)
            Change::Pressed => {
                (h.fear, h.surprise, h.grief) = ((0.75 * nerve).min(1.0), 0.6, 0.45);
                h.anger = if how == Leave::Force { 0.2 + 0.6 * q.aggro } else { 0.05 };
                (p.need.safety, p.need.comfort, p.need.purpose) = (0.0, 0.0, (p.need.purpose - 0.5).max(0.0));
                d.dread = (d.dread + 0.50 * nerve).clamp(0.0, 1.0);
                (like, trust, fear) = (-0.45 * k, -0.45 * k, 0.55 * k * nerve);
                told = (how != Leave::Own).then_some((Deed::Unmade, -0.95));
            }
            Change::Opened => {
                (h.joy, h.surprise, h.fear) = (0.45, 0.5, 0.15 * nerve);
                (p.need.safety, p.need.comfort) = ((p.need.safety + 0.3).min(1.0), (p.need.comfort + 0.2).min(1.0));
                d.dread = (d.dread - 0.30).max(0.0);
                (like, trust, fear) = (0.35, 0.30, -0.10);
                told = (how != Leave::Own).then_some((Deed::Healed, 0.85));
            }
            _ => {}
''')
f.sub('''        if let Some((act, feel)) = told {
            p.remember(Memory { when: now, act, by, to: id, place: town, feel, sure: 1.0, from: 0, note: l.plain() });
        }
''', '''        if let Some((act, feel)) = told {
            let note = p.droid.as_ref().and_then(|d| d.block()).filter(|_| what == Change::Pressed).map_or_else(|| l.plain(), |q| q.how.done().into());
            p.remember(Memory { when: now, act, by, to: id, place: town, feel, sure: 1.0, from: 0, note });
        }
''')
f.sub('''        let kind = l.model().name;
        Some(match (what, how) {
''', '''        let kind = l.model().name;
        if let (Change::Pressed | Change::Opened, Some(d)) = (what, self.p(id).droid.as_deref()) {
            return Some((super::pressed::written(d, what, &hand, self.p(id).genome.dev), 0.95));
        }
        Some(match (what, how) {
''')
f.sub('    fn felt(&mut self,', '    pub(super) fn felt(&mut self,')
f.sub('    fn it_remembers(&mut self,', '    pub(super) fn it_remembers(&mut self,')
f.done()

f = File('life/mod.rs')
f.sub('pub mod presence;\n', 'pub mod presence;\npub mod pressed;\n')
f.done()

f = File('llm/clockwork.rs')
f.sub('''    let what = if d.torso.is_none() { "only a head" } else { "a head and a trunk, and nothing to stand on" };
''', '''    let pressed = d.block().map(|q| q.you());
    let what = if let Some(q) = &pressed { q.as_str() } else if d.torso.is_none() { "only a head" } else { "a head and a trunk, and nothing to stand on" };
''')
f.sub('''    let mut o = if d.torso.is_none() { ", only a head".to_string() } else { String::new() };
''', '''    let mut o = if let Some(q) = d.block() { format!(", {}, with the face still in it", q.how.done()) } else if d.torso.is_none() { ", only a head".to_string() } else { String::new() };
''')
f.sub('''        // (what is not there anybody can see, and has been told)
    } else if d.torso.is_none() {''', '''        // (what is not there anybody can see, and has been told)
    } else if let Some(q) = d.block() {
        v.push(format!("{they} has been {}", q.how.done()));
    } else if d.torso.is_none() {''')
f.done()

# ------------------------------------------------------------------------------------------------ an android factory cuts them open
f = File('life/bay.rs')
f.sub('''            v.extend(d.all().filter(|(s, _)| free(s)).map(|(s, l)| OnBench { which: Which::Fitted(id, s), limb: *l, whose: q.given.clone(), there: true }));
''', '''            v.extend(d.all().filter(|(s, _)| free(s)).map(|(s, l)| OnBench { which: Which::Fitted(id, s), limb: *l, whose: q.given.clone(), there: true }));
            if let Some(b) = d.block() {
                // (whatever is in the block they cut out of it before they mend it: the trunk first, and the rest hangs on that)
                v.extend(b.ruins().into_iter().filter(|(s, _)| makes && *s == Seat::Torso && free(s)).map(|(s, l)| OnBench { which: Which::Fitted(id, s), limb: l, whose: format!("{}, {}", q.given, b.how.inside()), there: true }));
                continue;
            }
''', mark='(whatever is in the block they cut out of it before they mend it')
f.sub('''        self.soc.p(id).droid.as_ref().filter(|d| d.lacks().any(|q| q == s))?;
''', '''        self.soc.p(id).droid.as_ref().filter(|d| d.pressed.is_none() && d.lacks().any(|q| q == s))?;
''')
f.sub('''let l = q.droid.as_ref().and_then(|d| d.limb(s)).copied().or_else(|| self.to_be_made(w)).ok_or_else(gone)?;
''', '''let inside = || q.droid.as_ref()?.block()?.ruins().into_iter().find(|r| r.0 == s).map(|r| r.1);
                let l = q.droid.as_ref().and_then(|d| d.limb(s)).copied().or_else(|| self.to_be_made(w)).or_else(inside).ok_or_else(gone)?;
''')
f.sub('''        if !new && !bench.takes(&part) {
            return Err(TOO_FAR_GONE.into());
        }
''', '''        let block = match what { Which::Fitted(id, _) => self.soc.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()), _ => false };
        if block && bench.rough {
            return Err("They have nothing here to cut that open with. For that one would have to go to a works.".into());
        }
        if !new && !bench.takes(&part) {
            return Err(TOO_FAR_GONE.into());
        }
''')
f.sub('''        let coins = if bench.rough { (coins * ROUGH).max(1.0) } else { coins };
''', '''        let coins = if bench.rough { (coins * ROUGH).max(1.0) } else { coins };
        // (and first they have to be got out of it)
        let (coins, hours) = if block { (coins + 18.0, hours + 6.0) } else { (coins, hours) };
''')
f.sub('''                let how = if by == j.hands { Leave::Trust } else { Leave::Papers };
''', '''                let how = if by == j.hands { Leave::Trust } else { Leave::Papers };
                if self.p(id).droid.as_ref().is_some_and(|d| d.pressed.is_some()) {
                    // (whatever it was that one asked for: they are cut out of the block first)
                    self.is_opened(id, by);
                }
''')
f.done()

f = File('life/stage.rs')
f.sub('''        self.sol.gather(&mut r, spans.as_ref().filter(|_| a.over < self.time), lo, hi);
''', '''        self.sol.gather(&mut r, spans.as_ref().filter(|_| a.over < self.time), lo, hi);
        // (and whoever has been pressed lies there as hard as a crate: `droid::pressed`)
        let hard = self.blocks(a.pos, 0.9, None);
        self.sol.b.extend(hard);
''')
f.done()
f = File('life/mill/victims.rs')
f.sub('''pub(in crate::life) fn is_flat(d: &Droid) -> bool {
    let _ = d;
    false
}
''', '''pub(in crate::life) fn is_flat(d: &Droid) -> bool {
    d.pressed.is_some()
}
''')
f.done()

# ------------------------------------------------------------------------------------------------ what they say themselves
f = File('life/cogs.rs')
f.sub('''                Class::Misc => &["Oh! Oh, it's gone out from under me! Where's the road?", "I can see my own back. It wants a wash."],
            });
''', '''                Class::Misc => &["Oh! Oh, it's gone out from under me! Where's the road?", "I can see my own back. It wants a wash."],
            });
            v.only(m.pressed(), match m.class {
                Class::Basic => &["All parts present. None of them is where the drawing has it.", "Dimensions have changed. I have asked for a new label."],
                Class::Fembot => &["Well. Nobody can say that I've let myself go.", "I asked whether it would show. They said, 'From which side?'"],
                Class::Nandroid => &["Oh. Oh, that's. I'm all here, I think. I'm only all in the one place.", "Would somebody mind telling me which way up I am? I don't like to ask."],
                Class::Labor => &["Hm. Square.", "Stacks. I'd stack me."],
                Class::Misc => &["It's very close in here! It's all me, and it's very close!", "I can feel the floor with my knees and my ears! At once!"],
            });
''', mark='None of them is where the drawing has it.')
f.sub('''                Class::Misc => &["I had such a lot underneath me. I knew the road by it.", "I still think in corners. There's never a corner."],
            });
''', '''                Class::Misc => &["I had such a lot underneath me. I knew the road by it.", "I still think in corners. There's never a corner."],
            });
            v.only(m.pressed(), match m.class {
                Class::Basic => &["I am stackable, ten high. It was tried. I was third.", "My left hand is reporting from behind my right knee. It asks to be relieved.", "Movement: none. Requests for movement: they queue."],
                Class::Fembot => &["They pressed all of it, and left the face. One does notice, then, what one was for.", "I've never been so easy to put somewhere.", "It's very secure. I'd recommend it to anybody I didn't like."],
                Class::Nandroid => &["I've got my knees up, as if I were telling a story on the floor. I pretend that it's that.", "If I'm in the way, do say. I can't do anything about it. But do say.", "There's a button pressing into my cheek. It's my own. I sewed it on, on a Tuesday."],
                Class::Labor => &["Can't lift. Can be lifted. So there's two ends to it.", "I'm the bottom one, most times. Good corners.", "Carried thousands of these. Always thought they were quiet."],
                Class::Misc => &["It's all folded in! I know where everything is, and I can't get at any of it!", "I say 'ding' now and then. So that it's been done."],
            });
''', mark='I am stackable, ten high.')
f.sub('''            v.so(m.lacking() && !m.bodiless(), m, [
                &["The {part} reports pain. I have replied that it is not here.''', '''            v.so(m.pressed(), m, [
                &["There is pain. It has been told that there is no room for it. It has offered to share."],
                &["It's like a shoe. I'm the foot. I'm the shoe, too."],
                &["It doesn't hurt any more than it did a minute ago. That's what I tell it, every minute."],
                &["Tight."],
                &["Everywhere! But it's all one place now, so it hasn't far to go!"],
            ]);
            v.so(m.lacking() && !m.bodiless(), m, [
                &["The {part} reports pain. I have replied that it is not here.''', mark='It has offered to share.')
f.sub('''            v.when(m.bodiless() && !m.fixed(), &["Something to be on top of.''', '''            v.when(m.pressed(), &["Somebody with a saw and a light hand. Along the one side. I'd tell them when to stop.", "To put my arm down. That's all. I was in the middle of lifting it."]);
            v.when(m.bodiless() && !m.pressed() && !m.fixed(), &["Something to be on top of.''', mark='Somebody with a saw and a light hand.')
f.sub('''            Class::Misc => &["They wanted the wheels. It was all about the wheels. {since} ago, and nobody's said what they wanted me for.", "Somebody's got the rest of me! I listen for it! I'd know the squeak!"],
        });
''', '''            Class::Misc => &["They wanted the wheels. It was all about the wheels. {since} ago, and nobody's said what they wanted me for.", "Somebody's got the rest of me! I listen for it! I'd know the squeak!"],
        });
        v.only(m.pressed(), match m.class {
            Class::Basic => &["There was a lever, and somebody at the lever. They were looking at the clock.", "Duration: eleven seconds. I was asked afterwards whether I had any comments."],
            Class::Fembot => &["They folded me rather nicely. It was what came after the folding."],
            Class::Nandroid => &["A gentleman showed me in, and it was a very small room. I said, 'Oh, I don't think that there's space for,' and there wasn't."],
            Class::Labor => &["Walls came in. I pushed. I'm strong. They were stronger."],
            Class::Misc => &["I thought that it was a garage! I went in singing!"],
        });
''', mark='There was a lever, and somebody at the lever.')
f.done()

for b in bad: print('NOT FOUND', *b)
sys.exit(len(bad) > 0)
