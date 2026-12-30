p='/tmp/claude-0/s/988394540130/scratchpad/pages_lab/examples/wares.rs'; t=open(p).read()
if 'fn weapon(' not in t:
    t=t.replace('''fn thing(kind''','''/// A weapon out of the great works, as gunsmiths draw it; `set` 2 as it hangs, 1 unrolled.
fn weapon(d: &Drawn, seed: u32) -> Shaped {
    use bloom_arms::{of, Class as Kind, Piece};
    let l = d.parts[0];
    let t = bloom_core::droid::shell::tints(&l, &l.model().paint);
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    of::tell(d.no, of::Of { class: l.class as u8, model: l.model, holes: 0, grade: 4, shell: hex(t.shell), second: hex(t.second), trim: hex(t.trim), gaps: hex(t.rubber), glow: hex(t.glow), hair: d.hair, iris: d.iris, steel: d.steel });
    let kind = match d.kind { "whip" => Kind::Whip, "pistol" => Kind::Pistol, _ => Kind::Long };
    let p = Piece::great(kind, l.class == Class::Labor, 2, seed, d.no);
    let m = if d.set == 1 { p.lash(100.0).unwrap_or_else(|| p.model()) } else { p.model() };
    let mut s = bloom_core::body::mesh::Surf::default();
    for (n, q) in m.parts.iter().enumerate() {
        let base = s.pos.len() as u32;
        // (each joint of it stands on the last)
        let off = if d.set == 1 { Vec3::new((n as f32 * 0.8).sin() * 4.0, n as f32 * 100.0 / 14.0, 0.0) } else { Vec3::ZERO };
        s.pos.extend(q.pos.iter().map(|p| <[f32; 3]>::from((*p + off) / 48.0)));
        s.nrm.extend(q.nrm.iter().map(|p| <[f32; 3]>::from(*p)));
        s.uv.extend(q.uv.iter().map(|p| <[f32; 2]>::from(*p)));
        s.idx.extend(q.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]));
    }
    let mut c = Canvas::new(m.w, m.h);
    for (i, p) in m.px.iter().enumerate() { c.px[i] = [p[0], p[1], p[2], if p[3] == 0 { 0 } else if p[3] < 200 { 245 } else { 255 }]; }
    let (lo, hi) = s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    let mid = (lo + hi) * 0.5;
    s.pos.iter_mut().for_each(|p| *p = (Vec3::from(*p) - mid).into());
    let w = p.weapon();
    println!("{}: {:.1} a stroke, one in {:.2} s, {:.2} m, {:.1} kg, {:.0} coins", w.name, w.damage, w.pace, w.reach, w.weight, w.value);
    Shaped { loose: bloom_core::droid::form::Loose { body: s, face: Default::default(), atlas: c, mien: Canvas::filled(1, 1, Rgb::BLACK), lo: lo - mid, hi: hi - mid, mid, root: glam::Affine3A::IDENTITY }, hold: Hold::default() }
}

fn thing(kind''',1)
    t=t.replace('''        let q = if kind == "hand" {''','''        let q = if matches!(kind, "whip" | "pistol" | "long") { weapon(&d, i as u32 + 3) } else if kind == "hand" {''',1)
    t=t.replace('''"latchkey" => [[0, 0, 70, 40]; 2],''','''"latchkey" => [[0, 0, 70, 40]; 2], "whip" | "pistol" | "long" => [[0; 4]; 2],''',1)
    open(p,'w').write(t)
