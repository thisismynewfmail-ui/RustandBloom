S='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/'
def load(n):
    global p,t
    p=S+n; t=open(p).read()
def save(): open(p,'w').write(t)
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:110])
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
# ================= the gills
load('station/gills.rs')
i=t.index('    k.cube_r([2.22, 1.06, -1.455], [0.80, 0.60, 0.025]'); j=t.index('\n',i)
t=t[:i]+'''k.cube_r([2.22, 1.06, -1.455], [0.80, 0.66, 0.025], [0.0, 0.0, if s.variant == 1 { -5.0 } else { 2.0 }], S::ENAMEL.lit(0.95).run(0.25).rust(0.05, 5.0)).draw(F::Front, |t, _| { for (i, w) in ["MIND", "THE", "STRAPS"].into_iter().enumerate() { t.write((t.w - w.len() as i32 * 4 + 1) / 2, 2 + 6 * i as i32, w, 1, [112, 20, 14, 255]); } t.frame(0, 1.2); });'''.replace('k.cube_r','    k.cube_r',1)+t[j:]
# light comes up out of the water
r('.lit(1.5).polish(1.0)); });\n    // ---- the grate;','.lit(1.5).polish(1.0).glow(0.18)); k.lamp([-0.10, 0.34, -0.10], if s.house == 1 { [0.20, 0.52, 0.80] } else { [0.46, 0.66, 0.34] }, 3.4); });\n    // ---- the grate;')
r('S::SHELL.polish(0.9).rust(0.0, 4.0) } else { S::HIDE.lit(1.5).polish(0.9) });','S::OIL.dyed(0x5A4E36, 0.8).lit(1.6).polish(0.9) } else { S::HIDE.lit(1.5).polish(0.9) });')
r('S::SHELL.polish(0.95).rust(0.0, 4.0).dyed(0xD8E0B0, 0.5) } else {','S::OIL.dyed(0x5A4E36, 0.8).lit(1.8).polish(1.0) } else {')
# the great pipe is a pipe
r('0.150, 8, true, [0.2, 0.0, 0.004], if s.house == 1 { S::HOSE } else { S::GULLET });','0.150, 8, true, [0.2, 0.0, 0.002], if s.house == 1 { S::IRON.polish(0.6) } else { S::COPPER_PIPE });')
r("    for i in 0..MAIN { let v = 1.0 + 0.24 * soft(1.0 - (run - i as f32).abs() / 2.6) * (0.4 + 0.6 * own); p.grow[q.main as usize + i] *= Vec3::new(v, 1.0, v); }\n","")
# the heron is paler than anything round it
r("struct Dress { bone: Stuff,","struct Dress { bone: Stuff, bird: Stuff,")
r("        brass: if black { S::STEEL } else { S::BRASS },\n        copper:","        // (it is paler than anything round it: it has stood in the water)\n        bird: if black { S::STEEL.rust(0.10, 6.0).lit(0.80).polish(0.8) } else { S::BONE.lit(1.32).rust(0.02, 6.0) },\n        brass: if black { S::STEEL } else { S::BRASS },\n        copper:")
i=t.index("fn heron(k: &mut Bench"); j=t.index("\n}\n",i)
h=t[i:j].replace("throat::vertebra(k, z.bone)","throat::vertebra(k, z.bird)").replace("z.bone","z.bird")
t=t[:i]+h+t[j:]
save()
# ================= the interview
load('station/interview.rs')
r("        self.look(t + 1.2, Spot::On(q.drawer[n], Vec3::new(0.0, 0.1, 0.25)));\n","        self.look(t + 1.0, self.shade());\n")
r("        self.look(out - 0.4, self.eyes());\n        self.look(out + 0.7, Spot::at([2.5, 1.7, 2.1]));\n","""        // (they look round at the pane; at whoever sits there and types; and then to you, for as long as they can)
        self.look(up + 2.2, self.eyes());
        self.look(up + 3.1, self.you());
        self.look(out - 0.5, Spot::at([2.5, 1.7, 2.1]));
        self.look(out + 0.5, self.eyes());
""")
save()
print('ok')
