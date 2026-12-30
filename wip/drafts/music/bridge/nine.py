C='/tmp/claude-0/s/988394540130/scratchpad/copy/music/'
def edit(p, subs):
    s=open(p).read()
    for a,b in subs:
        assert a in s, (p, a[:140])
        assert s.count(a)==1, (p, s.count(a), a[:80])
        s=s.replace(a,b,1)
    open(p,'w').write(s)
edit(C+'rust/crates/bloom_godot/src/mill_band.rs',[
 ("""        // (the two great ones are numbered one after the other, as those of the towns are: `civ/own/machina.rs`)
        let great = !matches!(arch, machina::RECYCLER | machina::RECLAIM_YARD);
        if !great && !towns { return None; }
        let black = if great { arch % 2 == 0 } else { arch == machina::RECLAIM_YARD };
""","""        let house = great::house_of(arch);
        let (great, black) = (is_great(house), house & 1 == 1);
        if !great && !towns { return None; }
"""),
 ("use bloom_core::civ::own::machina;\n","use bloom_core::civ::own::great;\n"),
])
edit(C+'godot/scripts/drill_band.gd',[
 ("""## Before which machines one stands, from above. (One of each sort is enough.)
const BEFORE := ["tally", "porter", "locks", "strip", "interview", "undoer", "header", "exam", "drain", "lamps", "unwind", "graft", "copyist", "cuber", "jaws", "furnace", "ladle"]
""","""## Before which machines one stands, from above. (One of each sort is enough.) The second row is only in a great house.
const BEFORE := ["tally", "porter", "locks", "strip", "interview", "undoer", "header", "exam", "drain", "lamps", "unwind", "graft", "copyist", "cuber", "jaws", "furnace", "ladle",
	"pickup", "round", "saddler", "husk", "parlour", "harp", "crossing", "last", "rasp", "two", "control", "hat"]
"""),
 ("""	for n in ["recycling centre", "reclamation yard"]:""","""	for n in ["great reclamation works", "great reclamation yard", "recycling centre", "reclamation yard"]:"""),
 ("""	print("band: %-22s %-8s phrase %4d beat %8.1f, %+.3f s beside it; %2d hang near, %d blows to come | %s" % [what,""","""	print("band: %-22s %-8s phrase %4d beat %8.1f, %+.3f s beside it, %d pictures a second; %2d hang near, %d blows to come | %s" % [what,"""),
 ("""t["beat"], t["off"], t["sings"],""","""t["beat"], t["off"], Engine.get_frames_per_second(), t["sings"],"""),
])
print('done')
