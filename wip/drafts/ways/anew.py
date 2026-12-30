R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
def edit(p, subs):
    s=open(R+p).read()
    for a,b in subs:
        assert s.count(a)==1, (p, s.count(a), a[:110])
        s=s.replace(a,b,1)
    open(R+p,'w').write(s)
edit('rust/crates/bloom_mill/src/shown.rs', [('''    /// Where somebody was in the last picture: the bottom of their spine, or the end of their neck. In the world.
''','''    /// Nobody has seen it go from where it was to there: it is there, and is not brought from anywhere.
    pub fn is_there(&mut self, what: u64, by: u64, at: Affine3A) {
        self.what.insert(what, Had { by, now: at, from: None, t: 0.0, long: HANDS, beat: self.beat.wrapping_sub(1) });
    }
    /// Where somebody was in the last picture: the bottom of their spine, or the end of their neck. In the world.
'''),('''    /// Whoever has stood in the hall until now, on their own feet, is not on the scales in the next picture: they are taken there from where they stood.
''','''    /// What hung on a peg behind a wall, where nobody saw it, and lies on a tray in the next picture lies there: it does not come flying through the room.
    #[test]
    fn what_nobody_has_seen_go_does_not_fly() {
        let (mut h, dt) = (Hands::default(), 1.0 / 60.0);
        let (peg, tray) = (Affine3A::from_translation(Vec3::new(3.0, 2.2, 0.0)), Affine3A::from_translation(Vec3::new(0.0, 1.0, 0.7)));
        h.turns();
        assert_eq!(h.goes(9, 1, peg, dt), peg);
        // (seen, it goes there; and unseen it is there)
        h.turns();
        assert!(Vec3::from(h.goes(9, 2, tray, dt).translation).distance(peg.translation.into()) < 0.1);
        h.turns();
        h.is_there(9, 1, peg);
        assert_eq!(h.goes(9, 1, peg, dt), peg);
        h.turns();
        h.is_there(9, 2, tray);
        assert_eq!(h.goes(9, 2, tray, dt), tray);
    }
    /// Whoever has stood in the hall until now, on their own feet, is not on the scales in the next picture: they are taken there from where they stood.
''')])
edit('rust/crates/bloom_godot/src/works.rs', [('''    /// Where it lay in the last picture, whoever had it then.
''','''    /// It is there from now on, as far as `by` is concerned, and nobody has seen it go there from wherever it was: it is not brought.
    pub fn appears(&mut self, h: &Here, p: &Piece, by: u64, at: Affine3A) {
        self.hands.is_there(h.key(p.tok), by, at);
    }
    /// Where it lay in the last picture, whoever had it then.
''')])
edit('rust/crates/bloom_godot/src/works_ways.rs', [('''        let Some(was) = r.raw.replace(to) else { return };
        if was.distance(to) < Picker::SLIPS || !r.shown || r.dist > 22.0 || r.asks.is_some() || !self.in_reach(was) || !self.in_reach(to) { return; }
''','''        let Some(was) = r.raw.replace(to) else { return };
        if was.distance(to) < Picker::SLIPS { return; }
        // (where it was nobody could see it: then nobody sees it come)
        if !r.shown { (r.anew, r.asks) = (true, None); return; }
        if r.dist > 22.0 || r.asks.is_some() || !self.in_reach(was) || !self.in_reach(to) { return; }
'''),('''                m.lies(h, p, h.key(3) | WAY, h.room * at);
''','''                if std::mem::take(&mut r.anew) { m.appears(h, p, h.key(3) | WAY, h.room * at); }
                m.lies(h, p, h.key(3) | WAY, h.room * at);
'''),('''        m.lies(h, p, h.key(5) | WAY, to);
        // (it is there: a few times a second will do from now on)
''','''        if std::mem::take(&mut r.anew) { m.appears(h, p, h.key(5) | WAY, to); }
        m.lies(h, p, h.key(5) | WAY, to);
        // (it is there: a few times a second will do from now on)
''')])
edit('rust/crates/bloom_godot/src/works_hand.rs', [('''"lot" => p.plate.lot as i64, "letter" => p.plate.letter.letter().to_string().as_str(), "town" => h.lot.0 as i64, "house" => h.lot.1 as i64,
''','''"lot" => p.plate.lot as i64, "letter" => p.plate.letter.letter().to_string().as_str(), "town" => h.lot.0 as i64, "house" => h.lot.1 as i64, "seen" => id != 0 && cast.is_seen(id),
'''),('''`lot`, `letter`, `lump`, by which it could be asked for.
''','''`lot`, `letter`, `lump`, by which it could be asked for; `seen`: they are in the picture, by themselves or as one of many.
''')])
edit('godot/scripts/drill_mill.gd', [('''		_black = w.exhibits().size() > 0 and int(game.args.get("culture", "2")) == 3
''','''		_black = w.exhibits().size() > 0 and int(game.args.get("culture", "2")) == 3
	elif w.works_there().is_empty():
		# (one has been somewhere else meanwhile)
		w.player_at(_house["entry"] + Vector3(0, 0.6, 0))
		d._check("one is back there", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return not w.works_there().is_empty() and w.frame(0.0, game.player.cam.global_position) == 0, 400.0))
''')])
