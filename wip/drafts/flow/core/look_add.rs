
// ---------------------------------------------------------------------------------------- filled in

/// A floor or so above whoever hangs there; from the street nobody sees down to them.
const DEEP: f32 = 13.0;
/// So near to a house one has to be for everything in it to go on at every step, metres; and so far away before it does not any more.
const NEAR: [f32; 2] = [60.0, 90.0];

impl Society {
    /// All that is to be seen of a works just now.
    pub fn look_at(&self, l: Place) -> Option<Look> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let f = &m.works.flow;
        let of = |t: &Token<Cargo>| Piece { tok: t.id, what: t.c.docket.what, is: Seen::of(&t.c.it), plate: Plate::of(&t.c) };
        let piece = |t: Tok| f.get(t).map(of);
        let secs = |a: Ms| a as f32 / 1000.0;
        let stations = g.posts.iter().zip(&f.posts).enumerate().map(|(s, (p, q))| {
            let s = s as St;
            let doing = q.run.as_ref().zip(m.task(s)).and_then(|(r, t)| {
                let slow = t.slow.clamp(0.2, 5.0);
                Some(Doing {
                    option: station::by_id(p.make)?.options.get(t.job.option as usize)?.id,
                    job: t.job,
                    t: secs(r.t) / slow,
                    rate: if f.runs(g, s as usize) && !q.stuck { 1.0 / slow } else { 0.0 },
                    long: secs(r.long) / slow,
                    done: r.done,
                    who: r.toks.iter().map(|t| piece(*t)).collect(),
                    things: r.things.iter().filter_map(|(k, t)| Some((*k, piece(*t)?))).collect(),
                    hands: t.hands,
                    turn: t.job.seed,
                })
            });
            let mut heads: Vec<(u8, Id)> = m.built.iter().filter(|b| b.0 == s).map(|b| (b.1, b.2)).collect();
            heads.sort_unstable();
            let empty = if doing.is_some() { -1.0 } else { self.works.mills.over.get(&(l, s)).map_or(600.0, |t| secs(f.now.saturating_sub(*t))) };
            Station {
                st: s, id: p.id, make: p.make, doing, halt: q.halt, stuck: q.stuck, dark: f.power >> p.circuit & 1 == 0, still: f.still.contains(&p.floor),
                heads: heads.into_iter().map(|h| (h.1, mind_of(self.p(h.1), None))).collect(), state: self.how_full(m, g, s), empty,
            }
        }).collect();
        let ways = g.ways.iter().zip(&f.lanes).enumerate().map(|(t, (w, q))| Way {
            tr: t as Tr, id: w.id.as_str().into(), long: w.um as f32 / 1e6, speed: if f.moves(g, t) { w.mm_s as f32 / 1000.0 } else { 0.0 },
            on: q.q.iter().filter_map(|(t, um)| Some((*um as f32 / 1e6, piece(*t)?))).collect(),
        }).collect();
        let kept = f.toks.iter().filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
        Some(Look {
            lot: l, house: m.house, now: f.now as f64 / 1000.0, stations, ways, kept, power: f.power, still: f.still.clone(), tank: m.tank.map(|g| g as f32 / 1000.0),
            board: [m.quota() as f32 / 1000.0, m.shift.1 as f32 / 1000.0], hooter: secs(f.now.saturating_sub(m.hooter)),
        })
    }
    /// How full a station is, how high its heap, how far up it has risen in it: 0 .. 1 (`Now::state`).
    fn how_full(&self, m: &Mill, g: &Graph, s: St) -> f32 {
        let p = &g.posts[s as usize];
        match p.id {
            "drain" => (m.tank[Bulk::Oil as usize] as f32 / 400_000.0).fract().max(0.12),
            "furnace" => m.works.flow.kept(s).map(|t| t.1.c.docket.grams as f32).sum::<f32>() / 420_000.0,
            "lamps" => (m.tank[Bulk::Charge as usize] as f32 / 40_000.0).min(1.0),
            _ if p.keeps > 0 => m.works.flow.kept(s).count() as f32 / p.keeps as f32,
            _ => 0.0,
        }.clamp(0.0, 1.0)
    }
    /// Which piece of furniture the n-th place on the wall is, for a house that has been put up: whoever hangs there stands in it from now on, like any other head in a rack.
    fn counts_the_racks(&mut self, l: Place) {
        if self.works.mills.racks.contains_key(&l) { return; }
        let Some(g) = self.plan_at(l) else { return };
        let Some(s) = g.find("vault") else { return };
        let (Some(room), Some(house)) = (self.room_of(l, s), self.works.mills.at(l).map(|m| m.house)) else { return };
        let spec = layout(house).machines[s as usize].spec;
        let all = self.places_in(l);
        let v: Vec<Option<berths::Place>> = (0..g.posts[s as usize].keeps).map(|n| {
            let at = Vec3::from((room * station::vault::place(&spec, n)).translation);
            all.iter().filter(|q| q.kind == p::HEAD_SHELF).map(|q| (Vec3::from(q.at).distance(at), q)).filter(|x| x.0 < 0.5).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| *x.1)
        }).collect();
        // (where the house has put up none they hang on the wall all the same)
        self.works.mills.racks.insert(l, v);
        let there: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.kept(s).map(|t| t.1.id).collect());
        for t in there { self.is_there_now(l, t); }
    }
    /// Somebody comes near enough to see what there is.
    pub(in crate::life) fn is_looked_into(&mut self, l: Place) {
        self.counts_the_racks(l);
        self.is_full_of_people(l);
    }
    /// They are under the street, and whoever is asking is not: there is nothing to be seen of them.
    pub(in crate::life) fn is_down_there(&self, id: Id, at: [f32; 3], you: Vec3) -> bool {
        at[1] < you.y - DEEP && self.p(id).put() && self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).is_some_and(|l| self.works.mills.at(l).is_some() && self.land.lot_at(you.x.floor() as i32, you.z.floor() as i32) != Some(l))
    }
}

