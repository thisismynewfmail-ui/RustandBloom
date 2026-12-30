R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
def edit(p, subs):
    s=open(R+p).read()
    for a,b in subs:
        assert s.count(a)>=1, (p, a[:100])
        s=s.replace(a,b,1)
    open(R+p,'w').write(s)
edit('bloom_mill/src/shown.rs', [('''    /// Nobody has them in this picture, and they are where they were in the last one.
''','''    /// Has anything had them lately?
    pub fn knows(&self, id: u32) -> bool {
        self.who.contains_key(&id)
    }
    /// They are on their own feet yet, and the bottom of their spine is there, in the world: whatever takes hold of them now takes them from where they stand.
    pub fn stood(&mut self, id: u32, seat: Affine3A) {
        let beat = self.beat.wrapping_sub(1);
        self.who.entry(id).or_insert_with(|| Had { by: 0, now: Grip { seat, neck: false, pins: vec![] }, from: None, t: 0.0, long: HANDS, beat });
    }
    /// Nobody has them in this picture, and they are where they were in the last one.
''')])
edit('bloom_godot/src/works.rs', [('''        let head = m.off.iter().find(|p| p.0 == Part::Head).map(|p| p.1);
        // (stations are asked first: whoever has been taken from the rail is not on the rail any more, whatever that says)
''','''        let head = m.off.iter().find(|p| p.0 == Part::Head).map(|p| p.1);
        // (whoever has only just been called has stood in the hall until now, on their own feet)
        if !self.hands.knows(id) { if let Some(seat) = self.cast.on_their_feet(id) { self.hands.stood(id, seat); } }
        // (stations are asked first: whoever has been taken from the rail is not on the rail any more, whatever that says)
''')])
edit('bloom_godot/src/cast.rs', [('''    /// Does one see them just now, by themselves or among many?
''','''    /// Where the bottom of somebody's spine is who stands on their own feet just now, and which way they look, in the world: for whatever takes hold of them next. Nothing, of whoever is not to be
    /// seen, or lies there.
    pub(crate) fn on_their_feet(&self, id: Id) -> Option<Affine3A> {
        let d = self.dolls.get(&id).filter(|d| d.age > 4 && !d.hidden && !d.lies() && d.born.is_none())?;
        let rig = d.rig.bind();
        let up = rig.anim.as_ref()?.frames.pos(bloom_core::body::skeleton::B::Pelvis) / bloom_core::body::shape::PX;
        Some(Affine3A::from_rotation_translation(Quat::from_rotation_y(d.yaw), d.node.transform_point3(up)))
    }
    /// Does one see them just now, by themselves or among many?
''')])
edit('bloom_godot/src/works_ways.rs', [('''        let at = r.soft.step(m.dt, &Affine3A::from_rotation_translation(turn, at), speed.abs() * m.dt * 1.8 + 0.01);
''','''        // (if somebody has the world go faster than the picture, it goes farther from one to the next)
        let at = r.soft.step(m.dt, &Affine3A::from_rotation_translation(turn, at), speed.abs() * m.dt * h.pace.clamp(1.0, 40.0) * 1.8 + 0.01);
'''),('''            if r.held.take().is_some() { m.gone(h, p); }
            r.drawn = None;
            return;
''','''            if r.held.take().is_some() { m.gone(h, p); }
            r.drawn = limb.then_some(at * own);
            return;
''')])
