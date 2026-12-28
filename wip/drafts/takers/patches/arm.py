import sys
root = sys.argv[1]; bad = 0
p = root + '/src/arm.rs'; s = open(p).read()
def put(a, b):
    global s, bad
    if b in s and (a not in s or a in b): return
    if a not in s: print('NOT FOUND:', a[:80].replace('\n', ' | ')); bad += 1; return
    s = s.replace(a, b, 1)
# fingers open outwards
put('fingers.push((b, -46.0, 0.0));', 'fingers.push((b, 46.0, 0.0));')
put('fingers.push((b, -30.0, 0.0));', 'fingers.push((b, 30.0, 0.0));')
put('fingers.push((b, -52.0, 0.0));', 'fingers.push((b, 52.0, 0.0));')
put('''    /// Nothing but a stump, for whoever makes his own.
    Bare(f32),
}''', '''    /// Nothing but a stump, for whoever makes his own.
    Bare(f32),
    /// A hand: a palm, four fingers in front of what it holds and a thumb behind, with two joints each (`<arm>.f0` .. `f4`, and `<arm>.f0a` ..). It is laid round a limb that lies
    /// across it ([`crate::phrases::across_palm`] says how it has to be turned for that).
    Hand(f32),
}''')
put('''Tool::Jet(s) => s, Tool::Bare(s) => s,''', '''Tool::Jet(s) => s, Tool::Bare(s) => s, Tool::Hand(s) => s,''')
put('''            Tool::Bare(s) => { self.tube([0.0; 3], [0.0, -s, 0.0], h * 0.4, 8, shell); }
''', '''            Tool::Bare(s) => { self.tube([0.0; 3], [0.0, -s, 0.0], h * 0.4, 8, shell); }
            Tool::Hand(s) => {
                let clinic = make == Make::Clinic;
                let bone = if clinic { S::ENAMEL } else { S::BONE };
                self.loft(&[([0.0, s * 0.06, 0.0], [h * 0.62, h * 0.62], 2.2), ([0.0, -s * 0.16, 0.0], [s * 0.24, s * 0.21], 2.4), ([0.0, -s * 0.42, 0.0], [s * 0.50, s * 0.25], 2.8), ([0.0, -s * 0.70, 0.0], [s * 0.56, s * 0.22], 3.2)], [0.0, -1.0, 0.0], 8, shell);
                self.cube([0.0, -s * 0.715, 0.0], [s * 0.46, s * 0.07, s * 0.15], S::RUBBER);
                self.tube([-s * 0.31, -s * 0.66, -s * 0.10], [s * 0.31, -s * 0.66, -s * 0.10], s * 0.050, 6, S::STEEL);
                for i in 0..5 {
                    let thumb = i == 4;
                    let x = if thumb { s * 0.10 } else { s * (-0.225 + 0.15 * i as f32) };
                    let (l, r) = if thumb { (s * 0.40, s * 0.062) } else { (s * [0.36, 0.41, 0.40, 0.33][i], s * 0.048) };
                    // what draws it, over the back of the hand
                    if !thumb { self.gut(&[(Vec3::new(x * 0.3, -s * 0.06, -s * 0.10), s * 0.012), (Vec3::new(x * 0.8, -s * 0.38, -s * 0.145), s * 0.022), (Vec3::new(x, -s * 0.66, -s * 0.13), s * 0.014)], 4, if clinic { S::STEEL } else { S::SINEW }); }
                    let b = self.bone_r(&format!("{name}.f{i}"), [x, if thumb { -s * 0.58 } else { -s * 0.66 }, if thumb { s * 0.11 } else { -s * 0.10 }], [0.0, if thumb { 180.0 } else { 0.0 }, 0.0]);
                    let c = self.on(b, |k| {
                        k.tube([-r * 0.95, 0.0, 0.0], [r * 0.95, 0.0, 0.0], r * 1.0, 6, S::IRON);
                        k.gut(&[(Vec3::ZERO, r * 0.95), (Vec3::new(0.0, -l * 0.45, -l * 0.24), r * 0.82), (Vec3::new(0.0, -l * 0.90, -l * 0.30), r * 0.92)], 5, bone);
                        k.bone(&format!("{name}.f{i}a"), [0.0, -l * 0.92, -l * 0.30])
                    });
                    self.on(c, |k| {
                        k.tube([-r * 0.85, 0.0, 0.0], [r * 0.85, 0.0, 0.0], r * 0.88, 6, S::IRON);
                        k.gut(&[(Vec3::ZERO, r * 0.80), (Vec3::new(0.0, -l * 0.34, l * 0.10), r * 0.78), (Vec3::new(0.0, -l * 0.62, l * 0.42), r * 0.62), (Vec3::new(0.0, -l * 0.68, l * 0.60), r * 0.22)], 5, bone);
                        k.cube_r([0.0, -l * 0.42, l * 0.30], [r * 1.3, l * 0.40, r * 0.7], [-42.0, 0.0, 0.0], S::RUBBER);
                    });
                    fingers.push((b, if thumb { 40.0 } else { 50.0 }, 0.0));
                    fingers.push((c, 34.0, 0.0));
                }
            }
''')
open(p, 'w').write(s)
print('arm:', 'all in' if not bad else f'{bad} not found')
