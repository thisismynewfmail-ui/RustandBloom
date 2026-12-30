R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
import re
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works.rs',[
('''    pub kind: u8,
    pub place: u8,
    pub many: u32,
}
/// A thing with such a number''','''    pub kind: u8,
    pub place: u8,
    pub many: u32,
    /// `Job::much`, where the works knows how much; none: whoever begins it throws dice
    pub much: Option<f32>,
}
/// A thing with such a number'''),
])
edit('toy.rs',[('much: r.f(), many: o.many,','much: { let x = r.f(); o.much.unwrap_or(x) }, many: o.many,')])
edit('plinth.rs',[
('"old" "the old lady" [9.6, 9.6, 28.0], HEAD => ["slot" "By the slot" 9.3, 4.7] ["tap" "Tap" 46.6, 4.7];','"old" "the old lady" [9.6, 9.6, 28.0], HEAD => ["slot" "By the slot" 9.3, 4.7] ["tap" "Tap" 46.6, 9.3] ["blast" "Blow" 23.3];'),
('"hat" "the hat" [6.0, 6.0, 5.0], BODY | TRUNK => ["lid" "Shut one, open the other" 32.6, 18.6];','"hat" "the hat" [6.0, 6.0, 5.0], BODY | TRUNK => ["lid" "Shut one, open the other" 32.6, 26.8] ["turn" "Not today" 23.3, 14.0];'),
('"two" "the Two" [3.6, 3.6, 5.0], BODY | TRUNK => ["hold" "Hold on" 9.3, 4.7];','"two" "the Two" [3.6, 3.6, 5.0], BODY | TRUNK => ["hold" "Hold on" 67.6, 65.2] ["let" "Go on" 5.8, 4.7] ["look" "Look" 11.7, 4.7];'),
('"points" "the Pointsman" [4.0, 4.0, 4.6], NOTHING => ["call" "Call one" 9.3, 4.7];','"points" "the Pointsman" [4.0, 4.0, 4.6], NOTHING => ["call" "Call one" 9.3, 4.7] ["all" "All of them" 10.5, 4.7] ["ask" "Ask first" 17.5, 14.0] ["bell" "The bell" 9.3, 4.7] ["dial" "The dial" 8.2, 4.7];'),
('"regulator" "the Tongue" [3.2, 1.6, 4.0], NOTHING => ["beat" "There and back" 9.3, 4.7];','"regulator" "the Tongue" [3.2, 1.6, 4.0], BODY => ["beat" "There and back" 74.6, 37.3] ["on" "On" 32.6, 28.0] ["off" "Off" 28.0, 14.0] ["slip" "The ring" 30.3, 16.3] ["motor" "Nobody" 37.3, 18.6];'),
('["rest" "What is left over" 32.6, 18.6];','["rest" "What is left over" 32.6, 18.6] ["lean" "By inches" 62.0, 46.6] ["egg" "Look what was in there" 51.3, 37.3];'),
('"stand" "the rolls" [6.4, 5.6, 5.8], CUBE | LOAD => ["roll" "Once through" 28.0, 14.0];','"stand" "the rolls" [6.4, 5.6, 5.8], CUBE | LOAD => ["roll" "Once through" 28.0, 14.0] ["twice" "And back" 70.0, 35.0] ["iron" "Only iron" 28.0, 14.0];'),
])
edit('works_great.rs',[
('''    /// so many grams of cloth have come out of the Store to be sewn on to something
    pub cloth: u64,
}''','''    /// so many grams of cloth have come out of the Store to be sewn on to something
    pub cloth: u64,
    /// the gates that the Pointsman has still to throw a lever for, in the order in which he has called: 0 to 3 the piers, 4 and 5 between the wheels, 6 the skip, 7 the drop
    levers: Vec<u8>,
}'''),
('cells: 0, cloth: 0 }','cells: 0, cloth: 0, levers: vec![] }'),
('''                ("regulator", _) => { self.keep(s, id, None); self.flow.tok_mut(id).c.slip_mut().looked = now; }
''',''),
('''            // ---- whoever beats time goes down the first pier after a day
            "regulator" => for (_, t) in self.kept(g, "regulator") {
                let off = g.tr("tongue.off");
                if now < self.flow.tok(t).c.slip().looked + 2_400_000 || !self.flow.room(g, off) || !self.flow.clear(g, off) { continue; }
                self.flow.put(t, off);
                self.flow.tok_mut(t).to = Some(g.st(ROWS[0].1[0]));
                moved = true;
            },
''',''),
('''            "two" => if let Some(t) = on { k.add("hold", 1.0, &[t], &[(f0, 1)]); },''','''            // (they hold somebody back for a minute, no longer, until their own head comes over the fire; and whoever has none on the river is let go)
            "two" => if let Some(t) = on {
                let much = self.head_is_over(g, k.d(t).lot).filter(|s| *s <= 60.0).map(|s| s / 60.0);
                if let Some(o) = k.add(if much.is_some() { "hold" } else { "let" }, 1.0, &[t], &[(f0, 1)]) { o.much = much; }
            },
            // ---- in the round window: somebody for a day, there and back once in every bar
            "regulator" => {
                if let Some(t) = self.flow.kept(s).next().map(|x| x.1.id) {
                    if self.flow.now >= k.d(t).looked + 2_400_000 { k.add("off", 1.0, &[t], &[(f0, 1)]); }
                    if k.v.is_empty() { k.add("beat", 1.0, &[t], &[]); }
                } else if let Some(t) = on { k.add("on", 1.0, &[t], &[]); } else if hand { k.add("motor", 1.0, &[], &[]); }
            }
            "points" => if let Some(p) = self.board.as_ref().and_then(|b| b.levers.first().copied()) { if let Some(o) = k.add("call", 1.0, &[], &[]) { o.place = p; } },'''),
('''            "headline" => self.round_goes(g, s, &run.toks, run.many),''','''            "regulator" => if let Some(t) = first {
                if option == "on" { self.flow.tok_mut(t).c.slip_mut().looked = now; }
                if matches!(option.as_str(), "on" | "beat") || self.leaves_a_great_one(g, s, t, None, 0).is_none() { self.keep(s, t, None); }
            },
            "points" => { let b = self.boards(); if !b.levers.is_empty() { b.levers.remove(0); } }
            "headline" => self.round_goes(g, s, &run.toks, run.many),'''),
('''                    let stays = matches!(post.make, "headline" | "weigh" | "cast" | "usher" | "pickup" | "old" | "rebuild");
                    if !stays { self.leaves_a_great_one(g, s, t, Some(n), 0); }''','''                    let stays = matches!(post.make, "headline" | "weigh" | "cast" | "usher" | "pickup" | "old" | "rebuild");
                    if !stays { let at = self.leaves_a_great_one(g, s, t, Some(n), 0); if at.is_some() && post.make == "regulator" { self.flow.tok_mut(t).to = Some(g.st(ROWS[0].1[0])); } }'''),
('''    fn d_order(&self, t: Tok) -> u32 {''','''    /// In how many seconds somebody's head comes over the slot, if it rides on the river or up to it.
    fn head_is_over(&self, g: &Graph, lot: u32) -> Option<f32> {
        let t = self.flow.toks.iter().find(|t| { let d = t.c.slip(); d.what == What::Head && d.lot == lot && matches!(t.at, Where::On(_)) })?;
        let ((w, um), old) = (self.flow.along(t.id)?, g.st("old"));
        let far = (g.ways[w as usize].um - um) as u64 + g.far(w, old)?;
        let slot = g.ways[g.tr("slot") as usize].um as u64;
        Some(far.saturating_sub(slot) as f32 / 1000.0 / g.ways[g.tr("river.slot") as usize].mm_s as f32)
    }
    fn d_order(&self, t: Tok) -> u32 {'''),
])
t=open(R+'works_great.rs').read()
# the Pointsman's levers: every time he sends somebody somewhere
t=t.replace("                self.flow.tok_mut(t).to = Some(row(k));\n","                self.flow.tok_mut(t).to = Some(row(k));\n                self.throws(k as u8);\n")
t=t.replace("                Letter::D => self.flow.tok_mut(t).to = Some(g.st(\"hat\")),","                Letter::D => { self.flow.tok_mut(t).to = Some(g.st(\"hat\")); self.throws(6); }")
t=t.replace("let s = self.is_pressed_by(g, &d); self.flow.tok_mut(t).to = Some(s); down += 1; }","let s = self.is_pressed_by(g, &d); self.flow.tok_mut(t).to = Some(s); down += 1; self.throws(7); }")
t=t.replace('''                    self.flow.tok_mut(t).to = g.find("points");''','''                    self.flow.tok_mut(t).to = g.find("points");
                    self.throws(5);''')
t=t.replace('''    /// Which of the presses somebody goes to''','''    /// He has called somebody, and will throw the lever for that gate. (If he has called half a dozen in one breath nobody counts whether he throws one for each.)
    fn throws(&mut self, gate: u8) {
        let b = self.boards();
        if b.levers.len() < 6 { b.levers.push(gate); }
    }
    /// Which of the presses somebody goes to''')
assert t.count('self.throws(')==4,t.count('self.throws(')
open(R+'works_great.rs','w').write(t)
