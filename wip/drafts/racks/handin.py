#!/usr/bin/env python3
# puts my machines into the tree, and with them the few lines in files that are not mine. Says what it did. handin.py rack frame ..
import sys, os
T='/home/user/RustandBloom/rust/crates/'; P='/tmp/claude-0/s/988394540130/scratchpad/mill/racks/'
which=sys.argv[1:]
def do(f, pairs):
    s=open(T+f).read(); was=s
    for name, mark, old, new in pairs:
        if mark in s: continue
        if s.count(old)!=1: print(f"!! {f}: {name}: {s.count(old)} places for it"); continue
        s=s.replace(old,new,1); print(f"   {f}: {name}")
    if s!=was: open(T+f,'w').write(s)
# ---- first whoever makes a `Mind` of all its parts
do('bloom_core/src/life/doing.rs', [
 ('mind_of','gaze: None,\n        ..Default::default()\n', "        gaze: None,\n    }\n", "        gaze: None,\n        ..Default::default()\n    }\n"),
 ('ticket','// (and what stands on the ticket under them)', "        mind_of(&self.puppet(a), mute, a.lay.as_ref().map_or(berths::HEAD, |l| l.size))\n",
  "        // (and what stands on the ticket under them)\n        let tag = self.heads.busy.tickets.get(&a.id).copied().or_else(|| self.soc.p(a.id).droid.as_ref().and_then(|d| d.price)).unwrap_or(0.0);\n        Mind { tag, ..mind_of(&self.puppet(a), mute, a.lay.as_ref().map_or(berths::HEAD, |l| l.size)) }\n"),
])
do('bloom_mill/src/station/mod.rs', [
 ('Mind: tag, since, stare','pub tag: f32', "    /// what it looks at, in the machine's own room\n    pub gaze: Option<Vec3>,\n}", "    /// what it looks at, in the machine's own room\n    pub gaze: Option<Vec3>,\n    // ---- where a machine has several places, each has clocks of its own (`Clocks` is of all of them together)\n    /// the number that hangs under it: what it costs, what it is entered as\n    pub tag: f32,\n    /// seconds since somebody was put into this place, or since whoever was there was taken; 0: longer ago than anybody remembers\n    pub since: f32,\n    /// seconds since eyes have rested on this face; below nought, since they left it\n    pub stare: f32,\n}"),
])
do('bloom_mill/src/station/throat.rs', [
 ('meanwhile: price','"price" if', '        "wake" => m.on = t >= when(&|d| d == Deed::Wake),\n', '''        "wake" => m.on = t >= when(&|d| d == Deed::Wake),
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
        "price" if j.mind.tag > 0.0 => m.tag = if t < when(&|d| d == Deed::Serve(0)) { j.mind.tag } else { j.much },
'''),
])
do('bloom_mill/src/station/throat.rs', [
 ('again','"again" if make.id == "frame"', '        // (what stands on the ticket under somebody: the old figure, until the new one is there)\n', '''        // (the drum beside a waking frame counts on when it goes dark, and not before)
        "again" if make.id == "frame" => if t < when(&|d| d == Deed::Quiet) { now.state = (now.state - [1.0, 10.0, 100.0][j.place.min(2) as usize]).max(0.0) },
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
'''),
])
do('bloom_mill/examples/mill.rs', [
 ('list','let at = |i: usize|', "    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);\n", '''    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.split(',').next()).and_then(|v| v.parse().ok()).unwrap_or(d);
    // (a word with several numbers has one for each place)
    let at = |i: usize| { let o = &o; move |k: &str, d: f32| -> f32 { o.get(k).and_then(|v| v.split(',').nth(i).or(v.split(',').last())).and_then(|v| v.parse().ok()).unwrap_or(d) } };
'''),
 ('mind','tag: n("tag"', "    Mind { there: n(\"there\", 1.0) > 0.5,", "    Mind { tag: n(\"tag\", 240.0), since: n(\"since\", 0.0), stare: n(\"stared\", 0.0), there: n(\"there\", 1.0) > 0.5,"),
 ('seen','seated.len() > i && st.now.heads[i].there', "        let Some(b) = seated.get(i) else { continue };\n", "        let Some(b) = seated.get(i) else { continue };\n        // (a place where nobody is)\n        if !(seated.len() > i && st.now.heads[i].there) && !(st.score.is_some() && st.job.place as usize == i) { continue; }\n"),
 ('minds','*h = mind(&at(i));', "*h = mind(&n); (h.size", "*h = mind(&at(i)); (h.size"),
])
# ---- the machines, and their lines in the tables
for m in which:
    f=f'bloom_mill/src/station/head_{m}.rs'
    s=open(P+f.replace('bloom_mill/','')).read()
    if not os.path.exists(T+f) or open(T+f).read()!=s: open(T+f,'w').write(s); print("   put",f)
