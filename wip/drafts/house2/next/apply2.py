# second piece: what is left of the old yards; the strip of floor beside the Intake; darker bile
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:90])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/'
edit(R+'civ/arch.rs', [('    ("partsyard", "c:heap of arms and legs*2^m k:heap of heads^m w:pressed bale*3^m w:bin of parts*2^m"),\n    ("crusher", "c:crusher^m w:pressed bale*3^m w:#generator k:drum of oil with a pump^m h:lamp*2"),\n','    // (what stands in the yard of a works says the works: `own/mill/inside.rs`)\n    ("scrapyard", "h:lamp"),\n')])
edit(R+'civ/own/machina.rs', [('"one:partsyard"','"one:scrapyard"',2), ('["partsyard", "intake"]','["scrapyard", "intake"]'), ('(p::CRUSHER, p::CLIMBING_BELT) | (p::CLIMBING_BELT, p::CRUSHER) | ','')])
edit(R+'civ/rooms.rs', [('"partsyard" | "crusher"','"scrapyard"')])
edit(R+'civ/own/mill/inside.rs', [('k.place("partsyard",','k.place("scrapyard",',2)])
edit(R+'civ/own/mill/street.rs', [('    k.floor((0, 2, x1, z1), 0, |x, z| {\n','    // (as far as the wall of the Intake, where that stands back from the hall)\n    k.floor((0, 2, x1.max(h.intake.0 - 1), h.intake.3), 0, |_, _| SLABS_DEEP_Z);\n    k.floor((0, 2, x1, z1), 0, |x, z| {\n')])
edit(R+'world/tex/soot.rs', [('const BILE: u32 = 0x74733A;','const BILE: u32 = 0x5C5A32;')])
edit(R+'civ/own/mill/street.rs', [("    // (behind them strips of black rubber, as before a cold store: whoever is pushed through is gone, and no daylight follows them)\n    for z in g0..=g1 { for y in 1..=4 { k.put(gx, y, z, CHAIN); k.put(gx + 1, y, z, if y == 1 { STRIPS_FOOT } else { STRIPS }); } k.put(gx, 0, z, WARNED); }","    for z in g0..=g1 { for y in 1..=4 { k.put(gx, y, z, if y == 1 { STRIPS_FOOT } else { STRIPS }); } k.put(gx, 0, z, WARNED); }"),
  ("// ---- the great gate into the hall, for whoever does not go through a door: chains hang in it, and they are never still","// ---- the great gate into the hall, for whoever does not go through a door: strips of black rubber hang in it, as before a cold store. Whoever is pushed through is gone, and no daylight follows them"),
  ("if h.kuro { if (x + z) % 3 == 0 { PAVER_DARK } else { SLABS_BLACK } } else if (x + z) % 3 == 0 { SLABS_DEEP } else { PAVER_DARK });","{\n        // (and before the two ways in it is worn, and wet)\n        let [plain, _, along, wet] = if h.kuro { [SLABS_BLACK, 0, SLABS_BLACK_Z, SLABS_BLACK_POOL] } else { [SLABS_DEEP, 0, SLABS_DEEP_Z, SLABS_DEEP_POOL] };\n        let into = (h.lane.0..=h.lane.2).contains(&x) || (h.hut.0 - 3..h.hut.0).contains(&x);\n        let own = hash01(q.seed as u64 ^ 9, &[x as i64, z as i64]);\n        if into { if own < 0.35 { wet } else { along } } else if own < 0.12 { wet } else { plain }\n    });")])
edit(R+'civ/own/mill/growth.rs', [("        // ---- cords from rib to rib, that have been too long for it\n        let mid = |r: &Rib, t: f32| r.edge.lerp(r.wall, t) - Vec3::Y * 0.12;\n        let ribs = out.ribs.clone();\n","        // ---- hooks on chains, from a rib here and there: over everybody's head, and wherever nothing goes by\n        let mid = |r: &Rib, t: f32| r.edge.lerp(r.wall, t) - Vec3::Y * 0.12;\n        let ribs = out.ribs.clone();\n        for (j, r) in ribs.iter().enumerate() {\n            if dice(j as i64, 95) > 0.22 + 0.30 * deep { continue; }\n            let at = mid(r, 0.22 + 0.5 * dice(j as i64, 96));\n            let long = if last { 3.0 + 6.0 * dice(j as i64, 97) } else { 0.7 + 1.5 * dice(j as i64, 97) };\n            let n = (long / 0.4).ceil() as i32;\n            if at.y - long > y0 + 3.2 && (0..=n).all(|q| self.free(at - Vec3::Y * (0.15 + (long + 0.25) * q as f32 / n as f32), 0.16)) { out.hooks.push(Hook { at, long, size: 0.15 }); }\n        }\n\n        // ---- cords from rib to rib, that have been too long for it\n")])
print('applied 2')
