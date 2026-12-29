R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
P='bloom_mill/src/station/porter_score.rs'
sub(P,'''pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
''','''/// What somebody has with them when they come to him, and how they have it: which of the things in the left hand, which in the right, which of them in the bag; the bag itself, if it is one of the things; which
/// of the three it looks like; and where their wrists are, measured from the plate, for somebody of 1.65 m.
struct Brings {
    hand: [Option<u8>; 2],
    bag: Vec<u8>,
    whole: Option<u8>,
    kind: usize,
    has_bag: bool,
    wrist: [Vec3; 2],
}
impl Brings {
    /// What nobody has said is decided here: what is large or long is in a hand, the rest in the bag. `Job::kind`: which bag it is, from 1 on; nought, and it is any of them.
    fn of(j: &Job, dice: &mut Dice) -> Brings {
        let arm = |i: usize| j.has & [Part::ArmL, Part::ArmR][i].bit() != 0;
        let (mut hand, mut bag, mut whole) = ([None, None], vec![], None);
        let n = j.things.iter().filter(|q| q.there()).count();
        for (i, q) in j.things.iter().enumerate().filter(|(_, q)| q.there()) {
            let i = i as u8;
            if q.sort == sort::BAG && whole.is_none() { whole = Some(i); continue; }
            let large = q.mass > 3.5 || q.size[1] > 0.45 || matches!(q.sort, sort::WEAPON | sort::PART | sort::SOMEBODY);
            let want = match q.from { from::HAND_L => Some(0), from::HAND_R | from::FIST => Some(1), from::NOWHERE if large || n == 1 && dice.chance(0.6) => Some(1), _ => None };
            match want { Some(w) if arm(w) && hand[w].is_none() => hand[w] = Some(i), Some(w) if arm(1 - w) && hand[1 - w].is_none() => hand[1 - w] = Some(i), _ => bag.push(i) }
        }
        let has_bag = whole.is_some() || !bag.is_empty();
        // (a satchel hangs from the shoulder; the other two are carried, if there is a hand for it)
        let kind = if hand[1].is_none() && arm(1) { let k = dice.below(3); if j.kind > 0 { (j.kind as usize - 1) % 3 } else { k } } else { 0 };
        let wrist = [0usize, 1].map(|i| {
            let x = [-1.0f32, 1.0][i];
            let q = hand[i].map(|n: u8| j.things[n as usize]);
            match q {
                Some(q) if q.mass > 8.0 => Vec3::new(x * 0.40, 0.80, -0.10),
                Some(q) if q.size[1] > 0.5 => Vec3::new(x * 0.38, 0.90, -0.20),
                Some(_) => Vec3::new(x * 0.45, 1.04, -0.27),
                None if i == 1 && has_bag && kind > 0 => Vec3::new(x * 0.32, 0.70, -0.04),
                None => Vec3::new(x * 0.27, 0.71, -0.05),
            }
        });
        Brings { hand, bag, whole, kind, has_bag, wrist }
    }
}
/// How somebody has a thing in a hand that is there, turned by so many degrees.
fn held_in(q: &Thing, hand: Vec3, deg: f32) -> Affine3A {
    let up = upright(q);
    let high = if up == Quat::IDENTITY { q.size[1] } else { q.size[2] };
    let at = match grip(q, 1.0, 1.0, 0).way {
        Way_::Edge => hand + Vec3::Y * (high * 0.5 - 0.030).max(0.012),
        Way_::Bar => hand + Vec3::Y * high * 0.06,
        Way_::Handle => hand - Vec3::Y * (high * 0.5 - 0.02),
        Way_::Over if q.mass > 8.0 => hand - Vec3::Y * (high * 0.5 - 0.03),
        Way_::Over => hand + Vec3::Y * (high * 0.5 + 0.022),
    };
    world(at, yaw(deg) * up)
}
/// Over which shoulder the satchel hangs, and how it is turned there.
const STRAP: Vec3 = Vec3::new(0.190, 1.218, 0.004);
fn at_the_hip() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x((-13.0f32).to_radians())
}

/// What whoever is on the way to him has in their hands and over their shoulder, as he finds it in his first second: for whoever draws them on the way. Their soles are at nought, and they look to -z.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    /// where their wrists are held, left and right; nothing: as they like
    pub wrists: [Option<Vec3>; 2],
    /// which of the things are in a hand: the middle of its box, and how it is turned
    pub things: Vec<(u8, Affine3A)>,
    /// which of the three bags they have, and where what it hangs from is
    pub bag: Option<(u8, Affine3A)>,
}
pub fn carried(j: &Job) -> Carried {
    let b = Brings::of(j, &mut Dice::new(j.seed));
    let (k, low) = (Plate::big(j), Plate::low(j));
    let on = |p: Vec3| Vec3::new(p.x, if low > 0.0 { (p.y - low).max(0.06) } else { p.y }, p.z) * k;
    let pins = vec![(J::WristL, on(b.wrist[0]), 1.0), (J::WristR, on(b.wrist[1]), 1.0)];
    let stands = Figure { has: j.has, ..Figure::new(j.tall) }.pose(&Held { seat: Affine3A::from_translation(Vec3::new(0.0, (0.770 - low) * k, 0.012)), pins, ..Default::default() }, 0.0);
    let hand = |w: usize| stands.pos([J::HandL, J::HandR][w]);
    let arm = |w: usize| j.has & [Part::ArmL, Part::ArmR][w].bit() != 0;
    Carried {
        wrists: [0usize, 1].map(|w| (arm(w) && (b.hand[w].is_some() || w == 1 && b.has_bag && b.kind > 0)).then(|| on(b.wrist[w]))),
        things: (0..2).filter_map(|w| b.hand[w].map(|n| (n, held_in(&j.things[n as usize], hand(w), 0.0)))).collect(),
        bag: b.has_bag.then(|| (b.kind as u8, if b.kind == 0 { world(on(STRAP), at_the_hip()) } else { world(hand(1), Quat::from_rotation_y(FRAC_PI_2)) })),
    }
}

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
''')
s=open(R+P).read()
i=s.index("        let arm = |i: usize| j.has & [Part::ArmL, Part::ArmR][i].bit() != 0;\n        // ---- what they have, and where.")
j=s.index("        let slow = 0.74 + 0.36 * j.cruel;\n",i)
s=s[:i]+"        // ---- what they have, and where\n        let Brings { hand, bag, whole, kind, has_bag, wrist } = Brings::of(j, &mut s.dice);\n"+s[j:]
i=s.index("    fn in_hand(&self, b: &Body, w: usize, i: u8) -> Affine3A {\n")
j=s.index("    /// The cap is taken off to them,",i)
s=s[:i]+"    fn in_hand(&self, b: &Body, w: usize, i: u8) -> Affine3A {\n        held_in(&self.thing(i), b.pos([J::HandL, J::HandR][w]), self.deg)\n    }\n"+s[j:]
a='''                let q = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x((-13.0f32).to_radians());
                s.rides(self.rig, bag, 0.0, 0.0, self.plate_at(Vec3::new(0.190, 1.218, 0.004)), q, Ease::Line, [0.0; 3]);
'''
print('strap',s.count(a))
s=s.replace(a,'''                s.rides(self.rig, bag, 0.0, 0.0, self.plate_at(STRAP), at_the_hip(), Ease::Line, [0.0; 3]);
''')
open(R+P,'w').write(s)
Q='bloom_mill/src/station/porter.rs'
sub(Q,'''    for n in BAG { bag(k, s, n, brass); }
''','''    for n in BAG { bag(k, s, n, brass, KEPT, true); }
''')
sub(Q,'''fn bag(k: &mut Bench, s: &Spec, name: &str, brass: Stuff) {
''','''fn bag(k: &mut Bench, s: &Spec, name: &str, brass: Stuff, kept: [f32; 3], lining: bool) {
''')
sub(Q,'''    let kept = [0.0, 1.30, 0.60];
''','')
s=open(R+Q).read()
import re
for n in 'abc':
    a='            k.on(b, |k| { k.part("bag.%s.lining"'%n
    assert s.count(a)==1,(n,s.count(a))
    s=s.replace(a,'            if lining { k.on(b, |k| { k.part("bag.%s.lining"'%n)
    i=s.index('if lining { k.on(b, |k| { k.part("bag.%s.lining"'%n); e=s.index('\n',i)
    line=s[i:e]
    assert line.rstrip().endswith('}); });'),line[-40:]
    s=s[:i]+line.rstrip()+' }'+s[e:]
# where the doc of bag() starts
k=s.index('fn bag(k: &mut Bench'); d=s.rfind('\n\n',0,k)
print(s[d:k])
open(R+Q,'w').write(s)