p=T+'bloom_mill/src/station/mod.rs'; s=open(p).read(); was=s
for m in which:
    if f'pub mod head_{m};' not in s: s=s.replace('pub mod head_till;\n',f'pub mod head_till;\npub mod head_{m};\n',1); print('   mod',m)
    if f'head_{m}::MAKE' not in s: s=s.replace('head_till::MAKE,',f'head_till::MAKE, head_{m}::MAKE,',1); print('   ALL',m)
    if f'("{m}", head_{m}::LINES)' not in s: s=s.replace('    ("forge", forge::LINES),\n',f'    ("forge", forge::LINES),\n    ("{m}", head_{m}::LINES),\n',1); print('   SAID',m)
if s!=was: open(p,'w').write(s)
# ---- and whoever draws it: a clock for each place
do('bloom_godot/src/heads.rs', [
 ('two clocks for each place','/// and each of its places by itself', "    clocks: Clocks,\n    running: Option<Running>,\n", "    clocks: Clocks,\n    /// and each of its places by itself: since when eyes have rested on that face, and since when somebody has been in it, or nobody (0: longer ago than anybody remembers)\n    stares: [f32; 6],\n    sits: [f32; 6],\n    running: Option<Running>,\n"),
 ('as they begin','stares: [-999.0; 6]', "clocks: Clocks::default(), running: None,", "clocks: Clocks::default(), stares: [-999.0; 6], sits: [0.0; 6], running: None,"),
 ('eyes on each face','let rests = |s: &(Id, Affine3A, Mask)|', "            let stared = o.seats.iter().flatten().any(|s| {\n", "            let rests = |s: &(Id, Affine3A, Mask)| {\n"),
 ('eyes on any','o.seats.iter().flatten().any(rests)', "|| cast.looked_at(face, 5.0, s.0)\n            });\n", "|| cast.looked_at(face, 5.0, s.0)\n            };\n            let stared = o.seats.iter().flatten().any(rests);\n            let each: [bool; 6] = std::array::from_fn(|i| o.seats[i].as_ref().is_some_and(rests));\n"),
 ('they tick','for (c, on) in o.stares.iter_mut().zip(each)', "            tick(&mut o.clocks.stare, stared);\n", "            tick(&mut o.clocks.stare, stared);\n            for (c, on) in o.stares.iter_mut().zip(each) { tick(c, on) }\n"),
 ('somebody came, or went','self.sits[i] = 1e-3', "        self.heads = now;\n", "        for i in 0..6 {\n            if self.met && self.heads[i].map(|h| h.id) != now[i].map(|h| h.id) { self.sits[i] = 1e-3 } else if self.sits[i] > 0.0 { self.sits[i] += dt }\n        }\n        self.heads = now;\n"),
 ('and it is told','(m.stare, m.since) = (self.stares[i], self.sits[i])', "                *m = Mind { gaze: cast.gaze(h.id).map(|g| back.transform_point3(g)), ..h.mind };\n            }\n        }\n", "                *m = Mind { gaze: cast.gaze(h.id).map(|g| back.transform_point3(g)), ..h.mind };\n            }\n        }\n        for (i, m) in now.heads.iter_mut().enumerate() { (m.stare, m.since) = (self.stares[i], self.sits[i]) }\n"),
]) if '--bridge' in os.environ.get('WITH','') else None
