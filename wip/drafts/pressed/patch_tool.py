#!/usr/bin/env python3
"""my lines in other people's files of bloom_mill: patch_tool.py <crate folder>. Does nothing twice."""
import sys
R=sys.argv[1]
def sub(s,a,b,once=True):
    assert a in s, a[:80]
    return s.replace(a,b,1) if once else s.replace(a,b)
p=R+'/src/lib.rs'
s=open(p).read()
if 'pub mod bale' not in s:
    s=sub(s,'pub mod arm;\n','pub mod arm;\npub mod bale;\n')
    s=s.replace("//! * `score.rs`: what it does with them, written anew each time out of a seed;\n","//! * `score.rs`: what it does with them, written anew each time out of a seed;\n//! * `squash.rs`, `bale.rs`: what presses, jaws, rolls and heat make of them, who are still themselves;\n")
    open(p,'w').write(s); print('lib.rs')
p=R+'/src/doll.rs'
s=open(p).read()
if 'fn baled' not in s:
    s=sub(s,'use crate::rig::{Rig, Vert};','use crate::bale::{bale, strips, Bale, Form, Grain, Skin};\nuse crate::rig::{Rig, Vert};\nuse crate::squash::{Far, Press};')
    s=s.rstrip()+'''

// ---- pressed (`squash.rs`, `bale.rs`)
impl Doll {
    /// Them, or what there is of them, bent so: the body and the face, each with its painting.
    pub fn skins(&self, b: &Body) -> [Skin; 2] {
        let m = self.bones(b);
        [&self.body, &self.face].map(|s| {
            let top = |i: usize| (0..4).max_by(|a, b| s.wgt[i][*a].total_cmp(&s.wgt[i][*b])).map_or(0, |k| s.bone[i][k] as usize);
            Skin {
                pos: (0..s.pos.len()).map(|i| (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_point3(s.pos[i]) * s.wgt[i][k]).sum()).collect(),
                uv: s.uv.clone(),
                tint: s.col.clone(),
                idx: s.idx.chunks_exact(3).filter(|t| t.iter().all(|i| b.has & Self::part(top(*i as usize)).bit() != 0)).flatten().copied().collect(),
                w: s.w,
                h: s.h,
                px: s.px.clone(),
            }
        })
    }
    /// Pressed for good, about the middle of what they are now: folded so, into a block or a plate half as large as that.
    fn done(&self, ball: &Body, shut: Vec3, form: Form, living: bool, seed: u64) -> Bale {
        let mut s = self.skins(ball);
        let (mid, _) = crate::squash::room(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
        for s in &mut s {
            s.pos.iter_mut().for_each(|p| *p -= mid);
            *s = s.finer(0.035).0;
        }
        let far = Far::of(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize]))).into(shut);
        let b = bale(&s, living, &Press::shut(&far, seed), form, &Grain::of(seed, form));
        let face = Skin { w: s[1].w, h: s[1].h, px: s[1].px.clone(), ..b.face };
        Bale { face, ..b }
    }
    /// The same as something to draw.
    pub fn baled(&self, ball: &Body, shut: Vec3, form: Form, seed: u64) -> Rig {
        let b = self.done(ball, shut, form, true, seed);
        painted(&[&b.body, &b.face])
    }
    /// And torn lengthwise, once they have been rolled flat: what lies there then, on the ground.
    pub fn stripped(&self, lying: &Body, seed: u64) -> Rig {
        let mut s = strips(&self.done(lying, Vec3::new(9.0, 9.0, 0.0125), Form::Plate, false, seed), seed);
        // (seen from either side)
        let back: Vec<u32> = s.idx.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        s.idx.extend(back);
        painted(&[&s])
    }
}
/// Whatever has a painting of its own, as something to draw.
fn painted(of: &[&Skin]) -> Rig {
    let w = of.iter().map(|s| s.w).max().unwrap_or(1);
    let mut out = Rig::bare(w, of.iter().map(|s| s.h).sum());
    out.px = vec![[0; 4]; (w * out.h) as usize];
    let mut y0 = 0;
    for s in of {
        for y in 0..s.h {
            for x in 0..s.w {
                let mut p = s.px[(y * s.w + x) as usize];
                p[3] = if p[3] < 128 { 0 } else if (230..252).contains(&p[3]) { 190 } else if (204..228).contains(&p[3]) { 236 } else { 255 };
                out.px[((y0 + y) * w + x) as usize] = p;
            }
        }
        for t in s.idx.chunks_exact(3) {
            let v = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
            let n = (v[2] - v[0]).cross(v[1] - v[0]).normalize_or(Vec3::Y);
            for i in t {
                let (uv, c) = (s.uv[*i as usize], s.tint[*i as usize]);
                out.idx.push(out.verts.len() as u32);
                out.verts.push(Vert { p: s.pos[*i as usize], n, uv: Vec2::new(uv.x * s.w as f32 / w as f32, (y0 as f32 + uv.y * s.h as f32) / out.h as f32), bone: BASE, polish: 0.3, tint: [c[0], c[1], c[2]], mark: 0 });
            }
        }
        y0 += s.h;
    }
    out
}
'''
    open(p,'w').write(s); print('doll.rs')
