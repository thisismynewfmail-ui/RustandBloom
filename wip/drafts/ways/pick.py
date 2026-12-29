R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
p=R+'bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1, a[:80]
    s=s.replace(a,b,n)

sub('''use bloom_mill::station::{cup, hanger, Now, Spec};''','''use bloom_mill::station::{cup, hanger, picker, Now, Spec};''')

# ---- the rider
sub('''    /// it has a node of its own on the way
    laid: bool,
}
impl Rider {''','''    /// it has a node of its own on the way
    laid: bool,
    /// a limb that is nobody's: where it ought to have been in the last picture, and where it was drawn; and it waits for the hand over the pegs: where, and for how long
    raw: Option<Vec3>,
    drawn: Option<Affine3A>,
    asks: Option<(Affine3A, f32)>,
}
impl Rider {''')
sub("fall: None, pile: None, laid: false,\n","fall: None, pile: None, laid: false, raw: None, drawn: None, asks: None,\n")

# ---- the hand itself
sub('''/// The ways of one house.
#[derive(Default)]
pub struct Ways {''','''/// What sees to the pegs (`bloom_mill::station::picker`), as far as it is to be seen: what goes from a peg to a belt, or from the washing line to a peg, does not go there by itself. It is somewhere else in the books
/// from one moment to the next; here it stays where it is until the hand has come for it, and is brought.
#[derive(Default)]
struct Picker {
    /// the middle of the floor of its bay, and how far there are pegs, in the house's room
    bay: Option<(Vec3, Vec3, Vec3)>,
    palm: Vec3,
    open: f32,
    /// under which docket it has something, how far it has got with that (0 .. 1), how many seconds it takes, and in which picture it was last heard of
    has: Option<(Tok, f32, f32, u32)>,
    /// who waits for it: where it would have to take hold, and how far it is from there to where that goes
    waits: Vec<(Tok, Vec3, f32)>,
    /// what it feels after when there is nothing to do, and until when
    after: Vec3,
    until: f32,
    up: bool,
    seen: f32,
    tick: u32,
    lit: usize,
    pose: Option<Pose>,
    frame: Frame,
}
impl Picker {
    /// Whatever is nearer than that goes there by itself: it slips.
    const SLIPS: f32 = 0.8;
    fn in_reach(&self, q: Vec3) -> bool {
        self.bay.is_some_and(|(_, lo, hi)| q.cmpgt(lo).all() && q.cmplt(hi).all())
    }
    /// A limb is to be there now. If that is somewhere else than it was in the last picture it stays where it is, and waits.
    fn is_asked(&self, r: &mut Rider, to: Vec3) {
        let Some(was) = r.raw.replace(to) else { return };
        if was.distance(to) < Picker::SLIPS || !r.shown || r.dist > 22.0 || r.asks.is_some() || !self.in_reach(was) || !self.in_reach(to) { return; }
        let Some(at) = r.drawn else { return };
        (r.asks, r.soft, r.fall) = (Some((at, 0.0)), Soft::default(), None);
    }
}

/// The ways of one house.
#[derive(Default)]
pub struct Ways {''')
sub('''    many: Many,
    rooms: FxHashMap<St, works_many::Place>,
}
''','''    many: Many,
    rooms: FxHashMap<St, works_many::Place>,
    hand: Picker,
}
''')
# before()
sub('''        self.goers.clear();
        self.swells.clear();
''','''        self.goers.clear();
        self.swells.clear();
        if self.hand.bay.is_none() {
            if let Some(st) = h.plan.machines.iter().position(|q| q.id == "pegs") {
                let q = self.room_of(h, st as St);
                let floor = h.plan.machines[st].floor as f32 + 1.0;
                let mid = ((q.lo + q.hi) * 0.5).with_y(floor);
                (self.hand.bay, self.hand.palm) = (Some((mid, q.lo - Vec3::new(1.0, 0.4, 1.0), q.hi + Vec3::new(1.0, 1.4, 1.0))), mid + Vec3::Y * 2.9);
            }
        }
''')
sub('''            self.keeps(h, m, *st, *n, p, r);
        }
''','''            self.keeps(h, m, *st, *n, p, r);
        }
        self.hand_goes(h, m);
''')
# goes()
sub('''        let was = r.at;
        (r.goes, r.fall) = (true, None);
''','''        if is_a_limb(p) { self.hand.is_asked(r, at); }
        let was = r.at;
        (r.goes, r.fall) = (true, None);
''')
# carries()
sub('''        if !r.shown { if std::mem::take(&mut r.laid) { m.gone(h, p); } return; }
        r.laid = true;
''','''        if !r.shown { r.drawn = None; if std::mem::take(&mut r.laid) { m.gone(h, p); } return; }
        r.laid = true;
''')
sub('''                m.lies(h, p, h.key(3) | WAY, bed * own);
            }
''','''                let at = self.by_the_hand(h, m, p, r, h.room.inverse() * bed * own, size.y);
                m.lies(h, p, h.key(3) | WAY, h.room * at);
            }
''')
# keeps()
sub('''        let (at, down) = r.drops(m.dt, &at);
''','''        // (on a peg nothing falls: it is hung there)
        let limb = c.id == "pegs" && is_a_limb(p);
        if limb { self.hand.is_asked(r, at.translation.into()); r.goes = false; }
        let (at, down) = r.drops(m.dt, &at);
''')
sub('''        let far = r.dist > if self.many.has(key) { works_many::NEAR } else { works_many::FAR };
''','''        let far = r.asks.is_none() && r.dist > if self.many.has(key) { works_many::NEAR } else { works_many::FAR };
''')
sub('''            if r.held.take().is_some() { m.gone(h, p); }
            return;
        }
        if !r.shown || (r.tick % 8 != 0 && r.held.is_some() && r.fall.is_none()) { return; }
        m.lies(h, p, h.key(5) | WAY, world * own);
''','''            if r.held.take().is_some() { m.gone(h, p); }
            r.drawn = None;
            return;
        }
        if !r.shown || (r.tick % 8 != 0 && r.held.is_some() && r.fall.is_none() && r.asks.is_none()) { return; }
        let to = if limb { h.room * self.by_the_hand(h, m, p, r, at * own, size.y) } else { world * own };
        m.lies(h, p, h.key(5) | WAY, to);
''')
# the methods
sub('''    // ------------------------------------------------------------- one of many (`works_many.rs`)
''','''    // ------------------------------------------------------------- the hand over the pegs

    /// A limb is to be there, in the house's room, and is `long` metres long. Is it in the hand over the pegs, or does it wait for that? Then that is where it is.
    fn by_the_hand(&mut self, h: &Here, m: &mut Moment, p: &Piece, r: &mut Rider, to: Affine3A, long: f32) -> Affine3A {
        let Some((from, since)) = r.asks else { r.drawn = Some(to); return to };
        // (it is taken by the end that is uppermost, and hung up by the one that will be; in between the fingers slide along it)
        let end = |a: &Affine3A| Vec3::NEG_Y * if a.transform_vector3(Vec3::NEG_Y).y > 0.25 { (long - 0.08).max(0.0) } else { 0.0 };
        let palm = |a: &Affine3A| a.transform_point3(end(a)) + Vec3::Y * picker::GRIP;
        let (a, z) = (palm(&from), palm(&to));
        let b = &mut self.hand;
        let out = match b.has.as_mut().filter(|q| q.0 == p.tok) {
            Some(q) => {
                q.3 = self.beat;
                let t = q.1;
                let s = |lo: f32, hi: f32| { let x = ((t - lo) / (hi - lo)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
                let up = (0.28 + 0.07 * a.distance(z)) * (s(0.0, 1.0) * std::f32::consts::PI).sin();
                let (over, down) = (s(0.12, 0.86), s(0.05, 0.95));
                b.palm = Vec3::new(a.x + (z.x - a.x) * over, a.y + (z.y - a.y) * down + up, a.z + (z.z - a.z) * over);
                let turn = Quat::from_mat3a(&from.matrix3).normalize().slerp(Quat::from_mat3a(&to.matrix3).normalize(), s(0.18, 0.88));
                let by = end(&from).lerp(end(&to), s(0.30, 0.72));
                let at = Affine3A::from_rotation_translation(turn, b.palm - Vec3::Y * picker::GRIP) * Affine3A::from_translation(-by);
                if t >= 1.0 {
                    (b.has, r.asks, r.soft) = (None, None, Soft::default());
                    if r.dist < 16.0 { m.heard.push(("arm.mill.clip", h.room.transform_point3(z), 0.35, 1.0)); }
                    to
                } else { at }
            }
            // (it has more to do than it can do: then it is there, as it always was)
            None if since > 7.0 => { r.asks = None; to }
            None => {
                r.asks = Some((from, since + m.dt));
                b.waits.push((p.tok, a, a.distance(z)));
                from
            }
        };
        r.drawn = Some(out);
        out
    }
    /// It goes to whatever waits for it, and takes hold; it brings what it has; and when there is nothing to do it feels after whoever is down there, and does not quite reach them.
    fn hand_goes(&mut self, h: &Here, m: &mut Moment) {
        let (b, dt, beat) = (&mut self.hand, m.dt.min(0.1), self.beat);
        let Some((mid, lo, hi)) = b.bay else { return };
        // ---- is anything of it to be seen?
        b.tick = b.tick.wrapping_add(1);
        b.seen += dt;
        if b.tick % 6 == 0 {
            let (a, z) = (h.room.transform_point3(mid + Vec3::Y * 2.4), h.room.transform_point3(b.palm));
            if a.distance(m.eye) < 32.0 && (a.distance(m.eye) < 6.0 || m.shows(a) || m.shows(z)) { b.seen = 0.0; }
        }
        let shown = b.seen < 1.0;
        let key = WAY | h.no << 32 | 0x7000_0001;
        if !shown {
            (b.has, b.open) = (None, 0.5);
            b.waits.clear();
            if b.up { if let Some(n) = m.floor.node(key) { if n.is_visible() { n.set_visible(false); } } }
            return;
        }
        // ---- what is there to do?
        let mut waits = std::mem::take(&mut b.waits);
        waits.sort_by(|x, y| x.1.distance(b.palm).total_cmp(&y.1.distance(b.palm)));
        if let Some(q) = &mut b.has { if q.3 == beat { q.1 += dt / q.2; } else { b.has = None; } }
        let you = h.room.inverse().transform_point3(m.eye);
        let mut open = 0.0;
        let mut idle = 0.0;
        if b.has.is_none() {
            let (want, fast) = if let Some((tok, at, far)) = waits.first() {
                open = 0.45;
                if b.palm.distance(*at) < 0.05 {
                    // (a moment for the fingers to shut)
                    let secs = 0.9 + far / 1.4;
                    b.has = Some((*tok, -0.25 / secs, secs, beat));
                    m.heard.push(("arm.mill.clamp", h.room.transform_point3(*at), 0.30, 1.15));
                }
                (*at, 2.8)
            } else if you.cmpgt(lo).all() && you.cmplt(hi).all() {
                // (over whoever is there, a hand's breadth higher than they can jump; and a good deal slower than they walk)
                (open, idle) = (0.75 + 0.25 * stir(m.clock * 0.5, 77), 1.0);
                (Vec3::new(you.x, (you.y + 1.05).clamp(mid.y + 2.35, mid.y + 3.4), you.z), 0.7)
            } else {
                (open, idle) = (0.45 + 0.35 * stir(m.clock * 0.3, 78), 1.0);
                if m.clock > b.until || b.until > m.clock + 30.0 {
                    let mut d = Dice::new(h.no ^ (m.clock * 9.0) as u64);
                    b.until = m.clock + d.range(4.0, 11.0);
                    b.after = mid + Vec3::new(d.range(-0.4, 0.4) * (hi.x - lo.x - 2.0), d.range(2.2, 3.3), d.range(-0.4, 0.4) * (hi.z - lo.z - 2.0));
                }
                (b.after, 0.9)
            };
            // (it goes over everything, and comes down on it)
            let aside = (want - b.palm).with_y(0.0).length();
            let d = want + Vec3::Y * (aside - 0.1).clamp(0.0, 1.0) * 0.5 - b.palm;
            let l = d.length();
            if l > 1e-4 { b.palm += d / l * (l * 7.0).min(fast).min(l / dt.max(1e-3)) * dt; }
        } else if b.has.is_some_and(|q| q.1 > 0.96) { open = 0.5; }
        b.open += (open - b.open) * (1.0 - (-dt * 10.0).exp());
        // ---- and that is what it looks like
        let kind = Kind { make: "picker", variant: 0, house: h.house, long: 100 };
        let (a, z) = (lo - mid, (hi - mid).with_y(picker::CEILING + 0.2));
        if !m.floor.put_in(key, kind, h.room * Affine3A::from_translation(mid), Some((a.with_y(0.0), z)), m.on, false) { return; }
        b.up = true;
        if let Some(n) = m.floor.node(key) { if !n.is_visible() { n.set_visible(true); } }
        let Some(rig) = m.floor.rig(key) else { return };
        let pose = b.pose.get_or_insert_with(|| rig.still());
        rig.still_into(pose);
        picker::reaches(&rig, pose, &picker::Reach { palm: b.palm - mid, yaw: 50.0 * stir(m.clock * 0.09, 79), open: b.open, clock: m.clock, idle });
        rig.solve_into(pose, &[], &mut b.frame);
        m.floor.pose(key, pose, &b.frame);
        let q = &mut Reader::new(m.store);
        let n = m.floor.light_some(key, b.lit, 8, &mut |p| round_it(q, p));
        b.lit = if b.lit + 8 >= n { 0 } else { b.lit + 8 };
    }

    // ------------------------------------------------------------- one of many (`works_many.rs`)
''')
# helper
sub('''/// A rail is never quite even: how that shakes whoever goes along it.
''','''/// An arm or a leg, and nobody's: what a hand can take hold of.
fn is_a_limb(p: &Piece) -> bool {
    matches!(&p.is, Seen::Part(l) if l.pressed.is_none() && l.seat() != Seat::Torso)
}
/// A rail is never quite even: how that shakes whoever goes along it.
''')
open(p,'w').write(s)
