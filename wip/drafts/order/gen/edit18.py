R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/bloom_core/src/life/mill/'
p=R+'pickup.rs'; s=open(p).read()
i=s.index("    /// Into the bag, or beside them; and what does not go into any bag stands before the counter.\n    fn is_theirs_now")
j=s.index("    /// After six days, or three if there is no patience in them,")
s=s[:i]+'''    /// It is theirs, and they have it: through the one door there is for that (`wrought::given`). What is carried goes into the bag; whoever goes about on a body stands there, and comes along; what has wheels leans by the door.
    fn is_theirs_now(&mut self, h: &Handed) {
        let Some(w) = self.soc.page(h.no).cloned() else { return };
        if h.to != PLAYER { return self.is_fetched_by_one_of_the_town(h, &w); }
        let ahead = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or(Vec3::NEG_Z);
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let at = if matches!(w.ware().goes, Goes::Rolls(_)) { Vec3::from(self.soc.entry(h.lot)) } else { self.you.pos + ahead * 1.1 };
        let got = self.is_given(h.no, h.shape, PLAYER, at, yaw_of(side));
        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.4 });
        let name = if w.who != 0 { format!(": {}", self.soc.p(w.who).given) } else { String::new() };
        let how = match got {
            Ok(Given::Bag) => "", Ok(Given::Ground) => " It lies before the counter: there is no room for it in your bag.", Ok(Given::Beside) => " They are coming along.", Ok(Given::Leans) => " It leans by the door.",
            Err(e) => return self.toast(Tone::Word, e.to_string()),
        };
        self.toast(Tone::Gift, format!("{}{name}.{how}", capital(&a(&w.kind))));
    }
    /// The same for the people of the town. They speak of it for a week, and use it from that evening on; and what frightens them they hang in the shed, and there it gets no word for months.
    fn is_fetched_by_one_of_the_town(&mut self, h: &Handed, w: &crate::life::wrought::Wrought) {
        let (who, to, now, what) = (w.who, h.to, self.soc.clock.t, a(&w.kind));
        let shed = who != 0 && !matches!(w.ware().goes, Goes::Walks(_) | Goes::Rolls(_)) && crate::life::clockwork::regard(&self.soc, to, Some(who)).1 > 0.62;
        let text = if shed { format!("I have {what} now. It is in the shed. It said good evening to me, and I shut the door.") } else if who != 0 { format!("I have {what} now, and it is {}. We talked a little on the way home.", self.soc.p(who).given) } else { format!("I have {what} now. There is nobody in it. One forgets that.") };
        self.soc.p_mut(to).note(now, text, 0.7, if who != 0 { vec![who] } else { vec![] });
        match self.soc.p(to).home.map(|h| (h.town, h.lot)).filter(|_| shed) {
            Some(home) => for s in self.soc.goods_of(h.no, h.shape) { self.soc.shelve(home, s); },
            None => { let _ = self.soc.is_fetched_home(h.no, h.shape, to); self.soc.a_word_for(h.no); }
        }
        if matches!(w.ware().goes, Goes::Walks(_)) && who != 0 { let home = self.soc.p(to).home; self.soc.p_mut(who).home = home; }
    }
'''+s[j:]
s=s.replace("use crate::life::wrought::wares::{ware, Goes};\n","use crate::life::wrought::given::Given;\nuse crate::life::wrought::wares::{ware, Goes};\n",1)
s=s.replace("use crate::life::item::Stack;\n","",1) if s.count('Stack')==1 else s
s=s.replace("use crate::life::handle::capital;\n","use crate::life::handle::capital;\nuse crate::life::live::yaw_of;\n",1)
open(p,'w').write(s)
print(s.count('Stack'), s.count('Berth'))