p=R+'/examples/mill.rs'
s=open(p).read()
if 'fn baled' not in s:
    a=s.index('/// Somebody who was pressed long ago, about the middle of what they are now')
    b=s.index('/// The rail that the house brings to whatever has a dock.')
    s=s[:a]+'''/// Somebody who was pressed long ago, about the middle of what they are now: their corners, their colours.
fn block(d: &Doll, has: u8, half: f32, at: Affine3A) -> Rig {
    let ball = bloom_mill::squash::folded(&d.figure.build, has, Affine3A::from_translation(Vec3::Y * 0.35));
    let mut r = d.baled(&ball, Vec3::splat(half), bloom_mill::bale::Form::Block, 7);
    for v in &mut r.verts { (v.p, v.n) = (at.transform_point3(v.p), at.transform_vector3(v.n)); }
    r
}
'''+s[b:]
    s=sub(s,'''    far: std::sync::OnceLock<bloom_mill::squash::Far>,
''','''    far: std::sync::OnceLock<bloom_mill::squash::Far>,
    /// whoever has been pressed in it, once the walls have shut: as they will be from then on
    baled: std::sync::OnceLock<Rig>,
''')
    s=sub(s,'''            bloom_mill::squash::Press::measure(&c, &d.corners(&ball))
        }).clone()
    }''','''            bloom_mill::squash::Press::measure(&c, &d.corners(&ball))
        }).clone()
    }
    /// Pressed for good, wherever the block is just now.
    fn baled(&self, d: &Doll, has: u8, seat: Affine3A, c: &bloom_mill::body::Crush) -> Rig {
        let mut r = self.baled.get_or_init(|| {
            let ball = bloom_mill::squash::folded(&self.figure.build, has, c.room.inverse() * seat);
            let flat = self.far().shut.max_element() > 1.5;
            d.baled(&ball, self.far().shut, if flat { bloom_mill::bale::Form::Plate } else { bloom_mill::bale::Form::Block }, 7)
        }).clone();
        for v in &mut r.verts { (v.p, v.n) = (c.room.transform_point3(v.p), c.room.transform_vector3(v.n)); }
        r
    }''')
    s=sub(s,'''                (Some(d), Some(c)) => { let p =''','''                (Some(d), Some(c)) if c.fill > 0.999 && c.nip.is_none() && c.heat <= 0.0 => dolls.push(st.baled(d, b.has, h.seat, c)),
                (Some(d), Some(c)) => { let p =''')
    a=s.index('''                let seat = Affine3A::from_translation(Vec3::Y * 0.35);
                let ball = bloom_mill::squash::folded(&doll.figure.build, has, seat);
                let pts = doll.corners(&ball);''')
    b=s.index('''                    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
                    let eye = Eye { fov: 34.0,''')
    s=s[:a]+'''                let flat = o.contains_key("plate") || o.contains_key("strips");
                let lying = if flat {
                    use bloom_mill::body::J;
                    Figure { has, ..doll.figure.clone() }.pose(&Held { seat: Affine3A::from_translation(Vec3::Y * 0.8), pins: vec![(J::WristL, Vec3::new(-0.5, 0.75, 0.0), 1.0), (J::WristR, Vec3::new(0.5, 0.75, 0.0), 1.0)], ..Default::default() }, 0.0)
                } else {
                    bloom_mill::squash::folded(&doll.figure.build, has, Affine3A::from_translation(Vec3::Y * 0.35))
                };
                let form = if flat { bloom_mill::bale::Form::Plate } else { bloom_mill::bale::Form::Block };
                let pts = doll.corners(&lying);
                let (mid, half) = bloom_mill::squash::room(pts.iter().copied());
                let (side, seed) = (n("side", 0.5) * 0.5, n("seed", 7.0) as u64);
                let shut = if flat { Vec3::new(9.0, 9.0, 0.0125) } else { Vec3::splat(side) };
                let side = if flat { half.max_element() * 0.8 } else { side };
                println!("{d} {has}: folded {:.2} x {:.2} x {:.2}", half.x * 2.0, half.y * 2.0, half.z * 2.0);
                let far = bloom_mill::squash::Far::of(pts.iter().map(|p| *p - mid)).into(shut);
                let done = if o.contains_key("strips") { doll.stripped(&lying, seed) } else { doll.baled(&lying, shut, form, seed) };
                for (c, k) in ks.iter().enumerate() {
                    let k: f32 = k.parse().unwrap();
                    let press = bloom_mill::squash::Press { room: Affine3A::from_translation(mid), ..bloom_mill::squash::Press::on(&far, far.half.lerp(shut, (k / 0.75).min(1.0)), ((k - 0.75) / 0.25).clamp(0.0, 1.0), seed) };
                    let mid = if k < 1.0 { mid } else { Vec3::ZERO };
                    let shown = if k < 1.0 { doll.rig(&lying, (k > 0.0).then_some(&(|p: Vec3| press.at(p)) as &dyn Fn(Vec3) -> Vec3)) } else { done.clone() };
'''+s[b:]
    s=sub(s,'far: Default::default()','far: Default::default(), baled: Default::default()',False)
    s=sub(s,'let eye = Eye { fov: 34.0,','let eye = Eye { fov: n("fov", 34.0),')
    s=sub(s,'[k=0,0.4,0.8,1]    what the cube makes of somebody','[k=0,0.4,0.8,1] [side=0.5 | plate=1 | strips=1] [seed=7] [fov=34]    what the cube makes of somebody')
    open(p,'w').write(s); print('mill.rs')
