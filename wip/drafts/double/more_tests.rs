
    /// As she is, with the crack and with whatever has been filled; or as she was on the day on which she was made, and that costs more; and then the other one is the better of the two.
    #[test]
    fn as_she_was_costs_more_and_is_the_better_one() {
        let (mut s, w, _) = both();
        for kind in [Kind::True, Kind::Gentle, Kind::Knows] {
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let h = &mut s.people[of as usize].droid.as_deref_mut().expect("made").head;
            (h.grade, h.wear, h.holes) = (3, 40, 2);
            let hers = *h;
            assert!(s.copy_price(&Form { mint: true, ..plain(of, kind) }) > s.copy_price(&plain(of, kind)) * 1.1);
            let (_, a) = copied(&mut s, w, owner, plain(of, kind));
            let (_, b) = copied(&mut s, w, owner, Form { mint: true, ..plain(of, kind) });
            let (x, y) = (droid(&s, a).head, droid(&s, b).head);
            assert_eq!((x.grade, x.wear, x.holes, x.mended), (hers.grade, hers.wear, hers.holes, hers.mended), "with the crack");
            assert!((y.grade, y.wear, y.holes) == (5, 0, 0) && y.sound() > hers.sound() && y.same_make(&hers));
        }
        in_order(&s);
    }

    /// It need not be one of theirs. Whoever has brought an empty head with them has it put into that one, and it costs less; and it wakes in that face, and in no other.
    #[test]
    fn she_can_be_put_into_a_head_that_somebody_has_brought() {
        let (mut st, w, _) = visit();
        let at = st.soc.entry(w);
        let of = st.soc.make_android(&Draft { years: 4.0, means: 2.0, ..Draft::new(Class::Nandroid, Role::Servant, w.0, 5) }, at);
        st.soc.give_android(of, PLAYER);
        st.soc.put_android(of, Berth::Free, at);
        let l = Limb { grade: 3, wear: 30, ..Limb::new(Class::Fembot, 1, Seat::Head, 77) };
        let form = Form { into: Some(l), ..plain(of, Kind::Other) };
        assert!(st.soc.copy_price(&form) < st.soc.copy_price(&plain(of, Kind::Other)));
        st.me().coins = 3000.0;
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err_and(|e| e.contains("not got that head")), "one has to have it with one");
        assert!(st.me().bag.add(Stack::part(Lump::from(l))).is_none());
        let no = st.orders_a_copy(PLAYER, w, form).expect("it is signed");
        assert!(st.me().bag.iter().all(|x| x.lump.is_none()), "they have it now");
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.run == Run::Over)).expect("somebody does it");
        let id = st.soc.copying(no).expect("in the book").copy;
        let h = droid(&st.soc, id).head;
        let scar = twin(&st.soc, id).scar;
        assert!((h.class, h.model, h.seed, h.soul) == (l.class, l.model, l.seed, id) && (scar || (h.grade, h.wear) == (l.grade, l.wear)), "{h:?}");
        assert!(st.soc.p(id).name().starts_with(&st.soc.p(of).name()) && as_it_knows(&st.soc, id).is_some_and(|t| t.contains("not hers") || t.contains("not his") || t.contains("not its")));
        in_order(&st.soc);
    }

    /// One of the pads opens, and she need not look any more. She does not forget who that was, and what comes after is easier to bear; and she does not see the ball coming, and jumps more easily. Once it has
    /// been over her there is nothing left that she could jump at.
    #[test]
    fn a_pad_can_be_opened_and_then_she_need_not_look() {
        let (mut s, w, _) = both();
        let h = s.fitters(w)[0];
        let v: Vec<(Id, [Id; 3])> = Class::ALL.into_iter().map(|c| her(&mut s, w, c)).collect();
        let (mut scars, n) = (0, 100);
        for k in 0..n {
            let (of, [_, kind, _]) = v[k % 5];
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| c.beat = Beat::Traced);
            let trust = s.p(of).tie(kind).expect("she knows them").trust;
            let said = s.a_pad_is_opened(no, kind).expect("it opens");
            assert!(said.len() > 6 && s.p(of).tie(kind).expect("still").trust >= trust.min(0.99), "{said}");
            assert!(s.a_pad_is_opened(no, kind).is_err_and(|e| e.contains("open already")));
            scars += s.copying(no).expect("in the book").has_gone_wrong(Ill::Flinched) as usize;
            s.works.copies.clear();
        }
        eprintln!("{scars} of {n} have jumped");
        assert!((5..=28).contains(&scars), "about fifteen in a hundred: {scars}");
        assert!(s.p(v[0].0).memory.iter().any(|m| m.act == Deed::Kind && m.by == v[0].1[1] && m.note.contains("need not look")));
        // ---- when the ball is through with her
        for k in 0..60 {
            let (of, [_, kind, _]) = v[k % 5];
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| c.beat = Beat::Hair);
            s.a_pad_is_opened(no, kind).expect("it opens");
            assert!(!s.copying(no).expect("in the book").has_gone_wrong(Ill::Flinched));
            s.works.copies.clear();
        }
        // ---- and what it is worth to her
        let bears = |s: &mut Society, pad: bool| {
            let (of, _) = v[0];
            (s.people[of as usize].mood, s.people[of as usize].need.safety) = (Mood::default(), 1.0);
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Bench);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| (c.beat, c.pad) = (Beat::Hair, pad));
            s.double_is_at(no, Beat::Painted);
            s.works.copies.clear();
            s.p(of).mood.fear
        };
        let (with, without) = (bears(&mut s, true), bears(&mut s, false));
        assert!(with < without * 0.85, "{with} and {without}");
        // ---- nobody opens anything that is not shut
        let (of, _) = v[1];
        let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Waits);
        assert!(s.a_pad_is_opened(no, 0).is_err_and(|e| e.contains("Nobody holds")));
    }

    /// While there is something on the wire anybody can put a finger on it. She feels that, and says so; and one time in four it breaks, and what was on it just then neither of them has any more.
    #[test]
    fn a_finger_on_the_wire_costs_both_of_them_something() {
        let (mut s, w, _) = both();
        let h = s.fitters(w)[0];
        let (mut broke, n) = (0, 80);
        for k in 0..n {
            let (of, [_, kind, _]) = her(&mut s, w, Class::ALL[k % 5]);
            let had = s.p(of).memory.len();
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            assert!(s.the_wire_is_touched(no, kind).is_err(), "there is nobody at the other end of it");
            let id = s.double_begins(no);
            s.at_that(no, |_, c| c.beat = Beat::Thread);
            (0..5).for_each(|k| s.double_is_given(no, k));
            let said = s.the_wire_is_touched(no, kind).expect("one can always do that");
            assert!(!said.is_empty());
            let snapped = s.copying(no).expect("in the book").has_gone_wrong(Ill::Snapped);
            if snapped {
                broke += 1;
                assert!(s.the_wire_is_touched(no, kind).is_err_and(|e| e.contains("knotted")));
            }
            (5..11).for_each(|k| s.double_is_given(no, k));
            s.double_opens_its_eyes(no);
            let c = s.copying(no).expect("in the book").clone();
            assert_eq!(c.beads.iter().filter(|b| b.lost).count(), snapped as usize);
            assert_eq!((twin(&s, of).gap, twin(&s, id).gap), (snapped, snapped));
            assert!(c.beads[5].lost == snapped && told(&s, of, of) == told(&s, id, of), "it is the same that both of them have not got");
            // (an hour in the first of them may be about nothing that she would remember)
            assert!(!snapped || c.beads[5].act.is_none() || s.p(of).memory.len() == had, "one is new, and one is gone");
            assert!(s.the_wire_is_touched(no, kind).is_err(), "it is over");
            s.works.copies.clear();
            // (there are only so many people in a town whom one could be fond of)
            for i in [of, id] { s.people[i as usize].droid.as_deref_mut().expect("made").owner = 0; }
        }
        eprintln!("{broke} of {n} have broken");
        assert!((8..=34).contains(&broke), "one in four: {broke}");
        in_order(&s);
    }

    /// As soon as there is anybody over there one can take them out, and has as much of her under one's arm as had got there; and she is herself again, on her own feet. That one can be woken as it is, and takes
    /// that day for today. Or it can have the rest of her: any house in which androids are made does that, it does not cost much, and then it is as if nobody had ever stopped.
    #[test]
    fn half_of_it_can_be_taken_away_and_finished() {
        let (mut st, w, y) = visit();
        let at = st.soc.entry(w);
        let make = |st: &mut Stage| {
            let of = st.soc.make_android(&Draft { years: 4.0, means: 2.0, ..Draft::new(Class::Nandroid, Role::Servant, w.0, 5) }, at);
            st.soc.give_android(of, PLAYER);
            st.soc.put_android(of, Berth::Free, at);
            of
        };
        let half = |st: &mut Stage, of: Id| {
            st.me().coins = 3000.0;
            let no = st.orders_a_copy(PLAYER, w, plain(of, Kind::True)).expect("it is signed");
            until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.gone >= 4)).expect("somebody does it");
            // (whatever the clock did in one go: it is not over)
            let c = st.soc.copying(no).expect("in the book").clone();
            assert!(c.opened <= 0.0 && c.copy != 0, "it has gone too fast to see");
            st.soc.put_android(c.copy, Berth::Held(PLAYER), at);
            until(&mut st.soc, 0.3, |s| s.copying(no).is_none()).expect("that is the end of it");
            c.copy
        };
        let of = make(&mut st);
        let id = half(&mut st, of);
        let (a, b) = (droid(&st.soc, of).clone(), droid(&st.soc, id).clone());
        assert!(a.on && a.torso.is_some() && a.owner == PLAYER && a.berth == Berth::Free, "she has what she came on");
        assert!(!b.on && b.owner == PLAYER && b.berth == Berth::Held(PLAYER) && twin(&st.soc, id).upto.is_some() && !st.soc.p(id).memory.is_empty() && st.soc.p(id).memory.len() < st.soc.p(of).memory.len());
        assert!(st.soc.twins_of(of) == [id] && as_it_knows(&st.soc, of).is_some_and(|t| t.contains("stopped before it was done")), "she has seen it come up");
        in_order(&st.soc);
        // ---- it can have the rest
        assert_eq!(st.soc.left_in_the_middle(of), Some(id));
        let o = st.copies_offered(of);
        assert!(o.iter().filter(|o| o.rest.is_some()).map(|o| o.kind).eq([Kind::True]) && o[0].rest.is_some_and(|r| r.0 == id && r.1 < o[0].price[0]));
        let form = Form { rest: id, ..plain(of, Kind::True) };
        st.soc.put_android(id, Berth::Free, [at[0] + 400.0, at[1], at[2]]);
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err_and(|e| e.contains("both here")), "they would have to have both");
        st.soc.put_android(id, Berth::Held(PLAYER), at);
        assert!(!st.soc.has_a_works(y) || st.soc.copy_is_possible(PLAYER, y, &form).is_err(), "in the scrap works they begin with a pot");
        let (n, coins) = (st.soc.people.len(), st.me().coins);
        let no = st.orders_a_copy(PLAYER, w, form).expect("it is signed");
        assert!((coins - st.me().coins - 24.0).abs() < 0.01 && st.soc.being_copied(id).is_some());
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.run == Run::Over)).expect("somebody does it");
        assert!(st.soc.people.len() == n && droid(&st.soc, id).on && twin(&st.soc, id).upto.is_none() && twin(&st.soc, id).kind == Kind::True, "nobody new: it is the same one, and there is nothing missing in it");
        assert!(told(&st.soc, id, of) == told(&st.soc, of, of) || twin(&st.soc, id).gap || st.soc.copying(no).is_some_and(|c| c.has_gone_wrong(Ill::Muddled)), "it has all of it now");
        assert!(st.soc.twins_of(of) == [id] && st.soc.left_in_the_middle(of).is_none() && st.soc.p(id).tie(of).is_some());
        in_order(&st.soc);
        // ---- or somebody wakes it as it is, and then nobody writes over what it has seen since
        let of = make(&mut st);
        let id = half(&mut st, of);
        st.soc.switch_android(id, true, PLAYER);
        assert!(droid(&st.soc, id).on && as_it_knows(&st.soc, id).is_some_and(|t| t.contains("people correct you")));
        let refused = Form { rest: id, ..plain(of, Kind::True) };
        assert!(st.soc.left_in_the_middle(of).is_none() && st.orders_a_copy(PLAYER, w, refused).is_err_and(|e| e.contains("awake since")));
        in_order(&st.soc);
    }

    /// When it is over the light goes out down there, and the table goes round with both of them on it: because somebody has asked for it, or because whoever has the lever has thought of it by themselves. She
    /// has the other one's ticket when they come up, and the other one has hers, her feet, and everybody who was hers.
    #[test]
    fn they_are_turned_round_in_the_dark_down_there() {
        let (mut s, y) = down_there();
        for own_idea in [false, true] {
            let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
            let (name, body) = (s.p(of).name(), droid(&s, of).torso.expect("she is whole").seed);
            s.copying_for(y, owner, Form { mint: true, ..plain(of, Kind::True) }, 90.0, Run::Waits);
            goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 2));
            let no = s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").no;
            if own_idea {
                // (one who enjoys it, and has thrown a coin)
                s.at_that(no, |_, c| { c.cruel = 0.9; if (c.seed & 1 == 0) == c.form.mint { c.seed ^= 1 } });
                assert!(s.copying(no).expect("in the book").has_an_idea());
            } else {
                assert!(s.wants_them_turned(no).is_ok_and(|t| t.contains("the table goes round")) && s.wants_them_turned(no).is_err());
            }
            goes_on(&mut s, y, of, 0.5, |s| s.copying(no).is_some_and(|c| c.run == Run::Over));
            let id = s.copying(no).expect("in the book").copy;
            assert!(s.p(of).name() == name && droid(&s, of).berth.line().is_some() && droid(&s, id).berth.line().is_some(), "both of them sit there still");
            goes_on(&mut s, y, of, 0.5, |s| twin(s, of).swapped);
            assert_eq!((s.p(id).name(), s.p(of).name()), (name.clone(), format!("{name}/2")));
            goes_on(&mut s, y, of, 1.0, |s| [of, id].iter().any(|i| droid(s, *i).torso.is_some()));
            assert!(droid(&s, id).torso.is_some_and(|t| t.seed == body) && droid(&s, of).torso.is_none(), "the one with the ticket has the feet");
            assert!([of, id].iter().all(|i| droid(&s, *i).owner == owner && droid(&s, *i).on && s.p(*i).alive()));
            until_up(&mut s, y, of, no);
            assert!(as_it_knows(&s, of).is_some_and(|t| t.contains("wrong way")) && as_it_knows(&s, id).is_some_and(|t| t.contains("have not said so")));
        }
        in_order(&s);
    }

    /// Down there as well: whoever has paid for it may take the other one out before it has opened its eyes, and she comes up by herself, and has what she came on.
    #[test]
    fn half_of_it_can_be_taken_out_of_the_works() {
        let (mut s, y) = down_there();
        s.people[PLAYER as usize].died = None;
        let (of, _) = her(&mut s, y, Class::Nandroid);
        s.give_android(of, PLAYER);
        s.copying_for(y, PLAYER, plain(of, Kind::True), 0.0, Run::Waits);
        goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 3));
        let (c, at) = (s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").clone(), s.entry(y));
        assert!(c.opened <= 0.0 && c.copy != 0);
        s.put_android(c.copy, Berth::Held(PLAYER), at);
        goes_on(&mut s, y, of, 1.0, |s| droid(s, of).torso.is_some());
        until_up(&mut s, y, of, c.no);
        let (a, b) = (droid(&s, of), droid(&s, c.copy));
        assert!(a.on && a.owner == PLAYER && a.berth == Berth::Free && s.is_in(of, y), "{}", how_it_stands(&s, y, of));
        assert!(!b.on && b.owner == PLAYER && b.berth == Berth::Held(PLAYER) && twin(&s, c.copy).upto.is_some());
        let m = s.works.mills.at(y).expect("a works");
        assert!(m.orders.iter().all(|o| o.by != PLAYER) && m.token_of(of).is_none() && m.token_of(c.copy).is_none(), "and nobody begins with it again: {}", how_it_stands(&s, y, of));
        assert_eq!(s.left_in_the_middle(of), Some(c.copy));
        in_order(&s);
    }

    /// The world is written down while the two of them sit there and it is half done, and is opened again; and they come up all the same, and are who they would have been.
    #[test]
    fn a_works_can_be_saved_in_the_middle_of_it() {
        let end = |saved: bool| {
            let (mut s, y) = down_there();
            let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
            s.copying_for(y, owner, Form { mint: true, ..plain(of, Kind::True) }, 90.0, Run::Waits);
            goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 4));
            let c = s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").clone();
            if saved {
                let works = serde_json::to_string(&s.works).expect("written");
                let (a, b) = (serde_json::to_string(s.p(of)).expect("written"), serde_json::to_string(s.p(c.copy)).expect("written"));
                s.works = serde_json::from_str(&works).expect("read");
                (s.people[of as usize], s.people[c.copy as usize]) = (serde_json::from_str(&a).expect("read"), serde_json::from_str(&b).expect("read"));
                s.works.mills.fitted = true;
                let c = s.copying(c.no).expect("in the book");
                assert!(c.gone >= 4 && c.run == Run::Works && c.station && c.left.is_some(), "{c:?}");
            }
            goes_on(&mut s, y, of, 1.0, |s| [of, c.copy].iter().any(|i| droid(s, *i).torso.is_some()));
            until_up(&mut s, y, of, c.no);
            in_order(&s);
            assert!(droid(&s, of).torso.is_some() && droid(&s, of).on && droid(&s, c.copy).on && droid(&s, c.copy).owner == owner && twin(&s, c.copy).upto.is_none());
            (told(&s, c.copy, of), s.p(c.copy).name(), droid(&s, c.copy).head.seed, droid(&s, c.copy).head.grade)
        };
        let (a, b) = (end(true), end(false));
        assert_eq!((a.1, a.2, a.3), (b.1, b.2, b.3));
        // (a second or two may have gone by between the two of them)
        assert_eq!(a.0.iter().map(|m| (m.0, m.1, m.2)).collect::<Vec<_>>(), b.0.iter().map(|m| (m.0, m.1, m.2)).collect::<Vec<_>>());
    }

    /// It may take a name that is only its own, on some night or other, when it has been about for some days; and she is relieved, or she is not.
    #[test]
    fn it_may_take_a_name_of_its_own() {
        let (mut s, w, _) = both();
        let mut named = 0;
        for c in Class::ALL {
            let (of, [owner, ..]) = her(&mut s, w, c);
            let (_, id) = copied(&mut s, w, owner, plain(of, Kind::True));
            let was = s.p(id).given.clone();
            s.clock.t += DAY;
            s.a_night_as_two(id);
            assert_eq!(s.p(id).given, was, "not on the first of them");
            for _ in 0..200 {
                s.clock.t += DAY;
                s.a_night_as_two(id);
                if twin(&s, id).named { break }
            }
            if twin(&s, id).named {
                named += 1;
                assert!(s.p(id).given != was && s.p(of).given == was && s.p(id).journal.iter().any(|n| n.text.contains("is taken")) && s.p(of).journal.iter().any(|n| n.text.contains(&s.p(id).given)));
                assert!(as_it_knows(&s, id).is_some_and(|t| t.contains("a name of your own")));
                let now = s.p(id).given.clone();
                (0..30).for_each(|_| { s.clock.t += DAY; s.a_night_as_two(id) });
                assert_eq!(s.p(id).given, now, "once is enough");
            }
        }
        assert!(named >= 4, "{named} of five");
        in_order(&s);
    }

    /// Hers do not change. The other one belongs to whoever has paid; and one that is its own, and has it done to itself, has nobody whose the other one would be: it is nobody's, until somebody says otherwise.
    #[test]
    fn the_papers_are_as_they_should_be() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, _]) = her(&mut s, w, Class::Nandroid);
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::True));
        assert_eq!((droid(&s, of).owner, droid(&s, id).owner), (owner, owner));
        s.give_android(id, kind);
        assert_eq!((droid(&s, of).owner, droid(&s, id).owner), (owner, kind), "the one can be sold, and the other one stays");
        let (of, _) = her(&mut s, w, Class::Misc);
        s.give_android(of, 0);
        let q = s.people[of as usize].droid.as_deref_mut().expect("made");
        (q.owner, q.firm) = (0, None);
        s.copy_is_possible(of, w, &plain(of, Kind::Gentle)).expect("it may sign for itself");
        assert!(s.copy_is_possible(kind, w, &plain(of, Kind::True)).is_err(), "and nobody else may");
        let (_, id) = copied(&mut s, w, of, plain(of, Kind::True));
        assert!(droid(&s, id).owner == 0 && droid(&s, id).firm.is_none() && droid(&s, of).owner == 0 && droid(&s, of).firm.is_none(), "{:?} {:?}", droid(&s, id).owner, droid(&s, id).firm);
        assert_eq!(s.p(id).home.map(|h| (h.town, h.lot)), s.p(of).home.map(|h| (h.town, h.lot)), "it goes along with her");
        in_order(&s);
    }

    /// Whoever has known her for years has the other one before them, and it says good morning. They have half of it for that one, and something else besides; children are not afraid of it; and whoever was fond
    /// of her can look at the one of them, or at the other. And to anybody across the street the two are one.
    #[test]
    fn whoever_knew_her_has_half_of_it_for_the_other_one() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, cruel]) = her(&mut s, w, Class::Nandroid);
        let (_, id) = copied(&mut s, w, owner, Form { mint: true, ..plain(of, Kind::True) });
        let (mut hers, mut its) = (0, 0);
        for who in [owner, kind, cruel] {
            let was = *s.p(who).tie(of).expect("they know her");
            s.sees_double(who, id);
            let (a, b) = (*s.p(who).tie(of).expect("still"), *s.p(who).tie(id).expect("they have met it"));
            assert!((b.known - was.known * 0.5).abs() < 1e-3 && (b.trust - was.trust * 0.5).abs() < 1e-3 && b.fear > 0.0, "{b:?}");
            let (x, y) = (was.like - a.like, was.like * 0.6 - b.like);
            if was.like > 0.45 {
                assert!((x - 0.45).abs() < 1e-3 && y.abs() < 1e-3 || x.abs() < 1e-3 && (y - 0.45).abs() < 1e-3, "at the one or at the other: {x} {y}");
                if x > 0.1 { hers += 1 } else { its += 1 }
            } else {
                assert!(x.abs() < 1e-3 && y.abs() < 1e-3);
            }
            let b = s.p(who).tie(id).copied();
            s.sees_double(who, id);
            assert_eq!(b.map(|b| b.like.to_bits()), s.p(who).tie(id).map(|b| b.like.to_bits()), "once");
        }
        assert_eq!(hers + its, 2);
        let c = s.clock;
        if let Some(child) = s.people.iter().find(|q| q.alive() && !q.made() && !q.adult(&c) && q.town == w.0 && q.age(&c) > 4.0).map(|q| q.id) {
            let now = c.t;
            let t = s.people[child as usize].tie_mut(of, now);
            (t.like, t.known, t.trust) = (0.6, 0.6, 0.6);
            s.sees_double(child, id);
            let t = *s.p(child).tie(id).expect("they have met it");
            assert!(t.fear == 0.0 && (t.like - 0.36).abs() < 1e-3);
        }
        // ---- and to whoever has never spoken to either of them there is one of them
        let desk = s.lots.iter().filter(|(l, f)| l.0 == w.0 && !matches!(f.trade, ANDROID_FACTORY | RECYCLER) && !f.staff.is_empty() && ARCHES[f.trade as usize].cat != Cat::Home).map(|(l, _)| *l).min().expect("a shop");
        let (of, _) = her(&mut s, w, Class::Nandroid);
        s.assign_android(of, desk, Role::Clerk);
        let (_, id) = copied(&mut s, w, of, Form { mint: true, post: Some((desk, Role::Clerk)), ..plain(of, Kind::True) });
        let coat = s.p(of).wear.clone();
        s.people[id as usize].wear = coat;
        let h = droid(&s, of).head;
        for x in s.people[of as usize].droid.as_deref_mut().expect("made").limbs.iter_mut().flatten() { (x.grade, x.coat) = (4, h.coat) }
        if droid(&s, of).lacks().next().is_none() && droid(&s, id).lacks().next().is_none() && droid(&s, of).torso.is_some_and(|t| t.same_make(&h)) && h.grade > 1 {
            assert!(s.alike(of).contains(&id) && s.alike(id).contains(&of), "whoever has seen the one has seen the other");
        }
        in_order(&s);
    }

    /// For a minute the two of them hardly look at anything else, and in the first hours it is every third look; and then it goes by what they are to one another.
    #[test]
    fn they_look_at_each_other_and_then_it_depends() {
        let mut st = room();
        let of = head(&mut st, Class::Nandroid, Vec3::new(4.5, 64.0, 4.5));
        let l = st.soc.houses().first().map(|h| h.0).unwrap_or((0, 0));
        let no = st.soc.copying_for(l, 0, plain(of, Kind::True), 0.0, Run::Bench);
        st.soc.at_that(no, |_, c| c.stopped = true);
        st.soc.double_is_seated(no, 0, false);
        let id = st.soc.double_begins(no);
        st.put_android(id, Berth::Free, Vec3::new(3.6, 64.0, 4.5));
        st.embody(id);
        (0..11).for_each(|k| st.soc.double_is_given(no, k));
        st.soc.double_opens_its_eyes(no);
        // (it has been cleared away, and they stand on a shelf)
        st.soc.works.copies.clear();
        let looks = |st: &mut Stage, secs: f32| {
            let (mut n, mut all) = ([0usize; 2], 0usize);
            for _ in 0..(secs / 0.1) as usize {
                st.tick(0.1);
                all += 1;
                for (k, (i, o)) in [(of, id), (id, of)].into_iter().enumerate() {
                    n[k] += st.get(i).is_some_and(|a| a.focus.who == o && a.focus.until >= st.time) as usize;
                }
            }
            n.map(|n| n as f32 / all as f32)
        };
        let first = looks(&mut st, 50.0);
        let set = |st: &mut Stage, days: f64, like: f32, fear: f32| {
            let now = st.soc.clock.t;
            for (i, o) in [(of, id), (id, of)] {
                st.soc.people[i as usize].droid.as_deref_mut().expect("made").twin_mut().when = now - days * DAY;
                let t = st.soc.people[i as usize].tie_mut(o, now);
                (t.like, t.fear) = (like, fear);
            }
        };
        set(&mut st, 0.15, 0.3, 0.3);
        let hours = looks(&mut st, 60.0);
        set(&mut st, 3.0, 0.8, 0.0);
        let fond = looks(&mut st, 60.0);
        set(&mut st, 3.0, 0.1, 0.6);
        let afraid = looks(&mut st, 60.0);
        eprintln!("so much of the time the one looks at the other, and the other at the one: in the first minute {first:.2?}, in the first hours {hours:.2?}; and after days, if they are fond {fond:.2?}, and if they are afraid {afraid:.2?}");
        for k in 0..2 {
            assert!(first[k] > 0.5 && hours[k] < first[k] && (0.1..0.62).contains(&hours[k]) && fond[k] > 0.3 && afraid[k] < 0.2 && afraid[k] < fond[k] * 0.5);
        }
    }
