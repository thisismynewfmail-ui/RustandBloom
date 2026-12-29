R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
p=R+'bloom_godot/src/works.rs'; s=open(p).read()
a='''    /// It is going to lie about soon ([`Moment::lies`]), and is to be ready by then.
'''
assert a in s
s=s.replace(a,'''    /// Where it lay in the last picture, whoever had it then.
    pub fn lay(&self, h: &Here, p: &Piece) -> Option<Affine3A> {
        self.goods.lay(h.key(p.tok))
    }
'''+a,1)
open(p,'w').write(s)
p=R+'bloom_godot/src/works_goods.rs'; s=open(p).read()
a='''    /// It is not there any more, from now on: it is on somebody, or gone.
'''
assert a in s
s=s.replace(a,'''    /// Where it was drawn last, if it has a node.
    pub fn lay(&self, key: u64) -> Option<Affine3A> {
        self.all.get(&key).map(|g| g.at)
    }
'''+a,1)
open(p,'w').write(s)
p=R+'bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub('''    asks: Option<(Affine3A, f32)>,
}
impl Rider {''','''    asks: Option<(Affine3A, f32)>,
    /// a machine has let go of it over the middle of a belt, and in the books it lies at the beginning: where it lies, so many metres along the belt that is, and how far it is on its way down to it (0 .. 1)
    mouth: Option<(Affine3A, f32, f32)>,
}
impl Rider {''')
sub("raw: None, drawn: None, asks: None,\n","raw: None, drawn: None, asks: None, mouth: None,\n")
sub('''        if is_a_limb(p) { self.hand.is_asked(r, at); }
''','''        if is_a_limb(p) {
            // (some machines have two mouths over one belt: whatever comes out of the farther one waits there until its place on the belt comes by)
            if r.raw.is_none() && how == Mount::Bed {
                if let Some(q) = m.lay(h, p).map(|q| h.room.inverse() * q) {
                    let (over, far) = w.track.near(q.translation.into());
                    if far < 1.8 && over > s + 1.2 { r.mouth = Some((q, over, 0.0)); }
                }
            }
            self.hand.is_asked(r, at);
        }
''')
sub('''                let at = self.by_the_hand(h, m, p, r, h.room.inverse() * bed * own, size.y);
                m.lies(h, p, h.key(3) | WAY, h.room * at);
''','''                let to = h.room.inverse() * bed * own;
                let at = match r.mouth {
                    Some((q, over, _)) if r.s < over => { r.drawn = Some(q); q }
                    Some((q, over, t)) => {
                        let t = t + dt / 0.45;
                        r.mouth = (t < 1.0).then_some((q, over, t));
                        let k = t.min(1.0);
                        let at = part_way(&q, &to, k * k * (3.0 - 2.0 * k));
                        r.drawn = Some(at);
                        at
                    }
                    None => self.by_the_hand(h, m, p, r, to, size.y),
                };
                m.lies(h, p, h.key(3) | WAY, h.room * at);
''')
sub("use bloom_mill::rig::{Frame, Pose, Rig};\n","use bloom_mill::rig::{Frame, Pose, Rig};\nuse bloom_mill::shown::between as part_way;\n")
open(p,'w').write(s)
