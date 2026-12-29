import sys
d=sys.argv[1]
p=d+'/doing.rs'; s=open(p).read()
a='''    /// With nothing coming the road is anybody's. All the same whoever walks up to a crossing'''
assert s.count(a)==1
s=s.replace(a,'''    /// Whoever works where a terminal stands has something to do about it now and then: over from their bench, and back to it. Not whenever one looks; and never the same twice running.
    #[test]
    fn whoever_works_there_goes_over_and_back() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_CRADLE, Class::Nandroid);
        st.you.here = false;
        let from = Vec3::new(4.5, 64.0, 6.5);
        let who = somebody(&mut st, from, &[id]);
        // (there is no house to it here, and so it is anybody's who goes through such things)
        st.soc.p_mut(who).role = Role::Mechanic;
        let mut asked: Vec<&'static str> = vec![];
        for _ in 0..5 {
            {
                let a = st.get_mut(who).expect("there");
                (a.pos, a.say, a.chat, a.react, a.act) = (from, None, None, React::None, Act::None);
                a.plan = [Step::Stay(Stay::Bench)].into_iter().collect();
            }
            st.glance_for_test();
            st.somebody_sees_to_it(q.id, q.pos.into());
            assert_eq!(st.get(who).expect("there").plan.len(), 1, "it is not due yet");
            assert!(st.heads.busy.due.insert(q.id, 0.0).is_some_and(|t| t > st.soc.clock.t));
            st.somebody_sees_to_it(q.id, q.pos.into());
            let v: Vec<Step> = st.get(who).expect("there").plan.iter().cloned().collect();
            let [Step::Go { .. }, Step::Ask { what, prop, .. }, Step::Go { to, .. }, Step::Face(_), Step::Stay(Stay::Bench)] = v[..] else { panic!("{v:?}") };
            assert!(prop == q.id && (to - from).length() < 0.01 && asked.last() != Some(&what), "{what} after {asked:?}");
            asked.push(what);
            until_over(&mut st, who, 40.0, |st, a| st.puts_to(a, q.id, q.pos.into(), what, Vec3::ZERO, 0.05));
            go_on(&mut st, 4.0);
        }
        let n = st.used_so_far().into_iter().filter(|u| u.0 == "terminal" && u.2 == 2).map(|u| u.3).sum::<u32>();
        assert!(n >= 5, "{:?}", st.used_so_far());
    }

    /// Some want to know first what it comes to: they are told just that, and then they pay, and do not ask again.
    #[test]
    fn some_ask_first_what_it_comes_to() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_TILL, Class::Nandroid);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[id]);
        st.soc.p_mut(who).coins = 4.0;
        let (mut first, mut n) = (false, 0);
        while !first && n < 60 {
            n += 1;
            st.soc.clock.t += 7.0;
            st.heads.busy.asked.clear();
            st.heads.busy.stands.clear();
            let i = st.at[&who];
            let mut a = st.live[i].take().expect("there");
            a.plan = [Step::Pay { prop: q.id, at: q.pos.into(), price: 3.0 }].into_iter().collect();
            assert!(!st.pays_at(&mut a, q.id, q.pos.into(), 3.0, 0.05));
            first = matches!(a.plan.front(), Some(Step::Ask { what: "price", .. }));
            st.live[i] = Some(a);
        }
        assert!(first, "not one of {n}");
        go_on(&mut st, 12.0);
        let mut told = vec![];
        until_over(&mut st, who, 14.0, |st, a| {
            let over = st.puts_to(a, q.id, q.pos.into(), "price", Vec3::ZERO, 0.05);
            told.extend(st.is_about(q.id).filter(|d| d.by == who).map(|d| (d.what, d.job.much)));
            over
        });
        assert!(!told.is_empty() && told.iter().all(|t| *t == ("price", 3.0)), "{:?}", told.first());
        let i = st.at[&who];
        let mut a = st.live[i].take().expect("there");
        a.plan.pop_front();
        st.pays_at(&mut a, q.id, q.pos.into(), 3.0, 0.05);
        assert!(matches!(a.plan.front(), Some(Step::Pay { .. })) && a.plan.len() == 1, "{:?}", a.plan);
        st.live[i] = Some(a);
    }

'''+a)
open(p,'w').write(s)
