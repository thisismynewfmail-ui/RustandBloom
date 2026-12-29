#!/usr/bin/env python3
"""The way from the desk to the station and back: whoever has it done with one of their own hands her in over the scales, and both come up again."""
import sys
L='/home/user/RustandBloom/rust/crates/bloom_core/src/life/'
def edit(name, pairs):
    p=L+name; s=open(p).read(); was=s
    for a,b in pairs:
        if b in s: continue
        n=s.count(a)
        if n!=1: print('NOT', name, n, repr(a[:90])); sys.exit(1)
        s=s.replace(a,b)
    return p,s,was
out=[]
out.append(edit('double.rs',[
('''    /// where it is to work, if a house has it made for itself: then there is a body with it
    pub post: Option<(Place, Role)>,
}''','''    /// where it is to work, if a house has it made for itself: then there is a body with it
    pub post: Option<(Place, Role)>,
    /// what she was on when she was handed in, as long as she is on her way to where it is done
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<Left>,
}'''),
('''    own: [f32; 5],
}

/// Somebody is being made a second time.''','''    own: [f32; 5],
}
impl Left {
    /// They open the collar. What she was on stands by the wall; and she has to be able to see.
    pub fn off(d: &mut Droid) -> Option<Left> {
        if !d.on || d.charge < 0.2 {
            (d.on, d.boot, d.charge) = (true, 0.0, d.charge.max(0.4));
        }
        d.torso.is_some().then(|| Left { torso: d.torso.take(), limbs: std::mem::take(&mut d.limbs), own: std::mem::take(&mut d.own) })
    }
}

/// Somebody is being made a second time.'''),
('''        let left = d.torso.is_some().then(|| Left { torso: d.torso.take(), limbs: std::mem::take(&mut d.limbs), own: std::mem::take(&mut d.own) });
        if !d.on || d.charge < 0.2 {
            // (she has to be able to see)
            (d.on, d.boot, d.charge) = (true, 0.0, d.charge.max(0.4));
        }
''','''        let left = Left::off(d);
'''),
('''        let mut form = form;
        if form.kind == Kind::Moved {''','''        let mut form = form;
        let left = form.left.take();
        if form.kind == Kind::Moved {'''),
('''        self.works.copies.push(Copying { no, lot: l, form, who, coins, run, seed, said, seen: now, ..Copying::default() });''','''        self.works.copies.push(Copying { no, lot: l, form, who, coins, run, station: run == Run::Works, seed, said, seen: now, left, ..Copying::default() });'''),
('''                Run::Over => if now - c.opened > 90.0 || c.opened <= 0.0 { self.is_cleared(no) },''','''                // (out of a station it is a long way up)
                Run::Over => if if c.station { now - c.opened.max(c.seen) > 2.0 * DAY } else { now - c.opened > 90.0 || c.opened <= 0.0 } { self.is_cleared(no) },'''),
('''            if who == PLAYER {
                self.works.word.push((Tone::Gift, format!("They give you a box the size of a fist. It says something, in {}'s voice.", self.p(of).given)));
            }
            return;''','''            self.is_told_so(&c, of, of);
            return;'''),
('''        if who == PLAYER {
            let (a, b) = (self.p(first).given.clone(), self.p(second).name());
            let line = if moved { format!("{b} has been moved, they say, and looks at you out of a new head.") } else { format!("{a} is in the one frame, and {b} is in the other. They both look at you.") };
            self.works.word.push((Tone::Gift, line));
        }
    }''','''        // (and out of a station they are not to be had before they have come up)
        if !c.station {
            self.is_told_so(&c, first, second);
        }
    }
    /// Whoever has paid for it is told, if it is the one who looks for word of such things.
    fn is_told_so(&mut self, c: &Copying, first: Id, second: Id) {
        if c.who != PLAYER {
            return;
        }
        let (a, b) = (self.p(first).given.clone(), self.p(second).name());
        let line = match c.form.kind {
            Kind::Voice => format!("They give you a box the size of a fist. It says something, in {a}'s voice."),
            Kind::Moved => format!("{b} has been moved, they say, and looks at you out of a new head."),
            _ if c.station => format!("{a} and {b} have come up, side by side. They both look at you."),
            _ => format!("{a} is in the one frame, and {b} is in the other. They both look at you."),
        };
        self.works.word.push((Tone::Gift, line));
    }'''),
('''                // it goes along with her: there is nobody else who would carry it
                s.goes_with_her(second, first, &mut c.dice(0x40E));
            }
        });
    }''','''                // it goes along with her: there is nobody else who would carry it
                s.goes_with_her(second, first, &mut c.dice(0x40E));
            }
        });
        if c.station {
            self.is_told_so(&c, first, second);
        }
    }'''),
]))
for p,s,was in out:
    if s!=was: open(p,'w').write(s); print('changed',p)
