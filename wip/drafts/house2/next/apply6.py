# sixth piece: the furniture of a works is as old as the works
import sys, shutil
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
N='/tmp/claude-0/s/988394540130/scratchpad/mill/house2/next/'
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:90])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/'
shutil.copy(N+'aged.rs', C+R+'world/goods/aged.rs')
edit(R+'world/goods/mod.rs', [("pub mod crown;\n","pub mod aged;\npub mod crown;\n")])
edit(R+'world/props.rs', [
 ("    let d = &DEFS[kind as usize];\n    let mut m = M::fresh(culture, tier, seed);\n    let s = m.s.clone();\n    (d.build)(&mut m, &s, fill);\n    m.finish(!d.carry && (d.solid || d.size[1] < 2.0))\n",
  "    let d = &DEFS[kind as usize];\n    let (worn, tier) = if tier >= goods::aged::WORN { (true, tier - goods::aged::WORN) } else { (false, tier) };\n    let mut m = M::fresh(culture, tier, seed);\n    let s = m.s.clone();\n    (d.build)(&mut m, &s, fill);\n    let mut q = m.finish(!d.carry && (d.solid || d.size[1] < 2.0));\n    if worn { goods::aged::aged(&mut q.0, culture == 3); }\n    q\n"),
 ("pub fn station(b: Id, culture: u8, seed: u32) -> Vec<Quad> {\n","pub fn station(b: Id, culture: u8, seed: u32) -> Vec<Quad> {\n    // (in a scrap works: the municipal one, the black one)\n    if culture >= 10 {\n        let mut q = station(b, culture - 8, seed);\n        goods::aged::aged(&mut q, culture == 11);\n        return q;\n    }\n"),
 ("    /// 0 destitute .. 4 opulent\n    pub tier: u8,\n    pub seed: u32,\n    /// how full a vessel is","    /// 0 destitute .. 4 opulent; and 5 more than that, and it is the furniture of a scrap works (`goods/aged.rs`)\n    pub tier: u8,\n    pub seed: u32,\n    /// how full a vessel is"),
])
edit(R+'world/tex/soot.rs', [("pub(super) static LIST: &[(&str, Paint)] = &[\n",'''/// The boards of a table at which the same thing has been done for thirty years: black, the grain standing out where hands have been, cut across, a cup has stood there every day, and once something hot.
fn charred(p: &mut P, base: u32, worn: u32) {
    let (r, w) = (tones(hx(base), 1.20), tones(hx(worn), 1.05));
    p.paint(|p, x, y| {
        let b = y / 8;
        if y % 8 == 7 { return hx(if p.h(x / 3, b, 8) < 0.25 { 0x15100C } else { 0x090706 }); }
        if x == 3 + (p.h(b, 1, 3) * 26.0) as i32 { return hx(0x0B0907); }
        let own = (p.h(b, 2, 3) * 2.4) as i32 - 1;
        let grain = p.streak(y * 5 + b, x, 5, 0.26, 0.14);
        let hands = p.n(x, y, 4, 6) * 0.7 + p.n(x, y, 9, 7) * 0.3;
        let t = 3 + own + grain + (y % 8 == 0) as i32 - (y % 8 == 6) as i32;
        if hands > 0.60 { w.at((t + (hands > 0.68) as i32).clamp(1, 5)) } else { r.at(t.clamp(1, 5)) }
    });
    p.over(|p, x, y, c| {
        // the cup, and the cuts
        let d = ((x as f32 - 22.0).hypot(y as f32 - 10.5) - 4.2).abs();
        let c = if d < 0.75 && p.h(x, y, 21) < 0.8 { c.scale(0.55) } else { c };
        let cut = (0..5).any(|i| { let (a, b, l, s) = (p.h(i, 1, 22) * 28.0, p.h(i, 2, 22) * 30.0, 4.0 + p.h(i, 3, 22) * 8.0, (p.h(i, 4, 22) - 0.5) * 1.6); let q = x as f32 - a; (0.0..l).contains(&q) && (y as f32 - b - q * s).abs() < 0.55 });
        if cut { c.mix(hx(0x7A5A3A), 0.42) } else { c }
    });
    p.weeps(91, 2, (0.3, 0.9), hx(0x0C0907), 0.75);
}

pub(super) static LIST: &[(&str, Paint)] = &[
'''),
 ('    ("bulbs_red", |p| bulbs(p, 0xC23014, 0.22)),\n','    ("bulbs_red", |p| bulbs(p, 0xC23014, 0.22)),\n    // ---- what the furniture there is made of by now\n    ("charred", |p| charred(p, 0x3A2A1E, 0x6E5236)),\n    ("charred_black", |p| charred(p, 0x211C1A, 0x463A32)),\n    ("iron_black", |p| p.weeping(hx(0x24211F), (32, 16), 0.42)),\n')])
edit(R+'civ/own/mill/inside.rs', [("fn municipal(k: &mut Work) {\n",'''/// It has all stood there for as long as the house: only what somebody's head is in, and the desks of the stations, are somebody else's work (`world/goods/aged.rs`).
pub(super) fn worn(k: &mut Work, h: &House) {
    use crate::world::block::{fast, id, meta, st, Kind};
    use crate::world::{berths, goods::aged::WORN};
    for q in k.c.props.iter_mut().filter(|q| q.tier < WORN && q.kind != p::WORKS_DESK && berths::sockets(q.kind) == 0) {
        let (lo, hi) = DEFS[q.kind as usize].tier;
        q.tier = WORN + 1u8.clamp(lo, hi);
    }
    for y in 1..=14 { for z in 0..h.d { for x in 0..h.w {
        let s = k.c.get(x, y, z);
        if s != KEEP && fast()[id(s) as usize].kind == Kind::Model { k.put(x, y, z, st(id(s), meta(s) & 3 | (10 + h.kuro as u16) << 2)); }
    } } }
}
fn municipal(k: &mut Work) {
'''),
 ("use crate::civ::own::kit::Work;\n","use crate::civ::canvas::KEEP;\nuse crate::civ::own::kit::Work;\n")])
edit(R+'civ/own/mill.rs', [("    inside::furnish(k, h, l);\n","    inside::furnish(k, h, l);\n    inside::worn(k, h);\n")])
edit(R+'civ/own/mill/street.rs', [("k.put(x, y, z1, GLASS); } } }","k.put(x, y, z1, GLASS_DARK); } } }"),
 ("{ k.put(x, 2, z, GLASS); k.put(x, 3, z, GLASS); }","{ k.put(x, 2, z, GLASS_DARK); k.put(x, 3, z, GLASS_DARK); }"),
 ("k.put(x, y, hx.3 + 1, st(BARS, shape::PLATE + N as u16));","k.put(x, y, hx.3 + 1, st(NETTING, shape::PLATE + N as u16));"),
 ("k.put(hx.0 - 1, y, z, st(BARS, shape::PLATE + E as u16));","k.put(hx.0 - 1, y, z, st(NETTING, shape::PLATE + E as u16));")])
print('applied 6')
