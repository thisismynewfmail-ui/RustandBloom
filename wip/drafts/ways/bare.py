R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/mill/'
p=R+'routes.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''            let mut free: Vec<berths::Place> = all.iter().filter(|q| self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).copied().collect();
''','''            let mut free = self.where_somebody_is_wanted(l, &all);
''')
sub('''            let Some(s) = self.free_place(to, work) else { return };
            let n = self.from_the_till(to, price);
''','''            let all: Vec<berths::Place> = self.places_in(to).iter().filter(|q| work(q.kind)).copied().collect();
            let Some(s) = self.where_somebody_is_wanted(l, &all).first().copied() else { return };
            let n = self.from_the_till(to, price);
''')
sub('''    // ------------------------------------------------------------- and out

    /// Somebody or something has left it.
''','''    /// Those of so many places with nobody in them, and with nobody on the way to them. If there is any sort of thing among them of which not one has anybody in it, those first of all: left to chance they would
    /// nearly all go into lamps, for there are most of those.
    fn where_somebody_is_wanted(&self, l: Place, all: &[berths::Place]) -> Vec<berths::Place> {
        let sent: Vec<(u32, u8)> = self.works.mills.at(l).map_or(vec![], |m| m.orders.iter().filter_map(|o| o.to.as_ref()).map(|t| (t.prop, t.place)).collect());
        let had: Vec<bool> = all.iter().map(|q| sent.contains(&(q.prop, q.place)) || self.whoever_is_in(q.prop).iter().any(|o| o.0 == q.place)).collect();
        let free = |k: usize| !had[k];
        let bare = |k: usize| all.iter().zip(&had).all(|(x, h)| x.kind != all[k].kind || !h);
        let of = |ok: &dyn Fn(usize) -> bool| -> Vec<berths::Place> { (0..all.len()).filter(|k| ok(*k)).map(|k| all[k]).collect() };
        let first = of(&bare);
        if first.is_empty() { of(&free) } else { first }
    }

    // ------------------------------------------------------------- and out

    /// Somebody or something has left it.
''')
open(p,'w').write(s)
p=R+'proofs.rs'; s=open(p).read()
sub('''/// The town wants a head for a lamp, and pays; somebody wants an arm of a certain make;''','''/// Of whatever there is in the street that nobody at all is in the town orders somebody first. (There are sixty lamps in a town and one niche: by chance alone it would stay empty for years.)
#[test]
fn what_nobody_is_in_at_all_is_ordered_first() {
    let (mut s, y) = a_works(true);
    let all: Vec<_> = s.places_outside(y.0).iter().filter(|q| crate::world::berths::trade_of(q.kind).is_some_and(|t| t.work())).copied().collect();
    let many = |k: u16| all.iter().filter(|q| q.kind == k).count();
    // ---- the rarest thing there is, and everybody out of it
    let rare = all.iter().map(|q| q.kind).min_by_key(|k| (many(*k), *k)).expect("there is a street with something in it");
    for q in all.iter().filter(|q| q.kind == rare) { for (_, id) in s.whoever_is_in(q.prop) { s.is_out_of_it(id); } }
    let bare = |s: &Society, k: u16| all.iter().filter(|q| q.kind == k).all(|q| s.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place));
    assert!(bare(&s, rare) && all.len() > many(rare), "{} of {}", many(rare), all.len());
    let (mut r, mut n) = (Rng::new(9), 0);
    for _ in 0..400 {
        s.towns[y.0 as usize].treasury = 9000.0;
        s.works.mills.at_mut(y).expect("a works").orders.clear();
        s.the_town_orders(y, &mut r);
        let Some(to) = mill(&s, y).orders.iter().find_map(|o| o.to).filter(|t| all.iter().any(|q| (q.prop, q.place) == (t.prop, t.place))) else { continue };
        n += 1;
        assert!(bare(&s, to.kind), "there is somebody in one of those already: {}", crate::world::props::prop(to.kind).name);
        // (and while one is on the way there nobody sends a second)
        s.the_town_orders(y, &mut r);
        let v: Vec<_> = mill(&s, y).orders.iter().filter_map(|o| o.to).map(|t| (t.prop, t.place)).collect();
        assert!(v.iter().enumerate().all(|(i, a)| !v[..i].contains(a)), "two of them for one place: {v:?}");
    }
    assert!(n > 20, "{n}");
}

/// The town wants a head for a lamp, and pays; somebody wants an arm of a certain make;''')
open(p,'w').write(s)
