import re
R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
p=R+'bloom_godot/src/works_ways.rs'; s=open(p).read()
s=s.replace("use crate::works_many::{self, as_drawn, Look, Many};","use crate::works_many::{self, as_drawn, as_hung, Look, Many};",1)
# places
s=s.replace("works_many::Place { no: 1000 + st as u32, lo: lo - 1.2, hi: hi + 1.2 }","works_many::Place { no: 1000 + st as u32, lo: lo - 1.2, hi: hi + 1.2, mid: 0.12 }",1)
s=s.replace("let of = works_many::Place { no: yard.of[r.tr as usize] as u32, lo: q.lo, hi: q.hi };","let of = works_many::Place { no: yard.of[r.tr as usize] as u32, lo: q.lo, hi: q.hi, mid: 0.12 };",1)
# hung far off
a='''        let up = (tall / 1.65 - 1.0) * 0.26;
        let every = r.every();
        if !r.shown {
'''
assert a in s
s=s.replace(a,'''        let up = (tall / 1.65 - 1.0) * 0.26;
        let every = r.every();
        // (across the shaft one sees that somebody hangs there, and whose colours they have; and when the frame swings, they swing)
        if r.shown && self.is_far_across(h, m, p, who, r) {
            if r.tick % every == 0 { let owed = std::mem::take(&mut r.owed); r.swing.step(owed, r.at.translation.into(), yaw_of(r.at.transform_vector3(Vec3::NEG_Z)), 1.35, 0.38, rough(r)); }
            self.lets_go(m.floor, r);
            r.held = None;
            return;
        }
        if !r.shown {
''',1)
a='''            // (what is long swings slowly; and a rail is never quite even)
            let rough = if r.speed.abs() > 0.02 { [stir(r.gone * 1.9, r.seed) * 0.5, stir(r.gone * 2.3, r.seed ^ 3) * 0.7] } else { [0.0; 2] };
            r.swing.step(owed, r.at.translation.into(), yaw, 1.35, 0.38, rough);
'''
assert a in s
s=s.replace(a,'''            // (what is long swings slowly)
            r.swing.step(owed, r.at.translation.into(), yaw, 1.35, 0.38, rough(r));
''',1)
a='''    // ------------------------------------------------------------- for the hand (`works_hand.rs`)
'''
assert a in s
s=s.replace(a,'''    /// The same for whoever hangs in a frame, and for a frame with nobody in it: from the other side of the shaft they are one of a dozen.
    fn is_far_across(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &Rider) -> bool {
        if who.is_some_and(|id| m.cast.is_taken(id)) || who.is_none() && !matches!(p.is, Seen::Empty) { return false; }
        let key = match who { Some(id) => match m.cast.looks(id) { Some(k) => mix(k ^ (id as u64) << 32 ^ 0xF4A3), None => return false }, None => mix(p.tok as u64 ^ 0xE3B7_0000_0000) };
        if r.dist < if self.many.has(key) { works_many::HUNG_NEAR } else { works_many::HUNG_FAR } { return false; }
        let Some(yard) = self.yard.as_ref() else { return false };
        let no = yard.of[r.tr as usize];
        let Some(q) = self.parts.get(no as usize).and_then(|p| p.as_ref()) else { return false };
        let of = works_many::Place { no: 2000 + no as u32, lo: q.lo - Vec3::Y * 2.4, hi: q.hi, mid: -MIDDLE };
        let (at, room) = (r.at * Affine3A::from_quat(leans(&r.swing)), h.room * r.at);
        let world = h.room * at;
        // (they are taken as they hang there just now: as long as nobody has worked that out there is nothing to be taken)
        let rig = r.stand.filter(|_| r.held.is_some()).and_then(|k| m.floor.rig(k));
        let cast = &*m.cast;
        if !self.many.far(key, of, || as_hung(cast, who, &world, rig?, &r.frame.bones, &room), &at, m.floor) { return false; }
        if let Some(id) = who { m.cast.many.insert(id, world); }
        true
    }

'''+a,1)
a='''fn leans(s: &Swing) -> Quat {'''
assert a in s
s=s.replace(a,'''/// A rail is never quite even: how that shakes whoever goes along it.
fn rough(r: &Rider) -> [f32; 2] {
    if r.speed.abs() > 0.02 { [stir(r.gone * 1.9, r.seed) * 0.5, stir(r.gone * 2.3, r.seed ^ 3) * 0.7] } else { [0.0; 2] }
}
'''+a,1)
# ghosts
a='''        if !r.shown { return; }
        // ---- or something
        match &p.is {
'''
assert a in s
s=s.replace(a,'''        // ---- or something. (What has gone out of sight does not lie where it was seen last)
        if !r.shown { if std::mem::take(&mut r.laid) { m.gone(h, p); } return; }
        r.laid = true;
        match &p.is {
''',1)
s=s.replace('''    pile: Option<u64>,
}
impl Rider {''','''    pile: Option<u64>,
    /// it has a node of its own on the way
    laid: bool,
}
impl Rider {''',1)
s=s.replace("goes: false, fall: None, pile: None,\n","goes: false, fall: None, pile: None, laid: false,\n",1)
# due
s=s.replace('''    goers: Vec<Goer>,
    /// where somebody is at work''','''    goers: Vec<Goer>,
    /// is it the turn of each of the models in this picture? (What is on another floor is said anew in every other one, or every third)
    due: Vec<bool>,
    /// where somebody is at work''',1)
