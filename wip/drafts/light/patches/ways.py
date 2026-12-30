P=[
("""        let of = works_many::Place { no: 2000 + no as u32, lo: q.lo - Vec3::Y * 2.4, hi: q.hi, mid: -MIDDLE };""","""        // (a great hall is one room: whoever has fallen in it is on another way a moment later, and still one of the same dozen)
        let of = works_many::Place { no: if great::is(h.house) { 2999 } else { 2000 + no as u32 }, lo: q.lo - Vec3::Y * 2.4, hi: q.hi, mid: -MIDDLE };"""),
("""&shows, &mut |p| round_it(r, p), m.floor, m.on));""","""&shows, &mut |p| round_it(r, p), light_of(h), m.floor, m.on));"""),
("""                if !m.floor.put_in(key, p.kind, h.room, Some((p.lo, p.hi)), m.on, false) { continue; }""","""                let hall = light_of(h);
                if !m.floor.put_under(key, p.kind, h.room, Some((p.lo, p.hi)), hall, m.on, false) { continue; }"""),
("""                let r = &mut Reader::new(m.store);
                q.lit = 0;
                m.floor.light(key, &mut |p| round_it(r, p));
            }""","""                q.lit = 0;
                if hall.is_none() { let r = &mut Reader::new(m.store); m.floor.light(key, &mut |p| round_it(r, p)); }
            }"""),
("""            if q.up && q.shown && i == self.beat as usize % self.parts.len().max(1) {""","""            if q.up && q.shown && i == self.beat as usize % self.parts.len().max(1) && light_of(h).is_none() {"""),
("""        match how {
            Mount::Frame => self.hangs(h, m, p, who, r, &room, dt, brakes),""","""        if how == Mount::Frame && who.is_some() { m.air.passes(room.transform_point3(Vec3::NEG_Y * MIDDLE)); }
        match how {
            Mount::Frame => self.hangs(h, m, p, who, r, &room, dt, brakes),"""),
]
