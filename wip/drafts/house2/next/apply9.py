# ninth piece: what the tests of the houses of androids found in the works
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:110])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/'
edit(R+'civ/own/machina.rs', [
 ("filter(|q| DEFS[q.kind as usize].solid && q.pos[1] < 2.0).map(prop_box).collect();\n            let free = ","filter(|q| DEFS[q.kind as usize].solid && (0.0..2.0).contains(&q.pos[1])).map(prop_box).collect();\n            let free = "),
 ("                // (whatever is over it, or before it)\n                let k = ","                // (along the wall of faces of a works somebody goes with a lamp before her brow, and the racks have lamps of their own: `bloom_mill::station::vault`)\n                if unmakes(q.order.arch) && !bench && y < -14 && x < 4 {\n                    continue;\n                }\n                // (whatever is over it, or before it)\n                let k = "),
 ("                    s == KEEP && y <= 1.01 || s != KEEP && !passable(s)\n","                    // (a grating is a floor as well)\n                    s == KEEP && y <= 1.01 || s != KEEP && (!passable(s) || stand_height(s).is_some_and(|v| v >= 0.94))\n"),
])
edit(R+'civ/own/mill/inside.rs', [
 ("    put(k, p::PRICE_LIST, (15.6, 2.0, 7.93), N);\n","    put(k, p::PRICE_LIST, (15.6, 2.06, 7.93), N);\n"),
 ("    put(k, p::PRICE_LIST, (10.5, 2.0, 7.93), N);\n","    put(k, p::PRICE_LIST, (10.5, 2.06, 7.93), N);\n"),
 ("    put(k, p::TRASH, (16.4, 1.0, 3.35), S);\n","    put(k, p::TRASH, (17.2, 1.0, 3.35), S);\n"),
 ("    row(k, &[p::BELONGINGS, p::BELONGINGS, p::BELONGINGS, p::BELONGINGS], (10.15, 36.0), -6.0, N, 0.03);\n","    // (on either side of the backbone in that wall)\n    row(k, &[p::BELONGINGS], (10.15, 36.0), -6.0, N, 0.03);\n    row(k, &[p::BELONGINGS, p::BELONGINGS], (13.1, 36.0), -6.0, N, 0.03);\n"),
 ("    row(k, &[p::PARTS_CABINET, p::CHARGING_POST, p::CHARGING_POST, p::PARTS_CABINET], (10.8, 36.0), -13.0, N, 0.30);\n","    row(k, &[p::PARTS_CABINET], (10.2, 36.0), -13.0, N, 0.12);\n    row(k, &[p::CHARGING_POST, p::CHARGING_POST, p::PARTS_CABINET], (13.1, 36.0), -13.0, N, 0.12);\n"),
 ("(6.2, -6.0, 1.7), (7.0, -6.0, 1.8), (6.4, -13.0, 1.7), (6.2, -27.0, 1.8), (28.9","(6.2, -6.0, 1.7), (5.4, -6.0, 1.8), (6.4, -13.0, 1.7), (6.2, -27.0, 1.8), (28.9"),
 ("(26.9, -6.0, 35.3, N), (7.3, -13.0, 1.6, S), (27.0, -20.0, 35.3, N), (7.2, -27.0, 1.6, S)]","(26.9, -6.0, 35.3, N), (8.6, -13.0, 1.6, S), (26.4, -20.0, 35.3, N), (8.6, -27.0, 1.6, S)]"),
 ("(5.4, -13.0, 1.5), (27.6, -27.0, 35.4), (22.6, -46.0, 35.4)]","(5.4, -13.0, 1.5), (26.3, -27.0, 35.4), (22.6, -46.0, 35.4)]"),
 ("(22.3, -13.0, 31.3), (22.3, -20.0, 31.3), (8.4","(22.3, -13.0, 31.3), (21.2, -20.0, 31.3), (8.4"),
 ("(7.4, -6.0, 1.6, S), (7.6, -13.0, 1.6, S), (7.4, -27.0, 1.6, S)]","(8.6, -6.0, 1.6, S), (8.6, -13.0, 1.6, S), (8.6, -27.0, 1.6, S)]"),
])
edit(R+'world/goods/mill.rs', [
 ("m.b(x, y - 5.0, 1.2, 4.0, 2.8, 0.5, if (n + i * 7) % 5 == 3","m.b(x, y - 3.7, 1.2, 4.0, 2.8, 0.5, if (n + i * 7) % 5 == 3"),
 ("y - 5.4 - long, 1.8, 0.9, long, 0.2, \"rust_plate\"","y - 3.9 - long, 1.8, 0.9, long, 0.2, \"rust_plate\""),
 ("    m.quick(Motion::Flicker { on: 0.965 }, [-2.6, y + 4.0, 6.4], |m| m.glow(-2.6, y + 0.8, 6.4, 16.0, 7.2, 0.5, \"screen\", hx(0x7CFF8A)));\n    for i in 0..4 { m.t(-2.6 - 1.6 + (i % 2) as f32 * 1.0, y + 1.8 + i as f32 * 1.5, 6.05, 9.0 - (i * 3 % 5) as f32, 0.6, 0.1, \"plastic\", hx(0x0A2A12)); }\n",
  "    // (and what is written on it goes out with it)\n    m.quick(Motion::Flicker { on: 0.965 }, [-2.6, y + 4.0, 6.4], |m| {\n        m.glow(-2.6, y + 0.8, 6.4, 16.0, 7.2, 0.5, \"screen\", hx(0x7CFF8A));\n        for i in 0..4 { m.t(-2.6 - 1.6 + (i % 2) as f32 * 1.0, y + 1.8 + i as f32 * 1.5, 6.05, 9.0 - (i * 3 % 5) as f32, 0.6, 0.1, \"plastic\", hx(0x0A2A12)); }\n    });\n"),
])
print('applied 9')
