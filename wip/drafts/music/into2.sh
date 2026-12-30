#!/bin/bash
# The bridge, out of the workshop and into my copy: after the core.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/music
cp $S/music/bridge/mill_band.rs $C/rust/crates/bloom_godot/src/mill_band.rs
cp $S/music/bridge/works_band.gd $S/music/bridge/drill_band.gd $C/godot/scripts/
python3 - $C <<'P'
import sys, re
C=sys.argv[1]
def edit(p, subs):
    p=C+'/'+p
    s=open(p).read()
    for mark,a,b in subs:
        if mark in s: continue
        assert a in s, (p, a[:120])
        s=s.replace(a,b,1)
    open(p,'w').write(s)
edit('rust/crates/bloom_godot/src/lib.rs',[("mod mill_band;","mod mill_air;\n","mod mill_air;\nmod mill_band;\n")])
edit('rust/crates/bloom_godot/src/works.rs',[("pub(crate) struct AtWork","""// ------------------------------------------------------------------------------------------ for whoever has a hand there (`works_hand.rs`)
impl Works {
""","""/// A machine that has somebody in hand, for whoever has to know what comes down there next (`mill_band.rs`): which station that is, which of its jobs, its score, how far into it it is, how fast that goes, and where it stands.
pub(crate) struct AtWork<'a> {
    pub make: &'static str,
    pub st: u32,
    pub turn: u64,
    pub score: &'a Score,
    pub t: f32,
    pub rate: f32,
    pub at: Vec3,
}

// ------------------------------------------------------------------------------------------ for whoever has a hand there (`works_hand.rs`)
impl Works {
    /// Everything that is at work in the houses that are near.
    pub(crate) fn at_work(&self) -> impl Iterator<Item = AtWork<'_>> + '_ {
        self.houses.iter().flat_map(|h| &h.all).filter_map(|o| o.run.as_ref().map(|r| AtWork { make: o.make.id, st: o.st as u32, turn: r.turn, score: &r.score, t: r.t, rate: o.rate, at: o.mid() }))
    }
""")])
edit('rust/crates/bloom_godot/src/ask.rs',[
 ("fn mill_by(","""    fn mill_near(&self, p: Vec3, open: f32) -> Option<(Vec3, f32, f32)> {
        let l = self.land.as_ref()?;""","""    fn mill_near(&self, p: Vec3, open: f32) -> Option<(Vec3, f32, f32)> {
        self.mill_seen(p, open).map(|m| (m.0, m.1, m.2))
    }
    /// The same from wherever one looks, and which of the kinds of works it is (`civ/own/machina.rs`).
    pub(crate) fn mill_by(&self, p: Vec3) -> Option<(Vec3, f32, f32, u16)> {
        self.mill_seen(p, self.light_at(conv::v3(p)).w)
    }
    fn mill_seen(&self, p: Vec3, open: f32) -> Option<(Vec3, f32, f32, u16)> {
        let l = self.land.as_ref()?;"""),
 ("{ 0.3 }, q.order.arch)","            (mid, mid.distance(p), if out { 0.0 } else if open < 0.25 || p.y < mid.y - 1.5 { 1.0 } else { 0.3 })\n","            (mid, mid.distance(p), if out { 0.0 } else if open < 0.25 || p.y < mid.y - 1.5 { 1.0 } else { 0.3 }, q.order.arch)\n"),
])
edit('godot/scripts/mill_noise.gd',[('_where.get("band", false)','		if near and n.ends_with("heart"):\n','		# (and where a band plays it has the heart, the hum and whoever sings itself: `works_band.gd`)\n		if near and n.ends_with("heart") or _where.get("band", false):\n')])
edit('godot/scripts/sounds.gd',[
 ("works_band.gd",'var arms: Node3D = preload("res://scripts/arms_noise.gd").new()\n','var arms: Node3D = preload("res://scripts/arms_noise.gd").new()\n## the band of the great works, that plays by what happens there: as long as it does nobody else plays\nvar band: Node3D = preload("res://scripts/works_band.gd").new()\n'),
 ("band.game = game",'	add_child(arms)\n','	add_child(arms)\n	band.game = game\n	add_child(band)\n'),
 ('mill["band"]','	arms.mill.place(a.get("mill", {}))\n','	var mill: Dictionary = a.get("mill", {})\n	mill["band"] = band.plays()\n	arms.mill.place(mill)\n'),
 ("	if band.plays():\n		_want","		_want = game.world.score()\n","		_want = game.world.score()\n	if band.plays():\n		_want = \"\"\n"),
])
P
cd $C; git status --short; git diff --stat