impl Stage {
    /// Which works the player is in, or before. That one goes on at every step, and it is as full of people as it has always been.
    pub(in crate::life) fn minds_the_mill(&mut self) {
        let was = self.soc.works.mills.watched;
        let you = self.you.pos;
        let far = |s: &Society, l: Place| {
            let Some(q) = s.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map(|q| q.stand) else { return f32::MAX };
            let (w, d) = q.span();
            let out = |a: f32, from: i32, long: i32| (from as f32 - a).max(a - (from + long) as f32).max(0.0);
            out(you.x, q.x, w).hypot(out(you.z, q.z, d))
        };
        let now = if !self.you.here { None } else { self.soc.works.mills.all.iter().map(|m| (m.0, far(&self.soc, m.0))).filter(|x| x.1 < NEAR[(was == Some(x.0)) as usize]).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) };
        self.soc.works.mills.watched = now;
        self.soc.works.mills.eye = now.map(|_| self.you.eye);
        let Some(l) = now else { return };
        if was != now { self.soc.is_looked_into(l); }
        let t = self.soc.clock.t;
        let been = &mut self.soc.works.mills.been;
        match been.iter_mut().find(|b| b.0 == l) { Some(b) => b.1 = t, None => been.push((l, t)) }
    }
    /// Whoever hangs on the Line, or stands in something's hands, is where that is by now.
    pub(in crate::life) fn hangs(&self, a: &mut Live, at: (u32, u32), dt: f32) {
        let Some((to, yaw)) = self.soc.where_on_the_line(at.0, at.1) else { return };
        let d = to - a.pos;
        a.vel = if d.length() < 2.0 { d / dt.max(1e-3) } else { Vec3::ZERO };
        (a.pos, a.yaw, a.anchored) = (to, yaw, true);
    }
}
