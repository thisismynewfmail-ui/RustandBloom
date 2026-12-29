#!/usr/bin/env python3
# my few lines in files that are not mine: laid over whatever the tree has just now, once
P='/tmp/claude-0/s/988394540130/scratchpad/mill/racks/'
def do(f, pairs):
    s=open(P+f).read(); was=s
    for name, mark, old, new in pairs:
        if mark in s: continue
        if old not in s: print(f"!! {f}: {name}: there is no place for it any more"); continue
        s=s.replace(old,new,1)
    if s!=was: open(P+f,'w').write(s)

do('src/station/mod.rs', [
 ('mind','pub tag: f32', "    /// what it looks at, in the machine's own room\n    pub gaze: Option<Vec3>,\n}", "    /// what it looks at, in the machine's own room\n    pub gaze: Option<Vec3>,\n    // ---- where a machine has several places, each has clocks of its own (`Clocks` is of all of them together)\n    /// the number that hangs under it: what it costs, what it is entered as\n    pub tag: f32,\n    /// seconds since somebody was put into this place, or since whoever was there was taken; 0: longer ago than anybody remembers\n    pub since: f32,\n    /// seconds since eyes have rested on this face; below nought, since they left it\n    pub stare: f32,\n}"),
])
do('src/station/throat.rs', [
 ('meanwhile','"price" if', '        "wake" => m.on = t >= when(&|d| d == Deed::Wake),\n', '''        "wake" => m.on = t >= when(&|d| d == Deed::Wake),
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
        "price" if j.mind.tag > 0.0 => m.tag = if t < when(&|d| d == Deed::Serve(0)) { j.mind.tag } else { j.much },
'''),
])
do('src/station/throat.rs', [
 ('again','"again" if make.id == "frame"', '        // (what stands on the ticket under somebody: the old figure, until the new one is there)\n', '''        // (the drum beside a waking frame counts on when it goes dark, and not before)
        "again" if make.id == "frame" => if t < when(&|d| d == Deed::Quiet) { now.state = (now.state - [1.0, 10.0, 100.0][j.place.min(2) as usize]).max(0.0) },
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
'''),
])
do('examples/mill.rs', [
 ('list','let at = |i: usize|', "    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);\n", '''    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.split(',').next()).and_then(|v| v.parse().ok()).unwrap_or(d);
    // (a word with several numbers has one for each place)
    let at = |i: usize| { let o = &o; move |k: &str, d: f32| -> f32 { o.get(k).and_then(|v| v.split(',').nth(i).or(v.split(',').last())).and_then(|v| v.parse().ok()).unwrap_or(d) } };
'''),
 ('mind','tag: n("tag"', "    Mind { there: n(\"there\", 1.0) > 0.5,", "    Mind { tag: n(\"tag\", 240.0), since: n(\"since\", 0.0), stare: n(\"stared\", 0.0), there: n(\"there\", 1.0) > 0.5,"),
 ('seen','seated.len() > i && st.now.heads[i].there', "        let Some(b) = seated.get(i) else { continue };\n", "        let Some(b) = seated.get(i) else { continue };\n        // (a place where nobody is)\n        if !(seated.len() > i && st.now.heads[i].there) && !(st.score.is_some() && st.job.place as usize == i) { continue; }\n"),
 ('minds','*h = mind(&at(i));', "*h = mind(&n); (h.size", "*h = mind(&at(i)); (h.size"),
])
