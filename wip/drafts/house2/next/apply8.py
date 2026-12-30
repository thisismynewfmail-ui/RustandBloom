# eighth piece: what is left of the old yards in our own code goes (the climbing belt and the press at the end of it, and what hung on them)
import sys,re
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
R=C+'rust/crates/bloom_core/src/'
def cut(s, a, b, new=''):
    i=s.index(a); j=s.index(b, i+len(a)); return s[:i]+new+s[j:]
def one(s, a, b):
    assert s.count(a)==1, (s.count(a), a[:80]); return s.replace(a,b)
s=open(R+'life/scrap.rs').read()
s=one(s,"//! Belts and presses, wherever there still are any, are what they look like (`Stage::belts`). Whatever lies on the one is carried to the other, whoever put it there.\n","//! A belt is what it looks like, wherever there is one (`Stage::belts`): whatever lies on it is carried along, whoever put it there.\n")
s=one(s,"    // ------------------------------------------------------------- the belt\n\n","    // ------------------------------------------------------------- what is not worth a place\n\n")
s=one(s,"        self.seen_from_the_shelves(l, 0, 0);\n    }\n","        self.heard_on_the_shelves(l);\n    }\n")
s=cut(s,"    /// That was somebody. `by`: whoever put them there","    /// Somebody has had one of them taken to pieces.",'''    /// Whoever is on the shelves hears it go through the house. One gets used to the sound of it.
    fn heard_on_the_shelves(&mut self, l: Place) {
        for i in self.on_the_shelves(l) {
            if !self.p(i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0) {
                continue;
            }
            let q = &mut self.people[i as usize];
            let k = 0.05 * (0.4 + q.nature().temper.neuro);
            let h = Mood { fear: k, sadness: 0.3 * k, ..Mood::default() };
            for n in Mood::NAMES {
                q.mood.add(n, h.get(n) * 0.6);
            }
            q.need.safety = (q.need.safety - 0.3 * k).max(0.0);
            if let Some(d) = q.droid.as_deref_mut() {
                d.dread = (d.dread + 0.004).min(1.0);
            }
            if self.live.contains(&i) {
                self.works.stirred.push((i, h));
            }
        }
    }
''')
s=cut(s,"/// How fast the belts go, metres a second","/// What lies on a belt lies between two of its bars",'''/// How fast a belt goes, metres a second: the bars on it and whatever lies between those.
const SPEED: f32 = 12.0 / 32.0 / 2.0;
/// How high the top of it is over what it stands on, and how far it goes to either side of its middle.
const TOP: f32 = 0.68;
const REACH: f32 = 1.50;

/// Does something that has the lowest of it at that place, seen from a belt that lies along x, lie on it?
fn on_belt(at: Vec3) -> bool {
    at.x.abs() < REACH + 0.03 && at.z.abs() < 0.46 && (TOP - 0.10..TOP + 0.12).contains(&at.y)
}
''')
s=cut(s,"/// And has it fallen into the mouth of the press","/// Is it going?\n")
s=cut(s,"/// What there is of a belt, or of the press, for something to lie on","    let (turn, at) = (Quat::from_rotation_y(q.yaw), Vec3::from(q.pos));\n",'''/// What there is of a belt for something to lie on and to knock against: boxes, in the world. It has a bed, and two cheeks that keep things on it.
pub(super) fn bed_of(q: &Prop) -> Option<Vec<[f32; 6]>> {
    if q.kind != p::CONVEYOR { return None; }
    let mut v: Vec<[f32; 6]> = vec![[-REACH, TOP - 0.14, -0.40, REACH, TOP, 0.40]];
    v.extend([-0.40, 0.34].map(|z| [-REACH, TOP, z, REACH, TOP + 0.12, z + 0.06]));
''')
s=cut(s,"    /// The belts, and the press at the end of them.","    /// Somebody goes through a heap of arms and legs with their own hands.",'''    /// The belts: whatever lies on one goes where it goes, whoever put it there and whatever it is, and falls off at the end of it.
    pub(super) fn belts(&mut self, dt: f32) {
        self.belt_t -= dt;
        if self.belt_t <= 0.0 {
            self.belt_t = 1.5;
            self.moving = self.about(self.you.pos, 52.0, 26.0, |q| q.kind == p::CONVEYOR);
        }
        if self.moving.is_empty() {
            return;
        }
        let moving = std::mem::take(&mut self.moving);
        let run = |q: &Prop| Quat::from_rotation_y(q.yaw) * Vec3::X;
        let from = |q: &Prop, at: Vec3| Quat::from_rotation_y(-q.yaw) * (at - Vec3::from(q.pos));
        // (what it does to anything that lies on it: along; or over the end, for the last roller turns a good deal faster than the rest)
        let goes = |q: &Prop, at: Vec3| {
            let x = from(q, at);
            on_belt(x).then(|| if x.x + SPEED * dt > REACH { (run(q) * (SPEED * dt + 0.06) + Vec3::Y * 0.03, Some(run(q) * 0.7)) } else { (run(q) * SPEED * dt, None) })
        };
        // ---- what is only a thing
        for t in &mut self.things {
            let part = t.stack.lump.is_some();
            for q in moving.iter().filter(|q| goes_round(q)) {
                let x = from(q, t.pos);
                if !part && x.x.abs() < REACH - 0.08 && x.z.abs() < 0.42 && (TOP - 0.45..TOP + 0.12).contains(&x.y) {
                    // (a handful of something has no corners to lie on, and falls through a table: it is caught as it goes by)
                    (t.pos.y, t.vel, t.rest) = (q.pos[1] + TOP, Vec3::ZERO, true);
                }
                let Some((by, over)) = goes(q, t.pos) else { continue };
                t.pos += by;
                if let Some(v) = over {
                    (t.vel, t.rest, t.still) = (v, false, 0.0);
                } else if !t.rest && part && t.turn.is_some() && settles(&mut t.vel, &mut t.spin, dt) {
                    (t.rest, t.still) = (true, 0.0);
                }
                break;
            }
        }
        // ---- and whoever has nothing to get off it with
        let lying: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| a.put && !a.anchored && a.go == Go::Not).map(|a| (a.id, a.pos)).collect();
        for (id, pos) in lying {
            let Some((by, over)) = moving.iter().filter(|q| goes_round(q)).find_map(|q| goes(q, pos)) else { continue };
            if let Some(a) = self.get_mut(id) {
                a.taken_along(by);
                if let Some(v) = over { a.vel = v; }
                // it can see where it is going
                a.feel("fear", 0.5 * dt);
            }
        }
        self.moving = moving;
    }

''')
s=cut(s,"/// Over the end of a belt: down, or, where there is a press, into it.","const _: () = assert!(GIVES < MOST")
# ---- the tests
s=cut(s,"    /// A belt that goes up, and the press at the end of it, turned so many quarters.\n","    /// Somebody new, in the town of that yard")
s=cut(s,"    /// The shelves face that way. When somebody goes up the belt","    /// Whichever way the belt lies, and whatever shape the head is",'''    /// Something goes through the machines that nobody wanted: whoever is on the shelves hears it, and has heard it before.
    #[test]
    fn those_on_the_shelves_hear_it() {
        let (mut s, _, y) = both();
        let v: Vec<Id> = (0..2).map(|_| {
            let (id, _) = of_somebody(&mut s, y, Class::Basic);
            only_a_head(&mut s, id);
            s.onto_a_shelf(id, y);
            id
        }).collect();
        assert!(v.iter().all(|i| s.on_the_shelves(y).contains(i) && droid(&s, *i).on), "two heads on the shelves");
        for i in &v {
            s.p_mut(*i).mood = Mood::default();
            s.p_mut(*i).droid.as_mut().expect("made").dread = 0.2;
        }
        s.pressed(y, &Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, 5)));
        assert!(v.iter().all(|i| { let q = s.p(*i); q.mood.fear > 0.0 && q.mood.fear < 0.1 && droid(&s, *i).dread > 0.2 }));
        in_order(&s);
    }

''')
s=cut(s,"    /// Whichever way the belt lies, and whatever shape the head is","    /// Nights in the shop: the town wants a head",'''    /// Whatever lies on a belt goes along with it and off at the end of it: an arm, a handful of something, somebody who is only a head. What lies beside it does not; and with the switch thrown nothing goes anywhere.
    #[test]
    fn whatever_lies_on_a_belt_goes_along() {
        for turn in 0..4 {
            let mut st = super::super::handle::tests::room();
            let foot = Vec3::new(6.5, 64.0, 6.5);
            let yaw = turn as f32 * std::f32::consts::FRAC_PI_2;
            let (run, side) = (Quat::from_rotation_y(yaw) * Vec3::X, Quat::from_rotation_y(yaw) * Vec3::Z);
            let belt = Prop { id: 0, kind: p::CONVEYOR, pos: foot.into(), yaw, culture: 2, tier: 2, seed: 3, fill: 1.0, owner: 0 };
            assert!(st.stand_prop(belt.clone()));
            st.you.pos = foot + side * 4.0;
            let on = |x: f32| foot + run * x + Vec3::Y * (TOP + 0.10);
            let arm = |n: u32| Stack::part(Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, n)));
            st.drop_at(arm(1), on(-0.6), Vec3::ZERO);
            st.drop_at(arm(2), foot + side * 1.7 + Vec3::Y * 0.3, Vec3::ZERO);
            let id = super::super::made::tests::one(&mut st.soc, Class::Basic);
            only_a_head(&mut st.soc, id);
            st.put_here(id, on(0.5));
            st.put_android(id, Berth::Free, on(0.5));
            let there = |st: &Stage, n: u32| st.things.iter().find(|t| t.stack.lump.as_ref().is_some_and(|l| l.limb.seed == n)).map(|t| t.pos - foot).expect("it is somewhere");
            let mut fear = 0.0f32;
            for _ in 0..400 {
                st.tick(0.05);
                fear = fear.max(st.get(id).map_or(0.0, |a| a.heat.fear));
            }
            let head = st.get(id).map(|a| a.pos - foot).expect("they are somewhere");
            assert!(there(&st, 1).dot(run) > REACH && there(&st, 1).y < TOP && there(&st, 2).dot(run).abs() < 1.0, "turned {turn}: {:?} {:?}", there(&st, 1), there(&st, 2));
            assert!(head.dot(run) > REACH - 0.2 && head.y < TOP && st.soc.p(id).alive() && fear > 0.05, "turned {turn}: the head is at {head:?}, and was {fear:.2} afraid");
            // ---- with the switch thrown
            let mut q = st.about(foot, 1.0, 2.0, |q| q.kind == p::CONVEYOR).pop().expect("the belt");
            super::super::handle::tests::clear(&mut st);
            q.fill = 0.0;
            st.stand_prop(q);
            st.drop_at(arm(3), on(-0.6), Vec3::ZERO);
            for _ in 0..200 { st.tick(0.05); }
            assert!(there(&st, 3).dot(run) < 0.0, "turned {turn}: {:?}", there(&st, 3));
        }
    }

''')
s=one(s,'use super::stage::{Event, Noise, Plea, Stage};','use super::stage::{Event, Stage};')
open(R+'life/scrap.rs','w').write(s)
b=open(R+'life/berth.rs').read()
b=one(b,"super::scrap::bed_of(&q, self.time)","super::scrap::bed_of(&q)")
b=cut(b,"    /// And there are bars across it, behind whoever lies there","    /// They have been laid there just so, by somebody")
b=one(b,'            rides: 0.0,\n','')
i=b.index('    rides: f32,\n'); j=b.rindex(',\n',0,i)+2; print('gone with it:', b[j:i].strip()); b=b[:j]+b[i+len('    rides: f32,\n'):]
open(R+'life/berth.rs','w').write(b)
m=open(R+'civ/own/machina.rs').read()
m=one(m,"matches!(q.kind, p::CONVEYOR | p::CLIMBING_BELT) {\n            // (a belt has no other hand: what ran up to the press is to go on running up to it, and not away)\n","q.kind == p::CONVEYOR {\n            // (a belt has no other hand: what ran up to a machine is to go on running up to it, and not away)\n")
m=one(m,"                        // (the belt is meant to reach over the edge of the machine, and heaps lie against one another)\n                        let meant = matches!((q.kind, k.kind), (p::PART_HEAP, p::PART_HEAP));\n","                        // (heaps lie against one another)\n                        let meant = (q.kind, k.kind) == (p::PART_HEAP, p::PART_HEAP);\n")
open(R+'civ/own/machina.rs','w').write(m)
# ---- words
def words(p, pairs):
    q=open(R+p).read()
    for a,b in pairs: q=one(q,a,b)
    open(R+p,'w').write(q)
