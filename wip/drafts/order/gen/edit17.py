import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/bloom_core/src/life/mill/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
edit('mod.rs',[
 ("""    #[serde(skip)]
    pub rings: Vec<(Place, u32, u32)>,
""","""    #[serde(skip)]
    pub rings: Vec<(Place, u32, u32)>,
    /// what is heard behind the little doors while somebody stands before them
    #[serde(skip)]
    pub behind: pickup::Behind,
"""),
])
edit('pickup.rs',[
 ("""/// One of the things that somebody has ordered, for whoever draws the page.
""","""/// What is heard behind the little doors while somebody stands before them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Behind {
    /// who hums, behind which door, since when, and which of the eight notes is next
    hums: Option<(u32, u16, f32, u8)>,
    /// when it is somebody's turn again
    next: f32,
    /// whoever is meant has heard a step that they know, and has said so
    meant: bool,
}
/// One of the things that somebody has ordered, for whoever draws the page.
"""),
 ("""        for (l, order, no) in std::mem::take(&mut self.soc.works.mills.rings) { self.it_rings_for_you(l, order, no); }
    }
""","""        for (l, order, no) in std::mem::take(&mut self.soc.works.mills.rings) { self.it_rings_for_you(l, order, no); }
        self.it_is_not_quiet_there();
    }
    /// Behind the doors with a green lamp somebody hums. Whoever is meant hears one's step, and says the number before one has said it; and by night they talk to one another through the doors.
    fn it_is_not_quiet_there(&mut self) {
        let Some(l) = self.soc.works.mills.watched.filter(|l| self.soc.makes_things(*l)) else { return };
        let Some(s) = self.soc.works.mills.plans.get(&l).and_then(|g| g.find("pickup")) else { return };
        let (Some(room), Some(house)) = (self.soc.room_of(l, s), self.soc.works.mills.at(l).map(|m| bloom_mill::plan::look(m.house))) else { return };
        let spec = station::Spec { house, ..station::Spec::default() };
        let door = |n: u16| room.transform_point3(station::pickup::door(&spec, n as usize));
        let (now, far) = (self.time, door(14).distance(self.you.pos));
        if far > 20.0 { self.soc.works.mills.behind = Behind::default(); return; }
        let v: Vec<(u16, u32, Id, u32)> = self.soc.lies_there(l, s).into_iter().filter(|x| DOORS.contains(&x.1)).map(|(_, n, c)| (n, self.soc.number_on(&c.it), self.soc.whoever_is_in_it(&c.it), c.docket.order)).filter(|x| x.2 != 0 && self.soc.p(x.2).wakeful()).collect();
        let mut b = std::mem::take(&mut self.soc.works.mills.behind);
        if let Some((no, n, since, k)) = b.hums {
            match self.soc.eight_notes(no).filter(|_| k < 8).map(|e| e[k as usize].0) {
                Some(beat) => if now >= since + beat * HUMMED { self.one_of_her_notes(no, door(n), 0.22); b.hums = Some((no, n, since, k + 1)); },
                None => b.hums = None,
            }
        }
        // ---- whoever is meant (and once more, if one has been out in the street in between)
        if far > 9.0 { b.meant = false; }
        let mine = if far < 5.0 && !b.meant { v.iter().find(|x| x.3 != 0 && self.soc.works.mills.at(l).is_some_and(|m| m.orders.iter().any(|o| o.no == x.3 && o.by == PLAYER))).copied() } else { None };
        let mut r = Rng::new(hash(self.soc.seed, &[l.0 as i64, l.1 as i64, (now * 10.0) as i64, 0xB3E1D]));
        if let Some((n, _, who, _)) = mine {
            (b.meant, b.hums, b.next) = (true, None, now + 14.0);
            let number = super::talk::times(n as u32 + 1);
            let text = match r.below(4) { 0 => format!("{}.", capital(&number)), 1 => format!("That is your step. I am {}, if anybody asks you.", number), 2 => format!("{}. You need not say it. I have said it.", capital(&number)), _ => format!("It is you. Behind {number}. I have not moved.") };
            self.events.push(Event::Call { whose: who, at: door(n), text, loud: 0.5 });
        } else if now > b.next && b.hums.is_none() && !v.is_empty() {
            let (n, no, who, _) = v[r.below(v.len())];
            let other = v.iter().map(|x| x.0).find(|x| *x != n);
            b.next = now + r.range(11.0, 26.0);
            if self.soc.clock.is_night() && r.chance(0.6) {
                let text = match other { Some(o) if r.chance(0.3) => format!("Are you awake, {}?", super::talk::times(o as u32 + 1)), _ => THROUGH_THE_DOORS[r.below(THROUGH_THE_DOORS.len())].to_string() };
                self.events.push(Event::Call { whose: who, at: door(n), text, loud: 0.35 });
            } else { b.hums = Some((no, n, now, 0)); }
        }
        self.soc.works.mills.behind = b;
    }
"""),
 ("""/// What the people of the town say at the counter to whoever they have fetched there; and of what has nobody in it.
""","""/// How long a beat of what is hummed there is, seconds.
const HUMMED: f32 = 0.62;
/// What is said by night behind the little doors, from one to the next.
const THROUGH_THE_DOORS: [&str; 8] = [
    "They have put out the lamp in the hall. I can still see the street, a little.", "I had thought that it would be louder in here.", "Somebody has stopped outside. No. They have gone on.", "I say my number over to myself, so that I shall know it when it is called.",
    "Does yours open from the outside as well?", "It will be a coat that I know. I have thought about what I shall say.", "There is newspaper in mine. It is from last week. I have read it four times.", "Do not talk so much. They say that it uses the cell.",
];
/// What the people of the town say at the counter to whoever they have fetched there; and of what has nobody in it.
"""),
])
p=R+'ordered.rs'; s=open(p).read()
new='''/// It is not quiet behind the little doors: whoever is meant hears one's step and says the number before one has said it, once; and as long as one stands there somebody hums, or says something through the door.
#[test]
fn it_is_not_quiet_behind_the_little_doors() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let id = theirs(&mut st, y, Class::Nandroid);
    st.signs_the_green_sheet(y, Brought::Who(id), &wants("lodestar"), Why::None).expect("signed");
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    let mut n = 0;
    while n < 90 && come(&st, y, order).iter().any(|c| c.1 < Come::Ready) { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
    assert!(come(&st, y, order).iter().all(|c| c.1 == Come::Ready));
    let s = st.soc.works.mills.plans[&y].find("pickup").expect("the little doors");
    let at = st.soc.room_of(y, s).expect("a room").transform_point3(glam::Vec3::new(-1.3, 0.0, -2.0));
    st.soc.works.mills.watched = Some(y);
    let (mut calls, mut notes) = (vec![], 0);
    for (far, steps) in [(40.0, 50), (0.0, 1200), (40.0, 50), (0.0, 50)] {
        st.you.pos = at + glam::Vec3::X * far;
        for _ in 0..steps {
            st.time += 0.1;
            st.events.clear();
            st.hands_out_what_is_theirs();
            for e in &st.events { match e { crate::life::stage::Event::Call { whose, text, .. } => calls.push((far, *whose, text.clone())), crate::life::stage::Event::Sound { name, .. } if name.starts_with("own.") => notes += 1, _ => {} } }
        }
    }
    println!("{calls:?}, {notes} notes");
    assert!(calls.iter().all(|c| c.0 == 0.0) && calls.iter().filter(|c| c.1 == id).count() >= 2 && notes + calls.len() > 8, "{calls:?}, {notes} notes");
}
'''
if 'it_is_not_quiet_behind_the_little_doors' not in s:
    s=s.rstrip('\n')+'\n'+new
    open(p,'w').write(s)
print('ok')
