# bloom_godot/src/works_ways.rs
P=[
("""/// How something is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mount { Frame, Cup,""","""/// What whoever is being made into something sits at, on their way up the right wall of a great house (`station/cradle.rs`).
const TABLE: &str = "cradle";
/// Which way it stands. It goes with its street end ahead, whichever way the rail goes; but along the right wall, and into its boxes and out of them, it always stands as it does in them: with its side to the hall.
fn table_looks(at: Vec3, yaw: f32) -> f32 {
    if at.x < 34.0 { -std::f32::consts::FRAC_PI_2 } else { yaw - std::f32::consts::FRAC_PI_2 }
}
/// How something is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mount { Frame, /** a table for two, under a trolley */ Table, Cup,"""),
("""    /// it has a node of its own on the way
    laid: bool,
""","""    /// it has a node of its own on the way
    laid: bool,
    /// it is a table; and that as it stands when nothing about it moves, for whoever has so much on them
    table: bool,
    base: Option<(u8, Pose)>,
"""),
("""        let w = net.way(tr);
        let how = mount(w);
        let (at, yaw) = net.stands(tr, s, came);
""","""        let w = net.way(tr);
        // (tables and frames go on the same rails)
        let table = matches!(p.what, What::Table | What::Work);
        if r.table != table {
            self.lets_go(m.floor, r);
            (r.table, r.pose, r.base, r.held, r.frame) = (table, None, None, None, Frame::default());
        }
        let how = if table { Mount::Table } else { mount(w) };
        let (at, yaw) = net.stands(tr, s, came);
        let yaw = if table { table_looks(at, yaw) } else { yaw };
"""),
("""        let (down, high) = match how { Mount::Frame => (MIDDLE, 0.8),""","""        let (down, high) = match how { Mount::Frame => (MIDDLE, 0.8), Mount::Table => (2.0, 1.0),"""),
("""            Mount::Frame => self.hangs(h, m, p, who, r, &room, brakes),
""","""            Mount::Frame => self.hangs(h, m, p, who, r, &room, brakes),
            Mount::Table => self.sits(h, m, p, who, r, &room, brakes),
"""),
("""    /// In a cup on the chain. Whoever is only a head""","""    /// On a table for two, that hangs from its rail by two wires: at its fire end sits what whoever is to become something was, and she stands in a cup at the other and looks at that; or it is laid for the next one. There are
    /// four dozen of them in a house, and each is drawn by itself, as coarsely as it is far off.
    #[allow(clippy::too_many_arguments)]
    fn sits(&mut self, h: &Here, m: &mut Moment, p: &Piece, who: Option<Id>, r: &mut Rider, room: &Affine3A, brakes: f32) {
        let kind = Kind { make: TABLE, variant: 0, house: great::black(h.house), long: 100 };
        // ---- who is at it, how large, and what there is of them
        let (fight, tall, has, on) = who.and_then(|id| m.cast.told(id)).map_or((0.0, 1.65, 0, false), |q| {
            let has = q.make.map_or(Limbs::Torso.bit(), |k| (0..6).filter(|i| k.parts[*i].is_some()).fold(0, |v, i| v | 1 << i));
            let on = q.make.is_some_and(|k| k.on) && has & 1 != 0 && matches!(p.is, Seen::Soul(_));
            (if on { 0.10 + 0.4 * q.mood.get("fear") + 0.5 * q.mood.get("anger") } else { 0.0 }, q.tall.clamp(0.7, 3.2), has, on)
        });
        let held = |sees: Option<Vec3>| cradle::on_the_way(tall, has, fight.clamp(0.0, 0.8), sees);
        let under = Affine3A::from_translation(cradle::under_the_rail());
        if brakes > 0.10 {
            if r.dist < 13.0 { m.heard.push(("arm.mill.carrier_stop", room.translation.into(), 0.22 + brakes, 0.8)); }
            r.swing.knock([-0.22 * brakes.min(1.0), 0.0]);
        }
        if !r.shown {
            self.lets_go(m.floor, r);
            (r.held, r.owed) = (None, 0.0);
            if let Some(id) = who { m.holds(id, h.key(1) | WAY, Milled { room: *room * under, held: held(None), ..Default::default() }); }
            return;
        }
        if r.stand.is_none() {
            let key = self.laid.pop().unwrap_or_else(|| { self.made += 1; WAY | h.no << 32 | 0x4000_0000 | self.made as u64 });
            r.stand = Some(key);
            if let Some(n) = m.floor.node(key) { n.set_visible(true); }
            r.owed = 0.02;
        }
        let Some(key) = r.stand else { return };
        let every = r.every();
        let turn = r.tick % every == 0;
        if turn {
            // (it is three times as heavy as a frame, and hangs by two wires: it hardly swings, and for a long time)
            let (owed, shakes, yaw) = (std::mem::take(&mut r.owed), rough(r), yaw_of(r.at.transform_vector3(Vec3::NEG_Z)));
            r.swing.step(owed, r.at.translation.into(), yaw, 1.8, 0.24, shakes.map(|s| s * 0.4));
        }
        let at = *room * Affine3A::from_quat(leans(&r.swing)) * under;
        let there = m.floor.put_under(key, kind, at, None, light_of(h), m.on, false);
        let Some(rig) = m.floor.rig(key).filter(|_| there) else {
            if let Some(id) = who { m.holds(id, h.key(1) | WAY, Milled { room: at, held: held(None), ..Default::default() }); }
            return;
        };
        if turn || r.pose.is_none() {
            if r.base.as_ref().is_none_or(|b| b.0 != has) {
                let mut q = rig.still();
                cradle::laid_out(&rig, &mut q, tall, has);
                r.base = Some((has, q));
            }
            let pose = r.pose.get_or_insert_with(|| rig.still());
            if let Some((_, b)) = &r.base { pose.clone_from(b); }
            (cradle::MAKE.habit)(&rig, &kind.spec(), pose, &Now { clock: m.clock + (r.seed % 97) as f32, run: r.gone, rate: 1.0, awake: on as u8 as f32, seed: r.seed as u32, ..Default::default() });
            rig.solve_into(pose, &[], &mut r.frame);
            m.floor.pose(key, pose, &r.frame);
        }
        // ---- the lamp in its ring: it goes with whoever it is, and everybody sees by it who that is
        if h.look.power != 0 && r.dist < m.sight.small {
            for (l, k) in rig.lamps.iter().zip(r.pose.iter().flat_map(|p| &p.lamp)) { m.air.lamp(WAY | h.no << 32 | 0xA000_0000 | (p.tok & 0xFFF_FFFF) as u64, (at * r.frame.bones[l.bone as usize]).transform_point3(l.at), l.rgb.map(|c| c * k), l.reach); }
        }
        let Some(id) = who else { return };
        let ear = at.transform_point3(Vec3::from(cradle::CUP) + Vec3::Y * 0.2);
        let sees = if on { self.looks_at(h, m, id, p, r, ear) } else { None };
        if on { self.hears_of_it(h, m, id, r, ear); }
        // (as long as there is nothing else to be seen it is what sits opposite, and that is hers)
        let mut held = held(Some(sees.map_or(Vec3::new(0.52, 1.05, 0.0), |q| at.inverse().transform_point3(q))));
        held.asks = r.wants(m.clock, self.does.get(&p.tok)).filter(|_| on);
        m.holds(id, h.key(1) | WAY, Milled { room: at, held, every, ..Default::default() });
    }

    /// In a cup on the chain. Whoever is only a head"""),
("""laid: false, raw: None,""","""laid: false, table: false, base: None, raw: None,"""),
("""use bloom_mill::body::{Ask, Held, Mask, J};""","""use bloom_mill::body::{Ask, Held, Mask, Part as Limbs, J};"""),
("""use bloom_mill::station::{cup, hanger, picker,""","""use bloom_mill::station::{cradle, cup, hanger, picker,"""),
("""    /// frames that stand ready, and how many there have ever been
    free: Vec<u64>,
""","""    /// frames that stand ready, and tables; and how many there have ever been of both
    free: Vec<u64>,
    laid: Vec<u64>,
"""),
("""            if let Some(n) = floor.node(k) { n.set_visible(false); }
            self.free.push(k);
""","""            if let Some(n) = floor.node(k) { n.set_visible(false); }
            if r.table { self.laid.push(k) } else { self.free.push(k) }
"""),
("""        let how = mount(yard.net.way(r.tr));
        let (lo, hi) = match (how, &p.is) {
""","""        let how = if r.table { Mount::Table } else { mount(yard.net.way(r.tr)) };
        let (lo, hi) = match (how, &p.is) {
            (Mount::Table, Seen::Empty) => (v(-1.10, -3.00, -0.50), v(0.70, -0.95, 0.50)),
"""),
("""        let lean = if matches!(how, Mount::Frame | Mount::Basket | Mount::Tray) { leans(&r.swing) }""","""        let lean = if matches!(how, Mount::Frame | Mount::Table | Mount::Basket | Mount::Tray) { leans(&r.swing) }"""),
("""        let r = self.all.get(&tok).filter(|r| r.beat == self.beat)?;
        let yard = self.yard.as_ref()?;
        (mount(""","""        let r = self.all.get(&tok).filter(|r| r.beat == self.beat && !r.table)?;
        let yard = self.yard.as_ref()?;
        (mount("""),
("""        self.many.hooks = (h.look.power != 0) as u8 as f32;
""",""""""),
("""        if great::is(h.house) { shines(h, m, &(*room * Affine3A::from_quat(leans(&r.swing))), Some(p.tok)); }""","""        if great::is(h.house) { shines(h, m, &(*room * Affine3A::from_quat(leans(&r.swing))), Some(p.tok), self.burns(h, r)); }"""),
("""        let cast = &*m.cast;
        if !self.many.far(key, of, || as_hung(""","""        let cast = &*m.cast;
        let burns = self.burns(h, r);
        self.many.hooks = burns;
        if !self.many.far(key, of, || as_hung("""),
("""if great::is(h.house) { shines(h, m, &world, None); } }
        true
""","""if great::is(h.house) { shines(h, m, &world, None, burns); } }
        true
"""),
("""        let (cast, black) = (&*m.cast, great::black(h.house));
""","""        let (cast, black, burns) = (&*m.cast, great::black(h.house), self.burns(h, r));
        self.many.hooks = burns;
"""),
("""            shines(h, m, &world, None);
""","""            shines(h, m, &world, None, burns);
"""),
("""    /// In a great hall: somebody who has no doll""","""    /// How brightly the lamp at their hook burns, in a great hall. While somebody goes with a wall it is as bright as it can be: from the other side of the hall a row that comes down is the one thing there that moves, and it is faces.
    fn burns(&self, h: &Here, r: &Rider) -> f32 {
        if h.look.power == 0 { return 0.0; }
        if self.yard.as_ref().is_some_and(|y| y.net.way(r.tr).kind == Goes::Drop) { 2.6 } else { 1.0 }
    }
    /// In a great hall: somebody who has no doll"""),
("""under which docket) a lamp.
fn shines(h: &Here, m: &mut Moment, at: &Affine3A, near: Option<Tok>) {
    const HUE: [f32; 3] = [1.0, 0.62, 0.27];
    if h.look.power == 0 { return; }
""","""under which docket) a lamp. `burns`: how brightly.
fn shines(h: &Here, m: &mut Moment, at: &Affine3A, near: Option<Tok>, burns: f32) {
    const HUE: [f32; 3] = [1.0, 0.62, 0.27];
    if burns <= 0.0 { return; }
"""),
("""p, HUE.map(|c| c * 1.2), 2.4),
        None => m.air.cones.push(crate::mill_air::Cone { power: 0.30,""","""p, HUE.map(|c| c * 1.2 * burns.sqrt()), 2.1 + 0.3 * burns),
        None => m.air.cones.push(crate::mill_air::Cone { power: 0.30 * burns,"""),
]
