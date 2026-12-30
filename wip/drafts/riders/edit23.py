# the four at home, fourth part: whoever is one of them speaks as herself, nobody lifts her out of it, and people have the wireless tell them the news
import sys
ROOT=sys.argv[1]+'/'; R='rust/crates/bloom_core/src/'; L=R+'life/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed(R+'world/berths.rs',
 ("""        p::HEAD_KIOSK | p::WIRELESS => Trade::Answer,
""","""        p::HEAD_KIOSK => Trade::Answer,
"""),
 ("""p::HEAD_HEAP | p::NIGHT_WATCH | p::JOURNEYMAN => Trade::Wait,""","""p::HEAD_HEAP | p::NIGHT_WATCH | p::JOURNEYMAN | p::WIRELESS => Trade::Wait,"""),
)
ed(L+'doing.rs',
 ("""            Trade::Wait => match what {
                "study" =>""","""            Trade::Wait => match what {
                // (whoever sits before a wireless has the news of the town from it, as the player has: `wrought::home`)
                "news" => {
                    note = self.soc.the_news(self.soc.p(id).town);
                    w.after.push(says(note.clone()));
                }
                "hums" => { self.hum(id); }
                "study" =>"""),
 ("""            // (one looks through what there is in the drawers, and that takes nobody.""","""            Trade::Wait if matches!(q.kind, p::NIGHT_WATCH | p::JOURNEYMAN | p::WIRELESS) => return None,
            // (one looks through what there is in the drawers, and that takes nobody."""),
 ("""            p::HEAD_SHELF if works || role.law() => "read",
""","""            p::HEAD_SHELF if works || role.law() => "read",
            p::NIGHT_WATCH => "still",
            p::JOURNEYMAN => "turns",
            p::WIRELESS => "news",
"""),
 ("""        p::FORTUNE_BOX => "You have two thumbs of rubber""","""        p::DOORWARD => "You have a hand again, your own: it comes out of the door where others have a handle, and you have a bolt to draw with it.",
        p::NIGHT_WATCH => "You have an arm again, your own, with a bell rope in the hand; and once in a minute you go round, and see everything there is to be seen from there.",
        p::JOURNEYMAN => "You have both your arms again, your own, at the back of a bench; and a vice, and good light.",
        p::WIRELESS => "You have a hand again, your own, on a knob; and over your head a dial with eleven marks.",
        p::FORTUNE_BOX => "You have two thumbs of rubber"""),
)
ed(L+'wrought/home.rs',
 ("""    fn the_news(&self, town: u16) -> String {""","""    pub(in crate::life) fn the_news(&self, town: u16) -> String {"""),
)
ed(L+'clockwork.rs',
 ("""        Berth::Set(..) => match set_in(p) {
""","""        Berth::Set(..) if d.into.is_some() => Perch::Wrought(d.into.unwrap_or(0)),
        Berth::Set(..) => match set_in(p) {
"""),
 ("""prop::HEAD_SHELF => "shelf", prop::WAKING_FRAME => "frame", prop::HEAD_HEAP => "heap",
""","""prop::HEAD_SHELF => "shelf", prop::WAKING_FRAME => "frame", prop::HEAD_HEAP => "heap",
        prop::DOORWARD => "front door", prop::NIGHT_WATCH => "post", prop::JOURNEYMAN => "bench", prop::WIRELESS => "wireless",
"""),
)
ed(L+'plaint.rs',
 ("""    let v = lines(c, k, s.trade_there(id));
""","""    // (whoever has been made into something stands there for good, and has nothing to say of buying and waiting)
    let v = lines(c, k, s.trade_there(id).filter(|t| *t != Trade::Wait || s.made_into(id).is_none()));
"""),
)
ed(L+'attended.rs',
 ("""            Berth::Set(..) => {
                let t = self.trade_there(id);
                let what = t.map_or("waits", |t| t.says());""","""            Berth::Set(..) if d.into.is_some() => self.how_it_is_in(d.into.unwrap_or(0)),
            Berth::Set(..) => {
                let t = self.trade_there(id);
                let what = t.map_or("waits", |t| t.says());"""),
)
ed(L+'berth.rs',
 ("""            return Err("Nobody picks themselves up.".into());
        }
""","""            return Err("Nobody picks themselves up.".into());
        }
        // (whoever has been made into something is not in it: she is it. Whoever wants her has to take the whole of it)
        if let Some(w) = self.soc.made_into(id).filter(|w| w.ware().way != super::wrought::wares::Way::Body) {
            return Err(format!("{name} is not in the {}. She is the {0}.", w.ware().name));
        }
"""),
)
ed(L+'wrought/stood.rs',
 ("""        // ---- lifted, she is in it""","""        // ---- nobody lifts her out of it, and she speaks as what she is
        assert!(st.lift(PLAYER, her).is_err() && crate::life::clockwork::perch(st.soc.p(her)) == crate::life::clockwork::Perch::Wrought(no), "{kind}");
        // ---- lifted, she is in it"""),
)
ed(L+'papers.rs',("""    fn bare_wall(&self, l: &Lot,""","""    pub(super) fn bare_wall(&self, l: &Lot,"""))
ed(L+'wrought/whereis.rs',
 ("""        if turn % 5 == 2 { self.it_is_held() }
""","""        if turn % 5 == 2 { self.it_is_held() }
        if turn % 100 == 71 { self.they_are_put_up() }
"""),
)
