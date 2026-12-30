import re
p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_mill/src/ways.rs'; s=open(p).read()
a=s.index("    /// A throat as thick as whoever goes down it: ring by ring, so that one sees where they are.")
b=s.index("    // ------------------------------------------------------------- hoists, the wire, the rope")
new='''    /// Down through more than one floor: a trough of plate, and over it a cage of ribs, bone and iron by turns, so close that nobody comes out between them and so far apart that one sees who
    /// goes down there. Each of them stands on a hinge, and gives a finger's breadth when somebody goes by under it.
    fn cage(&mut self, t: Tr) {
        let net = self.net;
        let w = net.way(t);
        let bone = self.bone;
        let trough = |l: f32| move |k: &mut Bench| {
            let z = -l * 0.5;
            k.cube([0.0, -0.02 - SINKS, z], [0.56, 0.035, l], S::STEEL.lit(0.85)).clad(F::Under, S::PLATE_DARK);
            for x in [-1.0f32, 1.0] { k.cube_r([x * 0.345, 0.10 - SINKS, z], [0.035, 0.28, l], [0.0, 0.0, x * -17.0], S::PLATE_RUST).clad(if x > 0.0 { F::L } else { F::R }, S::STEEL.lit(0.7)); }
            // (two rods to a side, that the ribs are fastened to)
            for x in [-1.0f32, 1.0] { for (u, v) in [(0.475, 0.14), (0.315, 0.415)] { k.cube([x * u, v, z], [0.022, 0.022, l], S::IRON); } }
        };
        let (long, short) = (self.stock.get(&mut self.k, "cage", trough(0.8)), self.stock.get(&mut self.k, "cage short", trough(0.25)));
        self.along(w, &[(&long, 0.8), (&short, 0.25)], 0.015);
        // ---- a rib of bone, with the piece of a spine that it grows out of; a hoop of iron, bolted at the foot
        let half = |x: f32, v: [[f32; 3]; 4]| v.map(|q| (Vec3::new(q[0] * x, q[1], 0.0), q[2]));
        let rib = self.stock.get(&mut self.k, "cage rib", |k| {
            for x in [-1.0f32, 1.0] { k.gut(&half(x, [[0.40, -0.02, 0.020], [0.485, 0.16, 0.032], [0.36, 0.40, 0.034], [0.05, 0.505, 0.030]]), 6, bone); }
            k.cube([0.0, 0.515, 0.0], [0.13, 0.085, 0.17], bone);
            k.cube_r([0.0, 0.60, 0.05], [0.030, 0.13, 0.055], [-32.0, 0.0, 0.0], bone);
        });
        let hoop = self.stock.get(&mut self.k, "cage hoop", |k| {
            for x in [-1.0f32, 1.0] {
                let v = half(x, [[0.405, -0.02, 0.0], [0.485, 0.16, 0.0], [0.33, 0.43, 0.0], [0.0, 0.52, 0.0]]);
                for q in v.windows(2) { k.beam(q[0].0.into(), q[1].0.into(), 0.055, 0.020, S::IRON); }
                k.bolt([x * 0.43, 0.02, 0.0], [x, 0.0, 0.0], 0.020, S::STEEL);
                k.bolt([x * 0.485, 0.14, 0.0], [x, 0.0, 0.0], 0.016, S::STEEL);
            }
        });
        let n = (w.long() / RING).round().max(1.0) as Id;
        let from = self.k.bones.len() as Id;
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * w.long(), (i + 1) as f32 / n as f32 * w.long());
            let (at, _) = piece(w, a, b);
            self.k.bones.push(Bone { name: "ring".into(), on: BASE, rest: at, free: false });
            let id = self.k.bones.len() as Id - 1;
            self.k.on(id, |k| k.put(if i % 3 == 1 { &hoop } else { &rib }, Affine3A::IDENTITY));
        }
        self.out.rings.push(Rings { tr: t, from, n });
        // ---- what it stands on, or hangs from
        let m = (w.long() / 2.2).round().max(1.0) as i32;
        for i in 0..m {
            let s = (i as f32 + 0.5) * w.long() / m as f32;
            let (at, _) = piece(w, (s - 0.1).max(0.0), (s + 0.1).min(w.long()));
            self.stands(Vec3::from(at.translation) - at.transform_vector3(Vec3::Y) * (SINKS + 0.04), at.transform_vector3(Vec3::X), 0.44);
        }
    }

'''
s=s[:a]+new+s[b:]
s=s.replace("Kind::Chute => if long_throat(w) { y.gullet(*t) } else { y.slide(*t) },","Kind::Chute => if long_throat(w) { y.cage(*t) } else { y.slide(*t) },")
s=s.replace('''/// How far apart the rings of a gullet are, and how thick it is as a rule.
pub const RING: f32 = 0.27;
pub const GULLET: f32 = 0.52;
''','''/// How far apart the ribs of a cage are; and so far under the way itself is the trough in it, for whoever goes down there lies in the middle of it.
pub const RING: f32 = 0.42;
pub const SINKS: f32 = 0.15;
''')
s=s.replace("/// The rings of a gullet, one after the other: each can swell.","/// The ribs of a cage, one after the other: each gives a little when somebody goes by.")
s=s.replace("/// Is it a gullet, and not a slide? What goes down through more than one floor goes in the dark.","/// Is it a cage, and not an open slide? What goes down through more than one floor goes behind bars.")
s=s.replace("// ------------------------------------------------------------- slides and gullets","// ------------------------------------------------------------- slides and cages")
s=s.replace("belts, slides, gullets, hoists","belts, slides, cages, hoists")
open(p,'w').write(s)
print([l for l in s.split("\n") if "gullet" in l.lower() or "throat" in l.lower()])
p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_ways.rs'; s=open(p).read()
old='''        if how == Mount::Throat {
            // (one sees nothing of them. But one sees where they are)
            self.swells.push((r.tr, r.s, if size.y > 0.9 { 1.0 } else { 0.6 }));
            if let Some(id) = who { m.cast.unseen.insert(id); m.holds(id, h.key(4) | WAY, Milled { room: bed, held: Held { seat: Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2), ..Default::default() }, ..Default::default() }); }
            return;
        }
'''
assert old in s
s=s.replace(old,'''        // (behind bars, and those give a little where somebody goes by)
        if how == Mount::Cage { self.swells.push((r.tr, r.s, if size.y > 0.9 { 1.0 } else { 0.6 })); }
''',1)
s=s.replace("            _ => *room * Affine3A::from_translation(Vec3::Y * 0.02),\n        };","            Mount::Cage => *room * Affine3A::from_translation(Vec3::NEG_Y * ways::SINKS),\n            _ => *room * Affine3A::from_translation(Vec3::Y * 0.02),\n        };",1)
s=s.replace("enum Mount { Frame, Cup, Bed, Slide, Throat, Tray, Plate, Basket, Peg }","enum Mount { Frame, Cup, Bed, Slide, Cage, Tray, Plate, Basket, Peg }",1)
s=s.replace("Goes::Chute if ways::long_throat(w) => Mount::Throat,","Goes::Chute if ways::long_throat(w) => Mount::Cage,",1)
s=s.replace("Mount::Bed | Mount::Slide | Mount::Throat =>","Mount::Bed | Mount::Slide | Mount::Cage =>",1)
s=s.replace("Mount::Slide => limb_lies(size, &mut d, 0.12, r.s * 1.9),","Mount::Slide | Mount::Cage => limb_lies(size, &mut d, 0.12, r.s * 1.9),",1)
s=s.replace("            // ---- a throat is wide where somebody slides down it\n","            // ---- a rib gives where somebody slides by under it\n",1)
s=s.replace("Affine3A::from_scale(Vec3::new(1.0 + 0.42 * wide, 1.0 + 0.36 * wide, 1.0))","Affine3A::from_scale(Vec3::new(1.0 + 0.05 * wide, 1.0 + 0.09 * wide, 1.0))",1)
open(p,'w').write(s)
print([l for l in s.split("\n") if "Throat" in l or "throat" in l])
