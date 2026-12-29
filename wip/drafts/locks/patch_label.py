p='/tmp/claude-0/s/988394540130/scratchpad/copy/locks/rust/crates/bloom_mill/src/station/broker.rs'
t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(a[:100],t.count(a))
    t=t.replace(a,b)
r('''        if how == How::Whose && self.asked < 4 && (self.asked == 0 || self.lots.len() < 5 || s.dice.chance(0.55)) { self.asked += 1; end = self.asks(s, l, end); }''','''        // (of eight she asks after half; but always after the one they would have liked to keep)
        if how == How::Whose && (l.i == self.j.place || self.asked < 3 && (self.lots.len() < 5 || s.dice.chance(0.45))) { self.asked += 1; end = self.asks(s, l, end); }''')
r('''            until(s, &mut self.glass, turn);
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.06 + s.dice.clone().range(-0.05, 0.05), 1.71 + s.dice.clone().range(-0.05, 0.03), 0.30)), 0.22, Ease::Snap);
            if !l.big { let t = turn + 0.05; self.frees(s, false, l, t); }
            turn + (0.12 + 0.5 * self.j.cruel) * q''','''            until(s, &mut self.glass, turn);
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.06 + s.dice.clone().range(-0.05, 0.05), 1.71 + s.dice.clone().range(-0.05, 0.03), 0.30)), 0.22, Ease::Snap);
            if !l.big { let t = turn + 0.05; self.frees(s, false, l, t); }
            // (there is something on nearly everything, if one has a glass: it is read as well)
            if how == How::Aloud && !matches!(l.sort, sort::STUFF | sort::MONEY | sort::FOOD) && s.dice.chance(0.75) {
                self.says(s, turn + 0.30, "label");
                self.faces(s, turn + 0.15, 0.25, -5.0, -7.0);
                self.faces(s, turn + 0.45, 0.80, 6.0, -7.0);
                s.to(&mut self.glass, Spot::At(Vec3::new(0.05, 1.70, 0.32)), 0.16, Ease::Soft);
                s.to(&mut self.glass, Spot::At(Vec3::new(-0.13, 1.70, 0.32)), 0.90, Ease::Line);
                self.glass.t
            } else { turn + (0.12 + 0.5 * self.j.cruel) * q }''')
r('''        // (and out of a book)
''','''        // (what is scratched, stamped or sewn into whatever it is)
        l(Head, "label", Any, "\\"Made in this house.\\" So were we all."),
        l(Head, "label", Exact, "\\"Not to be taken out of the canteen.\\" It has been taken out of the canteen."),
        l(Head, "label", Fond, "Two letters, and a plus between them. Oh, look at that."),
        l(Head, "label", Sour, "\\"For long service.\\" It doesn't say how long."),
        l(Head, "label", Soft, "\\"Come back soon.\\" It's nearly rubbed off."),
        l(Head, "label", Keen, "\\"Do not open.\\" It's been opened! Somebody's opened it!"),
        // (and out of a book)
''')
open(p,'w').write(t)
