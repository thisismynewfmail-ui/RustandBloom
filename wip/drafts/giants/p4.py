import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
D=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(D+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(D+f,"w").write(t)
edit("station/regulator.rs",[
('''    let e = s.returns(rig, heel, h.t, 0.7, Ease::Soft, [0.0; 3]);
''','''    if s.dice.chance(0.4) {
        // (at the first go it slips off again, and is looked at)
        let o = s.dice.sign();
        s.to(&mut h, place.off([0.05 * o, 0.05, -0.15]), 0.45, Ease::Soft);
        s.sound(h.t, "arm.mill.tap", place, 0.6, 1.2);
        s.to(&mut h, place.off([0.16 * o, 0.02, -0.26]), 0.16, Ease::Out);
        s.wait(&mut h, 0.45);
        s.to(&mut h, place.off([0.0, 0.10, -0.30]), 0.35, Ease::Soft);
    }
    let e = s.returns(rig, heel, h.t, 0.7, Ease::Soft, [0.0; 3]);
'''),
('''    let go = next(j, aside + secs(1.0 + (2.0 * j.cruel).round()), 2.0, 0.0);
''','''    let holds = s.dice.int(0, 1) as f32 * 2.0;
    let go = next(j, aside + secs(1.0 + holds + (2.0 * j.cruel).round()), 2.0, 0.0);
'''),
('''    s.wait(&mut h, 0.25);
    s.sound(h.t, "arm.mill.unclip", place, 0.6, 1.0);
''','''    s.wait(&mut h, 0.25);
    if s.dice.chance(0.45) {
        // (it has grown fast in that one day)
        for i in 0..2 {
            s.to(&mut h, place.off([0.0, -0.05, -0.04]), 0.16, Ease::In);
            s.sound(h.t, "arm.mill.strain", place, 0.4, 1.2 + 0.1 * i as f32);
            s.to(&mut h, place, 0.22, Ease::Soft);
        }
    }
    s.sound(h.t, "arm.mill.unclip", place, 0.6, 1.0);
'''),
])
edit("station/tower_kit.rs",[
('''    #[test]
    fn a_blow_falls_when_it_would_have_fallen_anyway() {''','''    #[test]
    fn a_blow_falls_when_it_would_have_fallen_anyway() {''')])
t=open(D+"station/tower_kit.rs").read()
i=t.rindex("}")
assert t[:i].rstrip().endswith("}")
t=t[:i].rstrip()+'''

    /// Eight of them, one after the other: one is thrown back and one is not, one is struck twice and one three times, one hand slips. Whoever stands there and looks on does not see the same thing twice.
    #[test]
    fn no_two_of_them_go_through_it_in_the_same_way() {
        for (m, long, option) in [(&super::super::regulator::MAKE, 1.0f32, "on"), (&super::super::regulator::MAKE, 1.0, "off"), (&super::super::tower::MAKE, 1.0, "brick"), (&super::super::tower::MAKE, 2.0, "bar"), (&super::super::two::MAKE, 1.0, "hold"), (&super::super::points::MAKE, 1.0, "call"), (&super::super::old::MAKE, 1.0, "slot"), (&super::super::hat::MAKE, 1.0, "lid"), (&super::super::stand::MAKE, 1.0, "roll"), (&super::super::stand::MAKE, 4.0, "roll")] {
            let spec = Spec { long, ..Default::default() };
            let rig = m.bones(&spec);
            let mut ways: Vec<Vec<&str>> = (1..=8).map(|seed| {
                let tall = if m.id == "stand" { 1.0 } else { 1.68 };
                let s = (m.score)(&rig, &spec, &Job { option: m.option(option).expect(option), seed, has: 63, tall, awake: true, much: 0.6, cruel: 0.5, fight: 0.5, ..Default::default() });
                let mut v: Vec<(f32, &str)> = s.cues.iter().filter_map(|c| match c.what { What::Sound(n, ..) => Some((c.t, n)), _ => None }).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                v.into_iter().map(|q| q.1).collect()
            }).collect();
            ways.sort();
            ways.dedup();
            assert!(ways.len() >= 3, "{}.{option}: {} ways among eight", m.id, ways.len());
        }
    }
}
'''
open(D+"station/tower_kit.rs","w").write(t)
print("laid in", D)