words('llm/clockwork.rs',[("You are terrified of the yard: of the belt, the bins, and being sorted.","You are terrified of the scrap works: of the hooks, the Line, and being sorted."),
  ("You are afraid of the yard, where they take you to pieces,","You are afraid of the scrap works, where they take you to pieces,"),
  ("You were left switched on. You hear the belt.","You were left switched on. You hear the Line.")])
words('life/custody.rs',[("it goes up the belt.","it goes on the hook.")])
words('life/society.rs',[('"{y} went up the belt in {place}"','"{y} was taken to pieces in {place}"')])
words('life/cogs.rs',[("It's only that I can hear the belt. We're only going past.","It's only that I can hear the Line. We're only going past."),
  ("I heard the crusher. You can hear it from here.","I heard the jaws. You can hear them from here."),
  ("You can hear the belt from here. It goes for a bit, and then it stops,","You can hear the Line from here. It goes for a bit, and then it stops,"),
  ("{it} went up the belt, {ago}.","{it} went on the hook, {ago}.")])
words('life/clockwork.rs',[("Was that the belt? That was the belt.","Was that the Line? That was the Line.")])
g=open(C+'godot/scripts/ui/droid.gd').read()
g=one(g,"Nothing. Yards sell loose parts, and they lie about wherever somebody has lost one.","Nothing. The scrap works sells loose parts, and they lie about wherever somebody has lost one.")
open(C+'godot/scripts/ui/droid.gd','w').write(g)
print('applied 8')