# ---- rolls, and rolls with teeth: what is through is still there below them
p=R+'/src/body.rs'
s=open(p).read()
if 'pub through: bool' not in s:
    s=sub(s,"""    pub nip: Option<(f32, f32)>,
    /// how hot, 0..1, and up to which height of the chamber it has run
    pub heat: f32,
    pub line: f32,
}
""","""    pub nip: Option<(f32, f32)>,
    /// how hot, 0..1, and up to which height of the chamber it has run
    pub heat: f32,
    pub line: f32,
    /// rolls: whatever has gone through is still there below them, as flat as they stand (jaws eat it)
    pub through: bool,
    /// and they have teeth: it hangs down in ribbons so broad, metres; nought for none
    pub torn: f32,
}
""")
    open(p,'w').write(s); print('body.rs')
p=R+'/src/score.rs'
s=open(p).read()
if 'pub fn rolls' not in s:
    s=sub(s,"""    nip: Option<(Track, f32)>,
    heat: Track,
    line: Track,
}
""","""    nip: Option<(Track, f32)>,
    heat: Track,
    line: Track,
    through: bool,
    torn: f32,
}
""")
    s=sub(s,"fill: still(0.0), nip: None, heat: still(0.0), line: still(-9.0) });","fill: still(0.0), nip: None, heat: still(0.0), line: still(-9.0), through: false, torn: 0.0 });")
    s=sub(s,"heat: c.heat.at(t), line: c.line.at(t) });","heat: c.heat.at(t), line: c.line.at(t), through: c.through, torn: c.torn });")
    s=sub(s,"""    /// The nip is at another height of the chamber from then on:""","""    /// They are rolls: whatever has gone through is still there below them, as flat as they stand. `torn`: they have teeth, and it hangs down in ribbons so broad, metres
    /// (0: in one piece).
    pub fn rolls(&mut self, who: u8, nip: f32, slope: f32, torn: f32) {
        self.jaws(who, nip, slope);
        if let Some(c) = &mut self.holds[who as usize].crush { (c.through, c.torn) = (true, torn); }
    }
    /// What a press will have done to whoever is in it when it has done all it does: every wall as near as it ever comes, as hot and as high up as it ever gets. (The room
    /// itself is left out of it.) Nothing, if there is none for them in this.
    pub fn in_the_end(&self, who: u8) -> Option<Crush> {
        let c = self.holds.get(who as usize)?.crush.as_ref()?;
        let (least, most) = (|t: &Track| t.0.iter().map(|k| k.v).fold(f32::MAX, f32::min), |t: &Track| t.0.iter().map(|k| k.v).fold(f32::MIN, f32::max));
        Some(Crush { room: glam::Affine3A::IDENTITY, from: c.from, now: Vec3::new(least(&c.walls[0]), least(&c.walls[1]), least(&c.walls[2])), fill: most(&c.fill), nip: c.nip.as_ref().map(|n| (most(&n.0), n.1)), heat: most(&c.heat), line: most(&c.line), through: c.through, torn: c.torn })
    }
    /// The nip is at another height of the chamber from then on:""")
    open(p,'w').write(s); print('score.rs')
