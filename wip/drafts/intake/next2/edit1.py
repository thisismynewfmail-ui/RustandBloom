R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
L='bloom_core/src/life/mill/look.rs'
sub(L,'''/// Everything there is to be seen of one works.
''','''/// What somebody has with them still who stands on a plate, on the way to one of the row behind the Intake: as that one will find it in its score (`station::Job::things`), and what each of it is.
#[derive(Clone, Debug, PartialEq)]
pub struct With {
    pub tok: Tok,
    pub job: Job,
    pub goods: Vec<(u8, Arc<Ware>)>,
}
/// Everything there is to be seen of one works.
''')
sub(L,'''    pub kept: Vec<(St, u16, Piece)>,
''','''    pub kept: Vec<(St, u16, Piece)>,
    pub with: Vec<With>,
''')
sub(L,'''        let kept = f.toks.iter().filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
''','''        let kept = f.toks.iter().filter_map(|t| if let Where::Kept(s, n) = t.at { Some((s, n, of(t))) } else { None }).collect();
        // ---- whoever stands on a plate has it all with them yet, and is seen to
        let next = |w: &bloom_mill::flow::Way| if let End::At(s) = w.to { ROW.iter().position(|r| *r == g.posts[s as usize].id) } else { None };
        let with = g.ways.iter().zip(&f.lanes).filter(|(w, _)| w.kind == Kind::Plate).filter_map(|(w, q)| Some((next(w)?, q))).flat_map(|(i, q)| q.q.iter().filter_map(move |(t, _)| self.what_they_carry(l, m, *t, i))).collect();
''')
sub(L,'''    /// What one of the row behind the Intake is about to take off somebody:''','''    /// What whoever stands on a plate has in their hands and over their shoulder; and, once that has been taken off them, only what they are holding out.
    fn what_they_carry(&self, l: Place, m: &Mill, tok: Tok, i: usize) -> Option<With> {
        let t = m.works.flow.get(tok)?;
        let who = t.c.who()?;
        let q = self.p(who);
        if q.hand.is_none() && (i > 0 || q.bag.is_empty() && q.closet.is_empty()) { return None; }
        let d = q.droid.as_deref()?;
        let mut job = Job { has: t.c.docket.has, tall: d.tall(), awake: d.on, kind: super::belongings::which_bag(who), ..Job::default() };
        let held = self.things_for(l, who, i, &mut job);
        let has = super::belongings::all_they_have(q, 0);
        let mut goods = vec![];
        for n in 0..station::THINGS as u8 {
            let v: Vec<_> = held.iter().filter(|h| h.n == n && (i == 0 || h.at == super::belongings::At::Hand)).filter_map(|h| has.iter().find(|x| x.at == h.at && x.it.id == h.id)).map(|x| x.it.clone()).collect();
            if v.is_empty() { job.things[n as usize] = Default::default(); } else { goods.push((n, Arc::new(Ware::Goods(v)))); }
        }
        Some(With { tok, job, goods })
    }
    /// What one of the row behind the Intake is about to take off somebody:''')
s=open(R+L).read()
s=s.replace('use bloom_mill::flow::{circuit, Graph, Ms, St, Tok, Token, Tr, Where};','use bloom_mill::flow::{circuit, End, Graph, Kind, Ms, St, Tok, Token, Tr, Where};')
s=s.replace('use bloom_mill::works::{Errand, Letter, What, ASIDE};','use bloom_mill::works::{Errand, Letter, What, ASIDE, ROW};')
open(R+L,'w').write(s)
B='bloom_core/src/life/mill/belongings.rs'
sub(B,'''/// Behind which hatch, or in which pocket: as the machines have it (`station::from`).
''','''/// What sort of bag somebody goes about with, the same from the street to the last of them: 1 a satchel, 2 one with a brass jaw, 3 a case (`station::porter`).
pub fn which_bag(who: Id) -> u8 {
    1 + (hash(who as u64, &[0xBA65]) % 3) as u8
}
/// Behind which hatch, or in which pocket: as the machines have it (`station::from`).
''')
Q='bloom_core/src/life/mill/run.rs'
sub(Q,'''        match o.option {
            "back" => self.things_to_give(l, who, false, j),''','''        if i == 0 { j.kind = super::belongings::which_bag(who); }
        match o.option {
            "back" => self.things_to_give(l, who, false, j),''')
W='bloom_godot/src/works_trial.rs'
sub(W,'''use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way, THEIRS};''','''use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way, With, THEIRS};''')
sub(W,'''        // ---- and everybody who is somebody in it, for whoever draws people
''','''        // ---- whoever is on the way to the first of the row has everything with them that he will find
        let with: Vec<With> = g.tr_of("weigh.porter").into_iter().flat_map(|w| &f.lanes[w as usize].q).filter_map(|(t, _)| {
            let d = self.toy.w.docket(*t)?;
            let mut job = Job { has: d.has, tall: d.cm as f32 / 100.0, awake: d.on, kind: belongings::which_bag(FOLK + d.lot), ..Job::default() };
            let mut goods = vec![];
            for n in 0..(d.pockets[0] as usize).min(THINGS) {
                let x = self.toy.thing(d.lot, 0, n);
                job.things[n] = Thing { from: if n == 0 { from::HAND_R } else { from::BAG }, ..thing(x) };
                goods.push((n as u8, Arc::new(Ware::Goods(vec![one_thing(x)]))));
            }
            (!goods.is_empty()).then_some(With { tok: *t, job, goods })
        }).collect();
        // ---- and everybody who is somebody in it, for whoever draws people
''')
sub(W,'''stations, ways, kept, power: f.power,''','''stations, ways, kept, with, power: f.power,''')
sub(W,'use bloom_mill::station::{Mind, Thing, THINGS};','use bloom_mill::station::{from, Job, Mind, Thing, THINGS};')
T='bloom_mill/src/toy.rs'
sub(T,'''{ *t = station::Thing { from: 1 + n as u8 % 12, ..(self.goods)(self.thing(who.lot, i, n)) }; }''','''{ *t = station::Thing { from: if i > 0 { 1 + n as u8 % 12 } else if n == 0 { station::from::HAND_R } else { station::from::BAG }, ..(self.goods)(self.thing(who.lot, i, n)) }; }''')
