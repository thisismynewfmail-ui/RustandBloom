# whoever came up the road together, when one of them is on all fours; and what is said in the street is true of whom it is said of
import sys
ROOT=sys.argv[1]+'/rust/crates/bloom_core/src/life/wrought/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('whereis.rs',
 ("""        let w = self.soc.page(no)?;
        let by = w.last.1;
        let at = if by == PLAYER""","""        let w = self.soc.page(no)?;
        let by = w.last.1;
        // (whoever goes about by herself is where she is, and not where whoever has her papers is)
        if w.who != 0 && w.ware().way == Way::Body && self.soc.p(w.who).alive() {
            return Some((self.get(w.who).map_or_else(|| Vec3::from(self.soc.whereabouts(w.who)), |a| a.pos), by));
        }
        let at = if by == PLAYER"""),
)
ed('acts.rs',
 ("""        let mut v: Vec<(Place, u32, u32, Vec3)> = self.soc.wrought.values().filter(|w| w.lot != 0 && (Vec3::from(w.last.0) - here).length() < 30.0)
            .filter(|w| w.last.1 == 0 || self.how_they_have_it(w.no, w.last.1) != Kept::Away).filter_map(|w| Some((w.works, w.lot, w.no, self.where_is_it(w.no)?.0))).collect();""",
  """        let mut v: Vec<(Place, u32, u32, Vec3)> = self.soc.wrought.values().filter(|w| w.lot != 0 && (w.ware().way == Way::Body || (Vec3::from(w.last.0) - here).length() < 30.0))
            .filter(|w| w.ware().way == Way::Body || w.last.1 == 0 || self.how_they_have_it(w.no, w.last.1) != Kept::Away)
            .filter_map(|w| Some((w.works, w.lot, w.no, self.where_is_it(w.no)?.0))).filter(|q| (q.3 - here).length() < 30.0).collect();"""),
)
ed('beasts.rs',
 ("""        let Some(whom) = hers else { return };
        if let Some(a) = self.get_mut(id) {
            a.halt();
            a.react = React::Shield""","""        let Some(whom) = hers else { return self.lies_down_beside(no, id) };
        if let Some(a) = self.get_mut(id) {
            a.halt();
            a.react = React::Shield"""),
 ("""    /// Something of somebody's is held out to her. Whose is it, and does she go?""","""    /// Somebody who came up the road under the same lot is in one room with her, whatever has been made of them. She goes there, and lies down beside it; not a word.
    fn lies_down_beside(&mut self, no: u32, id: Id) {
        let Some(at) = self.soc.page(no).and_then(|w| w.sees).map(Vec3::from) else { return };
        if !self.get(id).is_some_and(|a| a.say.is_none() && !a.busy_with_you && (a.react.is_none() || matches!(a.react, React::Follow { .. }))) || !self.unsaid.told(id ^ 0x5EE5_0000, self.time, 90.0) { return }
        let now = self.time;
        let Some(a) = self.get_mut(id) else { return };
        a.halt();
        a.react = React::None;
        a.plan.push_front(Step::Show { act: Act::None, stance: Stance::Floor, secs: 14.0 });
        a.plan.push_front(Step::Face(at));
        a.plan.push_front(Step::Go { to: at, ok: 0.9, pace: 0.8 });
        (a.t, a.sub) = (0.0, 0.0);
        a.focus = Focus { at: at + Vec3::Y * 0.4, who: 0, pull: 1.4, until: now + 9.0 };
    }
    /// Something of somebody's is held out to her. Whose is it, and does she go?"""),
 ("""SEEN[(p * SEEN.len() as f32) as usize % SEEN.len()].replace("{her}", &given) };""","""seen_as(self.soc.page(no).map_or("", |w| w.ware().id), self.soc.p(her).droid.as_deref().is_some_and(|d| matches!(d.class(), crate::droid::Class::Fembot | crate::droid::Class::Nandroid)), p).replace("{her}", &given) };"""),
 ("""/// What somebody says who knew her, and sees her as she is now.
const SEEN: [&str; 8] = [
    "That is {her}. That is {her}'s face, on that.", "{her}? Is that you, down there?", "I know those hands. They are flat on the ground, and I know them.", "I had been told that {her} was doing well. That she had a position.",
    "Good morning, {her}. One says good morning. What else does one say?", "She used to be taller than I am.", "Do not stare. That is {her}, from the corner. She can see you staring.", "They have left her the hair. That was good of them.",
];
""","""/// What somebody says who knew her, and sees her as she is now.
const SEEN: [&str; 5] = [
    "That is {her}. That is {her}'s face, on that.", "I had been told that {her} was doing well. That she had a position.", "Good day, {her}. One says good day. What else does one say?", "Do not stare. That is {her}, from the corner. She can see you staring.",
    "They have left her the hair. That was good of them.",
];
/// And what is true of one sort of them only.
const SEEN_SO: [(&str, &str); 6] = [
    ("hound", "{her}? Is that you, down there?"), ("hound", "I know those hands. They are flat on the ground, and I know them."), ("burden", "She used to be taller than I am."), ("scout", "Up there. That is {her}. I had not looked up, till she said my name."),
    ("orderly", "{her} has a coat with buttons now. It is not a coat."), ("roadster", "Those are {her}'s hands, round that. She used to wave with them."),
];
/// One of them, that is so of her: by the sort of thing that she is, and whether she is one of those who have hair.
fn seen_as(kind: &str, hair: bool, p: f32) -> &'static str {
    let v: Vec<&str> = SEEN.iter().copied().take(if hair { 5 } else { 4 }).chain(SEEN_SO.iter().filter(|q| q.0 == kind).map(|q| q.1)).collect();
    v[(p * v.len() as f32) as usize % v.len()]
}
"""),
 ("""        for l in SEEN.into_iter().chain(BY_NIGHT) {""","""        for l in SEEN.into_iter().chain(SEEN_SO.map(|q| q.1)).chain(BY_NIGHT) {"""),
)
ed('walked.rs',
 ("""/// From the page with everything there is one has them""","""/// Somebody who came up the road under the same lot, whatever has been made of them, is in one room with her: she lies down beside it, and says nothing.
#[test]
fn a_hound_lies_down_beside_whoever_came_up_the_road_with_her() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(3.0, 0.0, 0.0));
    let (no, her) = walks(&mut st, "hound", Class::Nandroid, PLAYER);
    let friend = somebody(&mut st.soc, Class::Labor, PLAYER);
    let spade = st.soc.is_made_at_once(friend, "helve", PLAYER).expect("a helve");
    let there = AT + Vec3::new(0.0, 0.0, 3.6);
    st.soc.page_mut(spade).expect("a page").last = (there.into(), 0);
    let far = |st: &Stage| st.get(her).map_or(99.0, |a| (a.pos - there).length());
    // ---- each by another lot: nobody stirs
    for (n, lot) in [(no, 7), (spade, 8)] { st.soc.page_mut(n).expect("a page").lot = lot }
    go(&mut st, 5.0);
    assert!(st.soc.page(no).and_then(|w| w.sees).is_none() && far(&st) > 2.0);
    // ---- the same
    for n in [no, spade] { st.soc.page_mut(n).expect("a page").lot = 7 }
    says(&mut st, her);
    let mut lay = false;
    for _ in 0..240 {
        st.tick(0.05);
        lay |= far(&st) < 1.6 && st.get(her).is_some_and(|a| a.stance == crate::anim::Stance::Floor);
    }
    assert!(lay, "she is {:.1} m from it", far(&st));
    assert!(st.soc.page(spade).and_then(|w| w.sees).is_some(), "and the hand on it opens");
    assert_eq!(says(&mut st, her), Vec::<String>::new(), "not a word");
}

/// From the page with everything there is one has them"""),
)
