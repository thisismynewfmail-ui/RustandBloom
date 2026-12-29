# the bags on the way to the porter, and what is in people's hands (needs station::porter::{carried, bag_alone})
R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
W='bloom_mill/src/ways.rs'
sub(W,'''    /// a round one that runs in a slot, with a shoe of felt on it
    Disc,
}
impl Carrier {
    pub const ALL: [Carrier; 7] = [Carrier::Cup, Carrier::Tray, Carrier::Basket, Carrier::Peg, Carrier::Tub, Carrier::Plate, Carrier::Disc];
    pub fn word(self) -> &'static str {
        ["cup", "tray", "basket", "peg", "tub", "plate", "disc"][self as usize]
    }''','''    /// a round one that runs in a slot, with a shoe of felt on it
    Disc,
    /// what whoever stands on such a one has over their shoulder, or in their hand (`station::porter`)
    Satchel,
    Jaw,
    Case,
}
impl Carrier {
    pub const ALL: [Carrier; 10] = [Carrier::Cup, Carrier::Tray, Carrier::Basket, Carrier::Peg, Carrier::Tub, Carrier::Plate, Carrier::Disc, Carrier::Satchel, Carrier::Jaw, Carrier::Case];
    pub const BAGS: [Carrier; 3] = [Carrier::Satchel, Carrier::Jaw, Carrier::Case];
    pub fn word(self) -> &'static str {
        ["cup", "tray", "basket", "peg", "tub", "plate", "disc", "satchel", "jaw", "case"][self as usize]
    }''')
sub(W,'''            Kind::Plate => &[Carrier::Disc],
''','''            Kind::Plate if w.id == "weigh.porter" => &[Carrier::Disc, Carrier::Satchel, Carrier::Jaw, Carrier::Case],
            Kind::Plate => &[Carrier::Disc],
''')
G='bloom_godot/src/works_ways.rs'
sub(G,'''for c in Carrier::on(w) { more(Bears::On(*c), if *c == Carrier::Tub { 2 } else { k }); }''','''for c in Carrier::on(w) { more(Bears::On(*c), if *c == Carrier::Tub { 2 } else if Carrier::BAGS.contains(c) { 4 } else { k }); }''')
sub(G,'''                    held.fight *= 0.35;
                }
''','''                    held.fight *= 0.35;
                    self.has_with_them(h, m, yard, p, r, room, &mut held);
                }
''')
sub(G,'''    /// In a wire basket on a wire: on the bottom of it,''','''    /// What whoever stands on such a plate is holding, and the bag that they have over their shoulder or in their hand: the very same, and in the same place, as the first of the row finds it in his first second
    /// (`station::porter::carried`).
    #[allow(clippy::too_many_arguments)]
    fn has_with_them(&mut self, h: &Here, m: &mut Moment, yard: &Yard, p: &Piece, r: &Rider, room: &Affine3A, held: &mut Held) {
        let Some(w) = h.look.with.iter().find(|w| w.tok == p.tok).filter(|_| r.shown) else { return };
        let c = porter::carried(&w.job);
        for (i, at) in c.wrists.into_iter().enumerate() {
            let Some(at) = at else { continue };
            held.pins.push(([J::WristL, J::WristR][i], at, 1.0));
            held.fist[i] = Some(if w.job.awake { 0.86 } else { 0.45 });
        }
        if let Some((n, at)) = c.bag {
            let at = r.at * at;
            self.adds(yard, r.tr, Bears::On(Carrier::BAGS[n as usize % 3]), at, Quat::IDENTITY, true, 0.0, 0.0, 0);
        }
        for (n, at) in c.things {
            let Some(g) = w.goods.iter().find(|g| g.0 == n) else { continue };
            let q = Piece { tok: theirs(p.tok, n), what: What::Ware, is: Seen::Ware(g.1.clone()), plate: Default::default(), to: None };
            m.lies(h, &q, h.key(3) | WAY, *room * at);
        }
    }

    /// In a wire basket on a wire: on the bottom of it,''')
