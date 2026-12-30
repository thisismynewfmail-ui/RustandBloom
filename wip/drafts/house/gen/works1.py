R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:100])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('station/mod.rs',[
('''    pub const LOAD: u8 = 32;
    pub const NOTHING: u8 = 64;
''','''    pub const LOAD: u8 = 32;
    pub const NOTHING: u8 = 64;
    /// whoever is being made into something, on the table on which that is done, with all that belongs to it
    pub const WORK: u8 = 128;
'''),
('''pub fn by_id(id: &str) -> Option<&'static Make> {
    ALL.iter().find(|m| m.id == id)
}''','''/// The machine that is called that; and where there is none yet, what stands there in its place ([`crate::plinth`]).
pub fn by_id(id: &str) -> Option<&'static Make> {
    ALL.iter().find(|m| m.id == id).or_else(|| crate::plinth::ALL.iter().find(|m| m.id == id))
}'''),
])
edit('works.rs',[
('use crate::flow::{End, Flow, Graph, Kind, Ms, St, Tok, Token, Tr, Um, Where};','use crate::flow::{End, Flow, Graph, Hap, Kind, Ms, Nd, St, Tok, Token, Tr, Um, Where};'),
('''    /// something that was made here, or was in somebody's pocket
    Ware,
}
impl What {''','''    /// something that was made here, or was in somebody's pocket
    Ware,
    /// in a great house: a table for two that is empty; and one with whoever is being made into something, and all that belongs to it
    Table,
    Work,
}
impl What {'''),
('What::Load => LOAD, What::Frame | What::Ware => 0 }','What::Load => LOAD, What::Work => WORK, What::Frame | What::Ware | What::Table => 0 }'),
('''    /// nobody has said anything yet
    #[default]
    None,
}
impl Letter {''','''    /// nobody has said anything yet
    #[default]
    None,
    /// to be made into something; only in a great house. What, stands on the docket ([`Docket::how`])
    M,
}
impl Letter {'''),
("['A', 'B', 'C', 'D', 'H', 'S', 'K', 'X', 'W', '-'][self as usize]","['A', 'B', 'C', 'D', 'H', 'S', 'K', 'X', 'W', '-', 'M'][self as usize]"),
('"to be sold whole", "nobody has decided"][self as usize]','"to be sold whole", "nobody has decided", "to be made into something"][self as usize]'),
('''    /// a limb that is not good enough any more
    Mouth,
}''','''    /// a limb that is not good enough any more
    Mouth,
    /// what nobody has bought until four o'clock, in a great house: told back out of the brass; or over the Edge once more, and up another road
    Home, Again,
}'''),
('''    pub goes: u8,
}
impl Docket {''','''    pub goes: u8,
    /// of whoever is being made into something: so many boxes of their road they have been in, and then so many places on the proving floor
    #[serde(skip_serializing_if = "is_none")]
    pub at: u8,
}
fn is_none(n: &u8) -> bool {
    *n == 0
}
impl Docket {'''),
('''    pub const PLEADED: u8 = 16;
}''','''    pub const PLEADED: u8 = 16;
    /// they have been round under the square, in their own coat
    pub const SQUARE: u8 = 32;
}'''),
('''    fn joins(&mut self, o: Self) {
        self.slip_mut().grams += o.slip().grams;
    }
}''','''    fn joins(&mut self, o: Self) {
        self.slip_mut().grams += o.slip().grams;
    }
    /// Somebody comes off the river on to a table on which nobody is yet, and is the one who is being made into something from then on.
    fn sits_down(&mut self, o: Self) {
        let (d, o) = (self.slip_mut(), o.slip());
        (d.some, d.on, d.lot, d.letter, d.grams) = (true, o.on, o.lot, o.letter, d.grams + o.grams);
    }
}'''),
('''    #[serde(default)]
    pub last: Vec<(St, String)>,
}''','''    #[serde(default)]
    pub last: Vec<(St, String)>,
    /// what only a great house keeps in its head
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Box<crate::works_great::Board>>,
}'''),
('Works { flow: Flow::new(g), seed, rules, jobs: 0, steps: 0, last: vec![] }','Works { flow: Flow::new(g), seed, rules, jobs: 0, steps: 0, last: vec![], board: g.gears.is_some().then(Default::default) }'),
('''    // ------------------------------------------------------------- where to

    /// Where whoever''','''    /// The next thing that happens before `until`; none, and it is that time. Whatever a great house is asked on the way is answered here.
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        if g.gears.is_some() { self.next_in_a_great_one(g, until) } else { self.flow.next(g, until) }
    }

    // ------------------------------------------------------------- where to

    /// Where whoever'''),
('''    pub fn calls(&mut self, g: &Graph) {
''','''    pub fn calls(&mut self, g: &Graph) {
        // (there everybody is asked at every switch)
        if g.gears.is_some() { return; }
'''),
('''    pub fn quicker(&self, g: &Graph, s: St) -> f32 {
''','''    pub fn quicker(&self, g: &Graph, s: St) -> f32 {
        if g.gears.is_some() { return self.flow.pulse.slow(1.0); }
'''),
('''    pub fn runs_low(&self, g: &Graph, hall: usize) -> Low {
''','''    pub fn runs_low(&self, g: &Graph, hall: usize) -> Low {
        if g.gears.is_some() { return self.runs_low_in_a_great_one(g, hall); }
'''),
('''    pub fn keeps_house(&mut self, g: &Graph) {
''','''    pub fn keeps_house(&mut self, g: &Graph) {
        if g.gears.is_some() { return self.keeps_a_great_house(g); }
'''),
('''    pub fn settles(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
''','''    pub fn settles(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        if g.gears.is_some() { return self.settles_in_a_great_one(g, s); }
'''),
('''    pub fn offers_to(&self, g: &Graph, s: St, hand: bool) -> Vec<Offer> {
''','''    pub fn offers_to(&self, g: &Graph, s: St, hand: bool) -> Vec<Offer> {
        if g.gears.is_some() { return self.offers_in_a_great_one(g, s, hand); }
'''),
('''    fn way_out(&self, g: &Graph, s: St, id: Tok, n: Option<u8>) -> Option<Tr> {
''','''    fn way_out(&self, g: &Graph, s: St, id: Tok, n: Option<u8>) -> Option<Tr> {
        if g.gears.is_some() { return self.way_out_of_a_great_one(g, s, id, n); }
'''),
('''    pub fn deed_at(&mut self, g: &Graph, s: St, option: &str, d: Deed, back: Um) -> Did {
''','''    pub fn deed_at(&mut self, g: &Graph, s: St, option: &str, d: Deed, back: Um) -> Did {
        if g.gears.is_some() { return self.deed_in_a_great_one(g, s, option, d, back); }
'''),
('''    pub fn over(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
''','''    pub fn over(&mut self, g: &Graph, s: St) -> Vec<Left<C>> {
        if g.gears.is_some() { return self.over_in_a_great_one(g, s); }
'''),
('''    pub fn frames(&self) -> usize {
        self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed || d.what == What::Frame }).count()
    }''','''    pub fn frames(&self) -> usize {
        self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.framed || d.what == What::Frame }).count()
    }
    /// And every table, in a great house.
    pub fn tables(&self) -> usize {
        self.flow.toks.iter().filter(|t| matches!(t.c.slip().what, What::Table | What::Work)).count()
    }'''),
('''            let rail = |w: Tr| g.ways[w as usize].kind == Kind::Rail || matches!(g.ways[w as usize].id.as_str(), "in.furnace" | "out.furnace");
            match t.at {''','''            let rail = |w: Tr| g.ways[w as usize].kind == Kind::Rail || matches!(g.ways[w as usize].id.as_str(), "in.furnace" | "out.furnace");
            if g.gears.is_some() { self.is_in_its_place(g, t)?; continue; }
            match t.at {'''),
])
# what others of the same crate need of works.rs
t=open(R+'works.rs').read()
for a in ['    fn kept(&self, g: &Graph, id: &str) -> Vec<(u16, Tok)> {','    fn owed(&self, g: &Graph, s: St, ok: impl Fn(&str) -> bool) -> Option<Tr> {','    fn done_with(&mut self, g: &Graph, s: St, id: Tok) {','    fn frame(&mut self) -> Tok {','    fn frames_them(&mut self, s: St, id: Tok) {','    fn frame_goes(&mut self, g: &Graph, s: St) {','    fn round_goes(&mut self, g: &Graph, s: St, toks: &[Tok], many: u32) {']:
    assert t.count(a)==1,(t.count(a),a); t=t.replace(a,a.replace('    fn ','    pub(crate) fn '))
open(R+'works.rs','w').write(t)
