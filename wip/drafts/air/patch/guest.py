# a real android in the first machine of the trial hall, held as the machine holds them (milled.rs)
import sys
B='/home/user/RustandBloom/rust/crates/bloom_godot/src/'
def edit(p, reps):
    s=open(p).read()
    for a,b in reps:
        assert s.count(a)==1,(p,s.count(a),a[:90])
        s=s.replace(a,b)
    return p,s
out=[]
out.append(edit(B+'mill_hall.rs',[
("use crate::mill_air::{Air, Bath, Blocks, Cone, Step, Vent, Works};\n","use crate::mill_air::{Air, Bath, Blocks, Cone, Step, Vent, Works};\nuse crate::milled::{Milled, Pieces};\nuse crate::rig::NpcRig;\nuse bloom_core::anim::expr::Signs;\nuse bloom_core::anim::servo::Make;\nuse bloom_core::anim::{Act, Drive, Stance};\nuse bloom_core::mood::Mood;\n"),
("""/// The hall as it runs.""","""/// Somebody real in one of them, held as it holds them (`milled.rs`). They keep all their limbs: that is for whoever shows one machine by itself.
struct Guest { rig: Gd<NpcRig>, make: Make, pieces: Pieces, new: bool }
impl Guest {
    /// They do what they do for so long, in the grip of it. Where that has got them, for the machine to take its places by.
    fn held(&mut self, held: &bloom_mill::body::Held, room: Affine3A, dt: f32, on: &mut Gd<Node3D>) -> Option<Body> {
        let m = Milled { room, held: held.clone(), ..Default::default() };
        let mut mood = Mood::default();
        mood.add("fear", 0.9);
        let mut r = self.rig.bind_mut();
        let left = self.pieces.hold(&mut r, &m, &self.make, on, self.new);
        let far = |_: f32, _: f32, y: f32| (y - 60.0, Vec3::Y);
        let d = Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: m.held.sees.map(|s| room.transform_point3(s)), mood, signs: Signs { light: 0.3, ..Default::default() }, talk: 0.0,
            hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&left), ground: &far,
        };
        if let Some(a) = &mut r.anim { a.update(dt.max(1e-4), &d); }
        self.new = false;
        self.pieces.body(&r, &room)
    }
    fn show(&mut self, store: &Store) {
        let mut r = self.rig.bind_mut();
        let Some(node) = r.anim.as_ref().and_then(|a| a.node()) else { return };
        r.base_mut().set_transform(conv::xf(&node, 1.0));
        let l = lit::light(&mut Reader::new(store), Vec3::from(node.translation) + Vec3::Y);
        r.light(Vector4::new(l[0], l[1], l[2], l[3]));
        r.show(Some(0.0));
    }
}
/// The hall as it runs."""),
("seed: u64, option: u8 }","seed: u64, option: u8, guest: Option<Guest> }"),
("option: num(\"option\", 0.0) as u8 });","option: num(\"option\", 0.0) as u8, guest: None });"),
("""                m.who = score.held(&rig, &m.pose, &m.frame, &m.who, to).iter().map(|h| fig.pose(h, to)).collect();
""","""                let held = score.held(&rig, &m.pose, &m.frame, &m.who, to);
                m.who = held.iter().map(|h| fig.pose(h, to)).collect();
                if let (Some(g), Some(h)) = (&mut m.guest, held.first()) {
                    if let Some(b) = g.held(h, m.at, dt, on) { m.who[0] = b; }
                }
"""),
("""            m.t = if to > score.long { 0.0 } else { to };""","""            if let Some(g) = &mut m.guest { g.show(store); }
            m.t = if to > score.long { 0.0 } else { to };"""),
("""    /// Where whoever is in the n-th of them""","""    /// Somebody is put into the n-th of them.
    pub fn invite(&mut self, n: usize, rig: Gd<NpcRig>) {
        let make = rig.bind().made_of();
        if let (Some(m), Some(make)) = (self.all.get_mut(n), make) { m.guest = Some(Guest { rig, make, pieces: Pieces::default(), new: true }); }
    }
    /// Where whoever is in the n-th of them"""),
]))
out.append(edit(B+'world.rs',[("""    /// How much of what flies is about just now: hard things, clouds, pools.""","""    /// Somebody is put into the n-th machine there.
    #[func]
    fn hall_guest(&mut self, n: i32, rig: Gd<crate::rig::NpcRig>) {
        if let Some(h) = &mut self.trial { h.invite(n.max(0) as usize, rig); }
    }
    /// How much of what flies is about just now: hard things, clouds, pools."""),]))
G='/home/user/RustandBloom/godot/scripts/studio_hall.gd'
out.append(edit(G,[("""	# time for smoke to get to where it hangs""","""		w.hall_guest(0, folk[0])
	# time for smoke to get to where it hangs"""),
("""		if i == 0:
			var s: Transform3D = w.hall_seat(0)
			r.transform = Transform3D(s.basis, s.origin - s.basis.y * 0.77)
			r.puppet(dt, {"stance": "hang", "mood": {"fear": 0.9}})
		else:
			r.position""","""		# (whoever is in the machine is moved by whoever moves that)
		if i == 0: continue
		else:
			r.position"""),]))
if '--do' in sys.argv:
    for p,s in out: open(p,'w').write(s)
    print('done')
else: print('it would fit')
