#!/usr/bin/env python3
# the one thing I need in the score that is not there: whoever was only a head has a trunk under them from some moment on
import sys
P=sys.argv[1]
s=open(P).read()
if 'pub fn whole(' in s: print('there already'); sys.exit()
a="    /// only a head: `seat` is the end of its neck\n    neck: bool,\n"
assert s.count(a)==1
s=s.replace(a,a+"    /// from then on there is a trunk under it again, and `seat` is the bottom of their spine\n    whole: Option<f32>,\n")
b="        self.holds[who as usize].neck = true;\n        t\n    }\n"
assert s.count(b)==1
s=s.replace(b,b+"""    /// Whoever was only a head ([`Score::perch`]) has a trunk under them from then on, and [`Score::seat`] is the bottom of their spine again: for whoever is put together.
    pub fn whole(&mut self, who: u8, t: f32) {
        self.holds[who as usize].whole = Some(t);
    }
""")
c="            out.neck = h.neck;\n"
assert s.count(c)==1
s=s.replace(c,"            out.neck = h.neck && h.whole.is_none_or(|w| t < w);\n")
open(P,'w').write(s); print('done')
