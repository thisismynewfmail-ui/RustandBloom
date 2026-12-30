P=[
("""        if who.is_some_and(|id| m.cast.is_taken(id)) || who.is_none() && !matches!(p.is, Seen::Empty) { return false; }
""","""        if who.is_some_and(|id| m.cast.is_taken(id)) || who.is_none() && !matches!(p.is, Seen::Empty) { return false; }
        if let Some(id) = who.filter(|id| great::is(h.house) && !m.cast.has_doll(*id)) { return self.needs_no_doll(h, m, id, r); }
"""),
("""    // ------------------------------------------------------------- for the hand (`works_hand.rs`)
""","""    /// In a great hall: somebody who has no doll (`great_far.rs`). As long as they are far off they do not get one, and are one of a dozen as soon as whoever makes them is through; when they come near they are that still
    /// until their doll is there. (For some seconds after one has come in there is nobody in their place: that is why the first sight of such a hall is behind a door.)
    fn needs_no_doll(&mut self, h: &Here, m: &mut Moment, id: Id, r: &Rider) -> bool {
        if r.dist > works_many::HUNG_NEAR { m.cast.spare.insert(id); }
        let Some(k) = m.cast.made_as(id) else { return true };
        let at = r.at * Affine3A::from_quat(leans(&r.swing));
        let mid = Vec3::from(at.translation);
        let of = works_many::Place { no: 2999, lo: mid - 4.0, hi: mid + 4.0, mid: -MIDDLE };
        let (cast, black) = (&*m.cast, great::black(h.house));
        if self.many.far(mix(k ^ (id as u64) << 32 ^ 0xF4A3), of, || as_due(cast, id, black), &at, m.floor) { m.cast.many.insert(id, h.room * at); }
        true
    }

    // ------------------------------------------------------------- for the hand (`works_hand.rs`)
"""),
("""            // (nobody sees them: they hang there, and that is all)
            self.lets_go(m.floor, r);
            r.held = None;
            r.owed = 0.0;
            let Some(id) = who else { return };""","""            // (nobody sees them: they hang there, and that is all)
            self.lets_go(m.floor, r);
            r.held = None;
            r.owed = 0.0;
            let Some(id) = who else { return };
            if great::is(h.house) && r.dist > works_many::HUNG_NEAR { m.cast.spare.insert(id); }"""),
("""use crate::works_many::{self, as_drawn, as_hung, Look, Many};""","""use crate::works_many::{self, as_drawn, as_due, as_hung, Look, Many};"""),
]
