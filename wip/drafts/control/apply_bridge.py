#!/usr/bin/env python3
"""apply_bridge.py <root of a copy>: my hooks in the picture, in the scripts, and where a machine or a page has to be named."""
import sys,re
R=sys.argv[1]; G=R+'/rust/crates/bloom_godot/src/'; bad=0
def ed(p,pairs):
    global bad
    t=open(p).read(); ok=True
    for a,b in pairs:
        n=t.count(a)
        if b in t: continue
        if n!=1:
            print('NOT:',p.split('/')[-1],n,repr(a[:120])); ok=False; bad+=1; continue
        t=t.replace(a,b)
    if ok: open(p,'w').write(t)
ed(G+'lib.rs',[('mod works;\n','mod works;\nmod works_beam;\nmod works_board;\n'),('mod works_trial;\n','mod works_trial;\nmod works_tubes;\n')])
ed(G+'works.rs',[
 ('beat: if great::is(h.house) { crate::great_shade::beat(h) } else { 0.0 }, ..Default::default()\n        };','beat: if great::is(h.house) { crate::great_shade::beat(h) } else { 0.0 },\n            // (the desk from which all of it is run knows how all of it stands)\n            show: if s.is_some_and(|s| s.id == "control") { h.look.desk.as_ref().map_or([0; 4], |d| d.told) } else { [0; 4] }, ..Default::default()\n        };'),
 ('    glass: Glass,\n','    glass: Glass,\n    /// the glasses in the cabin over the middle of its hall, and the lamp on the roof of that\n    tubes: Tubes,\n    beam: Beam,\n'),
 ('glass: Glass::default()','glass: Glass::default(), tubes: Tubes::default(), beam: Beam::default()'),
 ('                h.glass = glass;\n','                h.glass = glass;\n                let mut tubes = std::mem::take(&mut h.tubes);\n                tubes.show(&h.here(), g, &mut m);\n                h.tubes = tubes;\n                let mut beam = std::mem::take(&mut h.beam);\n                beam.show(&h.here(), g, picked.filter(|p| p.0 == h.lot).map(|p| p.1), &mut m);\n                h.beam = beam;\n'),
 ('        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, easy, .. } = self;\n        let Some(w) = writer else { return };','        let picked = self.picked;\n        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, easy, .. } = self;\n        let Some(w) = writer else { return };'),
 ('    /// in a works to try things in: where everybody was in the last picture (`tells`)\n','    /// what somebody has picked out on the tube of a master desk, and in which house (`works_beam.rs`)\n    pub picked: Option<((u16, u16), crate::works_beam::Picked)>,\n    /// in a works to try things in: where everybody was in the last picture (`tells`)\n'),
 ('use crate::great_window::Glass;\n','use crate::great_window::Glass;\nuse crate::works_beam::Beam;\nuse crate::works_tubes::Tubes;\n'),
])
ed(G+'great_shade.rs',[('    Pulse::default().at_secs(h.now)\n','    h.look.pulse.at_secs(h.now)\n')])
ed(G+'great_stroke.rs',[('        let out = h.look.power == 0;\n','        // (or somebody at the master desk has thrown the seven levers of the lamps: then everything goes on, and it is dark)\n        let out = h.look.power == 0 || h.look.desk.as_ref().is_some_and(|d| d.dark);\n')])
ed(G+'works_hand.rs',[
 ('            for (id, _) in h.look.stations.iter().flat_map(|s| &s.heads) { somebody(*id, Points::Somebody(*id), &mut best); }\n','''            for (id, _) in h.look.stations.iter().flat_map(|s| &s.heads) { somebody(*id, Points::Somebody(*id), &mut best); }
            // ---- the master desk of a great house: its whole front, from the paper up to the tube; its wheel, and its mains
            if let Some(m) = h.plan.machines.iter().position(|q| q.id == "control").filter(|_| crate::great::is(h.house)) {
                let own = h.room * h.plan.machines[m].at;
                let back = own.inverse();
                for (lo, hi) in control::FRONTS { if let Some(t) = through(back.transform_point3(eye), back.transform_vector3(dir), lo.into(), hi.into()).filter(|t| *t < far(&best)) {
                    let c = std::array::from_fn(|i| own.transform_point3(Vec3::new(if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] })));
                    best = Some(Under { what: Points::Thing(h.lot, FRONT | m as Tok), dist: t, at: eye + dir * t, high: 0.5, side: 0.0, corners: Some(c) });
                } }
            }
'''),
 ('impl Works {\n    /// The first thing or person of a works','''/// How far off a line of sight goes into a box, if it does.
fn through(p: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<f32> {
    let (a, b) = ((lo - p) / d, (hi - p) / d);
    let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
    (near <= far && far > 0.0).then_some(near.max(0.0))
}

impl Works {
    /// The first thing or person of a works'''),
 ('use bloom_core::life::mill::look::{Look, Piece, Seen};\n','use bloom_core::life::mill::control::FRONT;\nuse bloom_core::life::mill::look::{Look, Piece, Seen};\n'),
 ('use bloom_mill::flow::Tok;\n','use bloom_mill::flow::Tok;\nuse bloom_mill::station::control;\n'),
])
ed(G+'play.rs',[
 ('''        let t = self.stage(|st| { st.you.slot = slot; st.takes_it_there(lot, tok) }).unwrap_or(Then::Nothing);
        self.play.act = Some((Act::PickUp, 0.5));
''','''        let t = self.stage(|st| { st.you.slot = slot; st.takes_it_there(lot, tok) }).unwrap_or(Then::Nothing);
        // (whoever stands to a desk picks nothing up)
        if matches!(t, Then::OpenMill { .. }) { return self.then(t); }
        self.play.act = Some((Act::PickUp, 0.5));
'''),
])
t=open(G+'mill_hall.rs').read()
i=t.find('/// On a shelf in the cabin, at the window that looks at the fires:'); j=t.find('// ------------------------------------------------------------------------------------------ the hall as it runs')
new='''/// At the door of the cabin, in glass: one of the two towers, and the old lady over her fires (`bloom_mill::station::control` has made the cases, and between them the two wheels).
pub fn cases() -> Vec<(&'static str, Affine3A, f32)> {
    use bloom_mill::station::control::CASES;
    let Some(q) = bloom_core::civ::own::great::numbers::place(2, "control") else { return vec![] };
    let room = bloom_core::civ::own::mill::numbers::stands((bloom_core::civ::own::great::numbers::WIDE - q.a, q.b), q.y, q.dir);
    CASES.map(|(id, p, k)| (id, room * Affine3A::from_translation(p.into()), k)).to_vec()
}

'''
if new in t: pass
elif i<0 or j<i: print('NOT: cases'); bad+=1
else: open(G+'mill_hall.rs','w').write(t[:i]+new+t[j:])
P=R+'/godot/scripts/'
ed(P+'player.gd',[('	world.player_tell(-cam.global_basis.z if third == 0 else look_dir(), ','	# (whoever has their eye somewhere else looks where they stand: at the tube, and not at the ceiling)\n	world.player_tell(-cam.global_basis.z if third == 0 and not hovering else look_dir(), ')])
ed(P+'ui/works_page.gd',[('	if at == Vector3.ZERO or game.player == null:\n','	# (or their eye is somewhere else: then it is not the body that turns)\n	if at == Vector3.ZERO or game.player == null or game.player.hovering:\n')])
t=open(P+'game.gd').read()
if '"works_control"' not in t:
    a='"works_tally": "res://scripts/ui/works_tally.gd",'
    if t.count(a)!=1: print('NOT: game.gd'); bad+=1
    else: open(P+'game.gd','w').write(t.replace(a,a+' "works_control": "res://scripts/ui/works_control.gd",'))
print('done' if not bad else f'{bad} places are not as they were')
