"""Castings of somebody: a field on Held, two words in the score. Said twice it does nothing the second time. usage: iron.py <root of the crate>"""
import sys
root = sys.argv[1]
def edit(f, mark, pairs):
    p = f"{root}/{f}"
    s = open(p).read()
    if mark in s:
        print("already in", f); return
    for a, b in pairs:
        assert s.count(a) == 1, (f, s.count(a), a)
        s = s.replace(a, b)
    open(p, "w").write(s)
    print("patched", f)
edit("src/body.rs", "pub iron: Option<(u8, f32)>", [(
"""    /// what is being done to their face
    pub mask: Mask,
""",
"""    /// what is being done to their face
    pub mask: Mask,
    /// they are nobody, but a casting in the shape of the first of those in it, as far as these parts go (`Part::bit`), and so hot, 0 cold .. 1 white; below nought nothing has
    /// been poured yet, and nothing is to be seen ([`crate::score::Score::casting`])
    pub iron: Option<(u8, f32)>,
""")])
edit("src/score.rs", "iron: Option<(u8, Track)>", [(
"""    /// a block: `seat` is its middle
    block: f32,
""",
"""    /// a block: `seat` is its middle
    block: f32,
    /// nobody: a casting of the first of them, of such parts, and how hot it is
    iron: Option<(u8, Track)>,
"""), (
"""            out.block = h.block;
""",
"""            out.block = h.block;
            out.iron = h.iron.as_ref().map(|i| (i.0, i.1.at(t)));
"""), (
"""
#[cfg(test)]
mod tests {
""",
"""
// ---- castings (`station/book.rs`)
impl Score {
    /// Whoever comes after them all, `who`, is nobody: a casting in iron, in the shape of the first of them, with only such parts of them as `has` says (`Part::bit`), standing however
    /// it is held. It is not there before it [`Score::glows`]; and it is alive in no way.
    pub fn casting(&mut self, who: u8, has: u8) {
        while self.holds.len() <= who as usize { self.holds.push(HoldPart::default()); }
        self.holds[who as usize].iron = Some((has, Track(vec![Key { t: 0.0, v: -1.0, e: Ease::Line }])));
    }
    /// So hot is it from then on: 0 cold .. 1 white. Below nought it is gone again.
    pub fn glows(&mut self, who: u8, t: f32, long: f32, heat: f32) {
        if let Some((_, k)) = &mut self.holds[who as usize].iron { k.go(t, long, heat, Ease::Line); }
        self.until(t + long);
    }
}

#[cfg(test)]
mod tests {
""")])