a='''        self.many.begins();
'''
assert a in s
s=s.replace(a,a+'''        let own = h.room.inverse().transform_point3(m.eye);
        let beat = self.beat as usize;
        self.due = self.parts.iter().zip(&self.stood).enumerate().map(|(i, (p, q))| p.as_ref().filter(|_| q.shown).is_some_and(|p| {
            let far = (p.lo - own).max(own - p.hi).max(Vec3::ZERO).length();
            let every = if far < 6.0 || q.used.is_empty() { 1 } else if far < 14.0 { 2 } else { 3 };
            (beat + i) % every == 0
        })).collect();
''',1)
a='''        self.goers.push(Goer { part: y.of[tr as usize], what, at, lean, full, glow, heat, which });
'''
assert a in s
s=s.replace(a,'''        if self.due.get(y.of[tr as usize] as usize) != Some(&true) { return; }
'''+a,1)
a='''            if !self.stood.get(y.of[t] as usize).is_some_and(|q| q.shown) || *c == Carrier::Plate { continue; }
'''
assert a in s
s=s.replace(a,'''            if self.due.get(y.of[t] as usize) != Some(&true) || *c == Carrier::Plate { continue; }
''',1)
a='''            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            if !q.shown { continue; }
            let key = key_of(h, i);
            for r in &p.rows.runs {
'''
assert a in s
s=s.replace(a,'''            let (Some(p), q) = (p, &mut self.stood[i]) else { continue };
            if self.due.get(i) != Some(&true) || !q.up { continue; }
            let key = key_of(h, i);
            for r in &p.rows.runs {
''',1)
# parts slice in the pools
a='''            // ---- and whatever goes along
            for (k, o) in p.pools.iter().enumerate() {
'''
assert a in s
s=s.replace(a,'''            // ---- and whatever goes along
            let Some(mut on) = m.floor.parts(key) else { continue };
            for (k, o) in p.pools.iter().enumerate() {
''',1)
i=s.index("            let Some(mut on) = m.floor.parts(key) else { continue };"); j=s.index("    /// What one hears of them: the nearest few")
blk=s[i:j]
blk=blk.replace("m.floor.part(key, ","on.part(")
s=s[:i]+blk+s[j:]
open(p,'w').write(s)
print(blk.count("on.part("))

p=R+'bloom_godot/src/mill.rs'; s=open(p).read()
a='''    /// How far whatever runs on some of its parts has run (`bloom_mill::rig::RUNS`), metres: along their own -z.
'''
assert a in s
s=s.replace(a,'''    /// The parts of one of them, for whoever has something to say of hundreds in one picture.
    pub fn parts(&mut self, key: u64) -> Option<Parts<'_>> {
        let first = self.starts(key, 0)?;
        let n = self.stands.get(&key)?.model.rig.bones.len();
        Some(Parts { numbers: self.numbers.get_mut(first * 4..(first + n * 4) * 4)?, stale: &mut self.stale, first })
    }
'''+a,1)
s=s.rstrip()+'''
/// All the parts of one that stands there ([`Floor::parts`]).
pub struct Parts<'a> {
    numbers: &'a mut [f32],
    stale: &'a mut [bool],
    first: usize,
}
impl Parts<'_> {
    /// The same as [`Floor::part`].
    pub fn part(&mut self, bone: usize, b: &Affine3A, heat: f32, glow: f32) {
        let Some(q) = self.numbers.get_mut(bone * 16..bone * 16 + 14) else { return };
        let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
        let new = [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, heat, glow];
        if q[..] == new { return; }
        q.copy_from_slice(&new);
        let i = self.first + bone * 4;
        for p in [i / PAGE, (i + 3) / PAGE] { if let Some(s) = self.stale.get_mut(p) { *s = true; } }
    }
}
'''
open(p,'w').write(s)

p=R+'bloom_mill/src/ride.rs'; s=open(p).read()
s=s.replace('''    off: Vec3,
    turn: Quat,
    left: f32,
    was: Option<Affine3A>,
}
impl Default for Soft {
    fn default() -> Soft {
        Soft { off: Vec3::ZERO, turn: Quat::IDENTITY, left: 0.0, was: None }
    }
}''','''    off: Vec3,
    turn: Quat,
    left: f32,
    /// so long it takes this time
    long: f32,
    was: Option<Affine3A>,
}
impl Default for Soft {
    fn default() -> Soft {
        Soft { off: Vec3::ZERO, turn: Quat::IDENTITY, left: 0.0, long: Soft::SECS, was: None }
    }
}''',1)
s=s.replace('''    /// So long it takes, seconds.
    pub const SECS: f32 = 0.35;
    /// What is further off than that has not gone there: it is simply there.
    pub const FAR: f32 = 2.2;
''','''    /// So long it takes, seconds; and longer when it is more than a step: so many seconds to the metre.
    pub const SECS: f32 = 0.35;
    pub const EACH: f32 = 0.30;
    /// What is further off than that has not gone there: it is simply there.
    pub const FAR: f32 = 6.0;
''',1)
s=s.replace('''                self.left = 1.0;
            }
        }
        self.left = (self.left - dt / Soft::SECS).max(0.0);
''','''                self.left = 1.0;
                self.long = Soft::SECS.max(self.off.length() * Soft::EACH);
            }
        }
        self.left = (self.left - dt / self.long).max(0.0);
''',1)
open(p,'w').write(s)
