"""my lines in life/mill/mod.rs, look.rs, shop.rs: patch.py <folder of life/mill>. Does nothing twice; says what it could not do."""
import sys, os, shutil
R=sys.argv[1]; bad=[]
def ed(name, subs):
    p=os.path.join(R,name); s=open(p).read(); was=s
    for a,b in subs:
        if b in s and (a in b or a not in s): continue
        if s.count(a)!=1: bad.append((name, s.count(a), a[:90])); continue
        s=s.replace(a,b)
    if s!=was: open(p,'w').write(s); print('patched', name)
ed('mod.rs',[
('''pub mod fitted;
''','''pub mod fitted;
pub mod copies;
'''),
('''#[cfg(test)]
mod lives;
''','''#[cfg(test)]
mod lives;
#[cfg(test)]
mod proofs;
'''),
('''//! * `deeds.rs`: what a score says is done, done, by the functions that do such things anywhere else.
''','''//! * `deeds.rs`: what a score says is done, done, by the functions that do such things anywhere else; `copies.rs`: the same for whoever is made a second time.
'''),
('''    Reel { lot: u32, who: Id, name: String, share: f32, lines: Vec<String> },
''','''    Reel { lot: u32, who: Id, name: String, share: f32, lines: Vec<String>, #[serde(default)] gone: Box<deeds::Combed> },
'''),
('''    pub kind: u16,
    pub how: String,
}

/// Something in the Store with a ticket on it.
''','''    pub kind: u16,
    pub how: String,
    /// what is written on the form, if it is to be copied; and where it is to be put up, if it is for a lamp or a till
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<Box<super::double::Form>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Spot>,
}
/// A place for a head somewhere in the town (`berths::Place`), as it is written on an order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub prop: u32,
    pub place: u8,
    pub kind: u16,
    pub at: [f32; 3],
    pub yaw: f32,
    /// the house that will have the papers
    pub lot: Option<u16>,
}
impl Spot {
    pub fn of(q: &berths::Place, lot: Option<u16>) -> Spot {
        Spot { prop: q.prop, place: q.place, kind: q.kind, at: q.at, yaw: q.yaw, lot }
    }
    pub fn place(&self) -> berths::Place {
        berths::Place { prop: self.prop, place: self.place, kind: self.kind, at: self.at, yaw: self.yaw, lot: self.lot, tier: 2 }
    }
}
/// Something that somebody can put their hand on: a station, a way, a whole floor, one of the mains (`flow::circuit`), or the one that stops all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lever { Station(St), Way(Tr), Floor(i8), Mains(u8), All }

/// Something in the Store with a ticket on it.
'''),
('''    /// who has come down there with a coat on
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guests: Vec<crew::Guest>,
}
''','''    /// who has come down there with a coat on
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guests: Vec<crew::Guest>,
    /// somebody has been near enough to look, and it is as full as it has always been (`fitted.rs`)
    #[serde(default)]
    pub full: bool,
    /// what the Clerk has been asked, and about which lot
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asks: Vec<(String, u32)>,
    /// what somebody has stopped, who, and when
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stopped: Vec<(Lever, Id, Ms)>,
    /// which shift it is, and how many grams have gone through teeth, rolls and fire in it; when the hooter last went; and whoever chews has their dinner
    #[serde(default)]
    pub shift: (i64, u64),
    #[serde(default)]
    pub hooter: Ms,
    #[serde(default)]
    pub dinner: bool,
}
impl Mill {
    pub(in crate::life) fn new(house: u8, works: Works<Cargo>, names: [Vec<String>; 2], seen: f64) -> Mill {
        Mill {
            house, works, names, seen, zero: (seen, 0, 0.0), tasks: vec![], gate: vec![], lots: vec![], orders: vec![], store: vec![], tank: [0; 8], off: vec![], built: vec![], crew: vec![], hired: 0,
            minds: vec![], guests: vec![], full: false, asks: vec![], stopped: vec![], shift: (0, 0), hooter: 0, dinner: false,
        }
    }
}
'''),
('''    /// what has just been said there, and who may speak next
    #[serde(skip)]
    pub ear: talk::Ear,
}
''','''    /// what has just been said there, and who may speak next
    #[serde(skip)]
    pub ear: talk::Ear,
    /// how far the scores have been listened to: at which station, by the seed of the job
    #[serde(skip)]
    pub told: Vec<(St, u64, Ms)>,
    /// where the eyes are of whoever is looking on
    #[serde(skip)]
    pub eye: Option<Vec3>,
    /// which rack in the house is which place on the wall, once somebody has counted them; none, where there is none
    #[serde(skip)]
    pub racks: FxHashMap<Place, Vec<Option<berths::Place>>>,
    /// when each station was last done with somebody
    #[serde(skip)]
    pub over: FxHashMap<(Place, St), Ms>,
    /// where the player has been, and when
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub been: Vec<(Place, f64)>,
}
'''),
('''    pub fn at_mut(&mut self, l: Place) -> Option<&mut Mill> {
        self.all.iter_mut().find(|m| m.0 == l).map(|m| &mut m.1)
    }
''','''    pub fn at_mut(&mut self, l: Place) -> Option<&mut Mill> {
        self.all.iter_mut().find(|m| m.0 == l).map(|m| &mut m.1)
    }
    /// Has anybody been there in the last days? (There the carts come as they come to a great house; everywhere else they are on short time.)
    pub fn lately(&self, l: Place, now: f64) -> bool {
        self.watched == Some(l) || self.been.iter().any(|b| b.0 == l && now - b.1 < 3.0 * DAY)
    }
'''),
('''                Ware::Likeness { who, .. } | Ware::Reel { who, .. } | Ware::Voice { who, .. } | Ware::Grafted { who, .. } => re(who),''','''                Ware::Reel { who, gone, .. } => { re(who); gone.rename(re); }
                Ware::Likeness { who, .. } | Ware::Voice { who, .. } | Ware::Grafted { who, .. } => re(who),'''),
('''        for o in &mut self.orders { re(&mut o.by); }
''','''        for o in &mut self.orders { re(&mut o.by); if let Some(f) = &mut o.form { re(&mut f.of); f.into.iter_mut().for_each(|l| l.rename(re)); } }
        for s in &mut self.stopped { re(&mut s.1); }
'''),
('''pub const BUILT: u32 = 0xFFF0_0000;
''','''pub const BUILT: u32 = 0xFFF0_0000;
/// And this is nobody's either: whoever has it stands in the hall upstairs, and waits for the scales.
pub const GATE: u32 = 0xFFE0_0000;
'''),
('''use bloom_mill::flow::{Graph, Ms, St};
''','''use crate::time::DAY;
use crate::world::berths;
use bloom_mill::flow::{Graph, Ms, St, Tr};
'''),
('''use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
''','''use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
'''),
])
ed('mod.rs',[
('''    /// the order it is for; 0 for none
    pub order: u32,
}
''','''    /// the order it is for; 0 for none
    pub order: u32,
    /// what it will come to, if letters are given there
    pub letter: Letter,
}
'''),
])
ed('look.rs',[
('''    /// somebody, in whatever shape they are: their puppet has the rest
    Soul(Id),
''','''    /// somebody, in whatever shape they are: their puppet has the rest
    Soul(Id),
    /// two of them in one block
    Pair(Id, Id),
'''),
('''            // (of two who are only to be had together one sees whoever was there first)
            It::Soul(id) | It::Pair(id, _) => Seen::Soul(*id),
''','''            It::Soul(id) => Seen::Soul(*id),
            It::Pair(a, b) => Seen::Pair(*a, *b),
'''),
('''use super::{Bulk, Cargo, Id, It, Place, Ware};
use crate::droid::Lump;
use bloom_mill::flow::{St, Tok, Tr};
use bloom_mill::station::{Job, Mind};
use bloom_mill::works::{Errand, Letter, What};
use std::sync::Arc;
''','''use super::victims::mind_of;
use super::{Bulk, Cargo, Id, It, Mill, Place, Ware};
use crate::civ::own::mill::layout;
use crate::droid::Lump;
use crate::life::live::Live;
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::world::berths;
use crate::world::props::p;
use bloom_mill::flow::{Graph, Ms, St, Tok, Token, Tr, Where};
use bloom_mill::station::{self, Job, Mind};
use bloom_mill::works::{Errand, Letter, What};
use glam::Vec3;
use std::sync::Arc;
'''),
])
s=open(os.path.join(R,'look.rs')).read()
if 'filled in' not in s:
    open(os.path.join(R,'look.rs'),'w').write(s.rstrip()+'\n'+open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'look_add.rs')).read()); print('patched look.rs, the rest')
for n in ['run.rs','deeds.rs','routes.rs','fitted.rs','copies.rs','ledger.rs','proofs.rs']:
    a=os.path.join(os.path.dirname(os.path.abspath(__file__)),n)
    if os.path.exists(a): shutil.copyfile(a, os.path.join(R,n)); print('copied', n)
for b in bad: print('NOT DONE', b)
