# eleventh piece: a world out of a folder, tried as a test
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
p=C+'rust/crates/bloom_core/src/life/mill/once.rs'
s=open(p).read()
a="    /// The ground itself: a stone in the middle of the shaft is not there any more,"
assert s.count(a)==1 and 'a_world_out_of_a_folder' not in s
s=s.replace(a,'''    /// A world out of a folder, as somebody has it at home (`OLD=/a/copy/of/it`, for it is written to). It opens; nobody in a works stands in a wall; every head in a rack is in one that is there, and no two of them in the
    /// same place of it; every works is sound, goes on for half an hour, and is sound still. Then it is put away; and when it is opened once more everybody and everything is where it was.
    #[test]
    #[ignore = "wants a world: OLD=/a/copy/of/its/folder"]
    fn a_world_out_of_a_folder() {
        use crate::save::{copy, Keeper};
        use crate::world::{chunk::Store, map::Map};
        let Ok(dir) = std::env::var("OLD") else { return };
        let open = || {
            let mut k = Keeper::new(&dir);
            let card = k.card().expect("its label");
            let land = Arc::new(k.land(Arc::new(Map::of(card.seed, card.version)), &|_, _| {}).expect("its land"));
            let st = k.open(land, Arc::<Store>::default()).expect("it opens");
            (k, st, card)
        };
        // (whoever is alive and where, by their number; and what lies about)
        let all = |st: &Stage| -> (Vec<(Id, Option<Berth>, [i32; 3])>, Vec<(u32, u16, u16, [i32; 3])>, usize) {
            let round = |v: [f32; 3]| v.map(|v| (v * 10.0).round() as i32);
            (st.soc.people.iter().skip(1).filter(|q| q.alive()).map(|q| (q.id, q.droid.as_ref().map(|d| d.berth), round(q.at))).collect(), st.things.iter().map(|t| (t.id, t.stack.id, t.stack.n, round(t.pos.into()))).collect(), st.chests.len())
        };
        let looked_at = |st: &mut Stage, when: &str| {
            let mut bad = vec![];
            let mut seen = FxHashSet::default();
            for (l, p) in works(&st.soc.land.clone()) {
                let places = berths::in_house(&p, l.1);
                let (mut racks, mut line, mut free) = (0, 0, 0);
                for q in st.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])) {
                    match q.droid.as_ref().map(|d| d.berth) {
                        Some(Berth::Set(a, b)) => { racks += 1; if !places.iter().any(|k| (k.prop, k.place) == (a, b)) { bad.push(format!("{} is in no rack that is there", q.name())); } if !seen.insert((a, b)) { bad.push(format!("{} is where somebody else is", q.name())); } }
                        Some(Berth::Line(..)) => line += 1,
                        Some(Berth::Free) | None => { free += 1; if !has_room(&p, Vec3::from(q.at), 1) { bad.push(format!("{} stands in a wall, at {:?}", q.name(), q.at)); } }
                        _ => {}
                    }
                }
                for t in st.things.iter().filter(|t| inside(&p, t.pos.x, t.pos.z)) { if !has_room(&p, t.pos, 1) { bad.push(format!("a thing lies in a wall, at {:?}", t.pos)); } }
                if let Some(g) = st.soc.plan_at(l) { if let Some(m) = st.soc.works.mills.at(l) { if let Err(e) = m.sound(&g) { bad.push(format!("the works of {l:?}: {e}")); } } }
                println!("{when}: the works of {:?}: {racks} in racks, {line} on the Line, {free} on their feet", st.soc.land.history.places[l.0 as usize].name);
            }
            assert!(bad.is_empty(), "{when}, {} things are wrong:\\n  {}", bad.len(), bad.into_iter().take(40).collect::<Vec<_>>().join("\\n  "));
        };
        let (mut k, mut st, card) = open();
        let first = all(&st);
        println!("{}: {} alive, {} things, {} boxes", card.name, first.0.len(), first.1.len(), first.2);
        looked_at(&mut st, "opened");
        let t = st.soc.clock.t;
        st.soc.advance(t + 30.0);
        looked_at(&mut st, "half an hour later");
        k.write(&copy(&st, &card.name, card.lore)).expect("it is put away");
        let (a, mills) = (all(&st), st.soc.works.mills.clone());
        drop(st);
        let (_, mut again, _) = open();
        let b = all(&again);
        let other: Vec<_> = a.0.iter().zip(&b.0).filter(|(a, b)| a.0 != b.0 || a.1 != b.1).take(5).collect();
        assert!(a.0.len() == b.0.len() && other.is_empty(), "{} and {}: {other:?}", a.0.len(), b.0.len());
        assert_eq!((a.1, a.2), (b.1, b.2));
        assert!(mills == again.soc.works.mills, "every works is where it was in its work");
        looked_at(&mut again, "opened once more");
    }
'''+a)
open(p,'w').write(s)
print('applied 11')