# (what was there before it)
s=open(p).read()
if 'pub fn in_the_end' not in s:
    i=s.index('    /// Half as wide, high and deep as the chamber is when all its walls have shut:')
    j=s.index('    /// The nip is at another height of the chamber from then on:')
    s=s[:i]+"""    /// What a press will have done to whoever is in it when it has done all it does: every wall as near as it ever comes, as hot and as high up as it ever gets. (The room
    /// itself is left out of it.) Nothing, if there is none for them in this.
    pub fn in_the_end(&self, who: u8) -> Option<Crush> {
        let c = self.holds.get(who as usize)?.crush.as_ref()?;
        let (least, most) = (|t: &Track| t.0.iter().map(|k| k.v).fold(f32::MAX, f32::min), |t: &Track| t.0.iter().map(|k| k.v).fold(f32::MIN, f32::max));
        Some(Crush { room: glam::Affine3A::IDENTITY, from: c.from, now: Vec3::new(least(&c.walls[0]), least(&c.walls[1]), least(&c.walls[2])), fill: most(&c.fill), nip: c.nip.as_ref().map(|n| (most(&n.0), n.1)), heat: most(&c.heat), line: most(&c.line), through: c.through, torn: c.torn })
    }
"""+s[j:]
    open(p,'w').write(s); print('score.rs again')
# ---- whoever is to be a plate lies there as one, and is not folded up
p=R+'/examples/mill.rs'
s=open(p).read()
if 'fn lies(' not in s:
    s=sub(s,"""    /// Pressed for good, wherever the block is just now.
""","""    /// How somebody lies who is to be pressed: folded up as small as they go; or smoothed out, if it is a plate that will come of it.
    fn lies(&self, has: u8, seat: Affine3A) -> Body {
        let flat = self.score.as_ref().and_then(|s| s.in_the_end(0)).is_some_and(|c| c.heat <= 0.0 && c.now.min_element() < 0.05);
        if flat { bloom_mill::squash::laid_out(&self.figure.build, has, seat) } else { bloom_mill::squash::folded(&self.figure.build, has, seat) }
    }
    /// Pressed for good, wherever the block is just now.
""")
    s=sub(s,"let ball = bloom_mill::squash::folded(&self.figure.build, b.has, h.seat);","let ball = self.lies(b.has, h.seat);")
    s=sub(s,"let ball = bloom_mill::squash::folded(&self.figure.build, has, c.room.inverse() * seat);","let ball = self.lies(has, c.room.inverse() * seat);")
    s=sub(s,"bloom_mill::squash::between(b, &bloom_mill::squash::folded(&st.figure.build, b.has, h.seat), h.fold)","bloom_mill::squash::between(b, &st.lies(b.has, h.seat), h.fold)")
    open(p,'w').write(s); print('mill.rs: lies')
