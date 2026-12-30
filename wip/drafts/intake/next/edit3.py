R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next/b/rust/crates/'
def sub(f,a,b,n=1):
    s=open(R+f).read()
    if s.count(a)<1: print('NOT FOUND',f,a[:80]); return
    if s.count(a)>1 and n==1: print('MANY',f,s.count(a),a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
T='bloom_mill/src/toy.rs'
sub(T,'''    pub made: Option<fn(u32) -> (u16, u32, u8)>,
}
''','''    pub made: Option<fn(u32) -> (u16, u32, u8)>,
    /// and what the things are like that they have with them, each out of a number of its own; and which number each of those has that have been taken off somebody, by its docket
    pub goods: fn(u64) -> station::Thing,
    pub of: HashMap<Tok, u64>,
}
/// One of the things with which every station can be tried out.
fn common(n: u64) -> station::Thing {
    station::Thing::common(station::COMMON[(n >> 20) as usize % station::COMMON.len()].0)
}
''')
s=open(R+T).read()
s=s.replace('trace: false, made: None','trace: false, goods: common, of: HashMap::new(), made: None')
open(R+T,'w').write(s)
sub(T,'''    fn soul(&mut self, at: u64) -> Docket {''','''    /// The number of the n-th thing that the i-th of the row finds on whoever has that lot.
    pub fn thing(&self, lot: u32, i: usize, n: usize) -> u64 {
        mix(self.seed ^ (lot as u64) << 9 ^ (i * 8 + n) as u64)
    }
    fn soul(&mut self, at: u64) -> Docket {''')
sub(T,'''{ let c = &station::COMMON[(mix(self.seed ^ (who.lot as u64) << 9 ^ (i * 8 + n) as u64) >> 20) as usize % station::COMMON.len()]; *t = station::Thing { from: 1 + n as u8 % 12, ..station::Thing::common(c.0) }; }''','''{ *t = station::Thing { from: 1 + n as u8 % 12, ..(self.goods)(self.thing(who.lot, i, n)) }; }''')
sub(T,'''                if let Some(q) = j.things.get_mut(*n as usize) { *q = station::Thing { to, ..station::Thing::common(station::COMMON[*t as usize % 12].0) }; }''','''                let is = if to == out::HALL { station::Thing { size: [0.24, 0.29, 0.26], mass: 5.0, sort: station::sort::SOMEBODY, ..station::Thing::default() } } else { (self.goods)(self.of.get(t).copied().unwrap_or(*t as u64)) };
                if let Some(q) = j.things.get_mut(*n as usize) { *q = station::Thing { to, ..is }; }''')
sub(T,'''                    let t = self.w.takes_off(&self.g, s, from, k, grams, goes);
''','''                    let (lot, i) = (self.w.flow.tok(from).c.0.lot, ROW.iter().position(|r| *r == id).unwrap_or(0));
                    let t = self.w.takes_off(&self.g, s, from, k, grams, goes);
                    self.of.insert(t, self.thing(lot, i, k as usize));
''')
W='bloom_godot/src/works_trial.rs'
sub(W,'''use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way};
use bloom_core::life::mill::{Bulk, Load, Ware};
''','''use bloom_core::life::item::Stack;
use bloom_core::life::mill::belongings;
use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way, THEIRS};
use bloom_core::life::mill::{Bulk, Load, Ware};
''')
sub(W,'''/// The house, in a meadow.
struct Meadow''','''/// One of the things that whoever comes in there has with them: the same out of the same number.
fn one_thing(n: u64) -> Stack {
    let v = belongings::what_people_have(n >> 6);
    v[(n & 63) as usize % v.len()].clone()
}
/// And what a machine has to know of it.
fn thing(n: u64) -> Thing {
    let s = one_thing(n);
    Thing { size: belongings::size_of(&s).into(), mass: s.mass(), sort: belongings::sort_of(&s), dear: (hash01(n, &[3]) * 255.0) as u8, ..Thing::default() }
}

/// The house, in a meadow.
struct Meadow''')
sub(W,'use bloom_mill::station::Mind;','use bloom_mill::station::{Mind, Thing, THINGS};')
sub(W,'use bloom_mill::works::{Docket, Rules, What, ASIDE};','use bloom_mill::works::{Docket, Rules, What, ASIDE, ROW};')
sub(W,'''    if !words("alone").is_empty() {''','''    toy.goods = thing;
    if !words("alone").is_empty() {''')
sub(W,'''            What::Ware => Seen::Ware(''','''            What::Ware if self.toy.of.contains_key(&t) => Seen::Ware(Arc::new(Ware::Goods(vec![one_thing(self.toy.of[&t])]))),
            What::Ware => Seen::Ware(''')
sub(W,'''.filter(|t| t.0 < ASIDE).filter_map(|t| Some((t.0, self.piece(t.1)?))).collect(), ha''','''.filter(|t| t.0 < ASIDE).filter_map(|t| Some((t.0, self.piece(t.1)?))).chain(self.theirs(i as St, r)).collect(), ha''')
sub(W,'''    fn piece(&self, t: Tok) -> Option<Piece> {''','''    /// What whoever stands before one of the row has with them still.
    fn theirs(&self, s: St, r: &Run) -> Vec<(u8, Piece)> {
        let Some(i) = ROW.iter().position(|o| *o == self.toy.g.posts[s as usize].id) else { return vec![] };
        let Some(d) = r.toks.first().and_then(|t| self.toy.w.docket(*t)) else { return vec![] };
        (0..d.pockets[i].min(THINGS as u8)).filter(|n| r.things.iter().all(|t| t.0 != *n)).map(|n| {
            let g = Ware::Goods(vec![one_thing(self.toy.thing(d.lot, i, n as usize))]);
            (n, Piece { tok: THEIRS | (s as Tok) << 8 | n as Tok, what: What::Ware, is: Seen::Ware(Arc::new(g)), plate: Plate::default(), to: None })
        }).collect()
    }
    fn piece(&self, t: Tok) -> Option<Piece> {''')
sub(W,'use bloom_mill::flow::{circuit, Ms, Runs, St, Tok, Where};','use bloom_mill::flow::{circuit, Ms, Run, Runs, St, Tok, Where};')
