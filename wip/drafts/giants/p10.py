import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
R=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/'
t=open(R+"src/station/tower.rs").read()
i=t.index("    // ---- the last of it: the chin; and then nobody touches them")
j=t.index("        // (away to the side first)",i); j=t.index("    }\n",j)
new='''    // ---- the last of it: a hand goes once over their hair, from the front to the back, as before a photograph; and then nobody touches them
    if j.has & Part::Head.bit() != 0 {
        let h = if s.dice.chance(0.5) { &mut l } else { &mut r };
        let o = if h.arm == rig.arm("left") { -1.0f32 } else { 1.0 };
        h.t = h.t.max(t3 - secs(0.7));
        let c = Spot::limb(J::Head, [o * 0.05, 0.22, -0.06]);
        s.point(h, Way::Dir(Vec3::new(-o * 0.25, -0.90, 0.30)), 0.35);
        s.open(h, 0.35, 0.3, Ease::Soft);
        s.over(h, c.off([o * 0.10, 0.18, 0.0]), 0.55, Ease::Soft, [o * 0.25, 0.10, 0.0]);
        s.to(h, c, 0.22, Ease::Soft);
        s.to(h, c.off([0.0, 0.0, 0.15]), 0.40, Ease::Soft);
        // (away to the side first)
        s.to(h, c.off([o * 0.42, 0.14, 0.15]), 0.30, Ease::Out);
'''
print(t[i:j][:400]); t=t[:i]+new+t[j:]
open(R+"src/station/tower.rs","w").write(t); print("hair",R)
