//! Who is a cuckoo, and whose face they have on.
//!
//! One of them is a person like any other to everything that has to do with people: they are somewhere, they are on an errand, they see and hear and speak. What they are besides stands in [`Cuckoo`]. As long as they
//! have a face on ([`Mask`]), everything that anybody can see, hear or look up about them is what it would be of the man it was taken from; what is their own is put by, and is there again when it comes off.
//!
//! A face is taken off a man who lives somewhere else, and only men's: a woman they would have taken along. He knows nothing of it. That he exists is the weak spot in it.

use crate::body::cuckoo::{Caste, Figure};
use crate::body::hair::HairStyle;
use crate::body::wardrobe::Outfit;
use crate::genome::Genome;
use crate::life::person::{Id, Person, Role};
use crate::life::society::Society;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// What there is to one of them over and above being somebody.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cuckoo {
    pub caste: Caste,
    pub seed: u32,
    /// the place their nest is (`Society::nests`)
    pub nest: u16,
    /// whose face they have on
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Box<Mask>>,
    /// what it is about in its own house (`duty.rs`), and what it has been told to be about next
    #[serde(default)]
    pub duty: super::duty::Duty,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bid: Option<super::duty::Duty>,
    /// what it has gone out for, if it has (`sortie.rs`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<Box<super::sortie::Sortie>>,
    /// where it has just come along, for whoever it has on a lead
    #[serde(skip)]
    pub trail: Vec<[f32; 3]>,
}
/// A face, and what of one's own lies under it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mask {
    /// the man it was taken from
    pub of: Id,
    pub since: f64,
    /// how far it has come loose: 0 it sits .. 1 it is off, whoever is looking
    #[serde(default)]
    pub slip: f32,
    /// who has begun to wonder about him, and how far they have got with it: 1 they know
    #[serde(default)]
    pub doubts: std::collections::BTreeMap<Id, f32>,
    /// when a dog last went round him in a circle, in the world's minutes
    #[serde(default)]
    pub shied: f64,
    own: Own,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Own {
    given: String,
    family: String,
    culture: u8,
    genome: Genome,
    hair: HairStyle,
    wear: Outfit,
    fat: f32,
    muscle: f32,
    role: Role,
    tags: Vec<String>,
}

impl Cuckoo {
    /// Somebody has another number from now on.
    pub(in crate::life) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        use super::duty::Duty;
        if let Some(m) = &mut self.mask {
            re(&mut m.of);
            m.doubts = std::mem::take(&mut m.doubts).into_iter().map(|(mut id, k)| { re(&mut id); (id, k) }).collect();
        }
        if let Some(s) = &mut self.out { re(&mut s.mark) }
        for d in [Some(&mut self.duty), self.bid.as_mut()].into_iter().flatten() { if let Duty::Speak(w) | Duty::Lead(w) | Duty::Hunt(w) = d { re(w) } }
    }
    pub fn figure(&self) -> Option<Figure> {
        self.mask.is_none().then(|| Figure::of(self.caste, self.seed))
    }
}

/// What they call one another. (Two sounds, and a third for what one is.)
pub fn name(c: Caste, r: &mut Rng) -> String {
    let a = *r.pick(&["Ssa", "Okk", "Ith", "Ulu", "Zha", "Nnem", "Tch", "Vess", "Hru", "Yil", "Qor", "Ash", "Eph", "Dza", "Mur", "Khe"]);
    let b = *r.pick(&["ith", "oth", "ul", "ane", "ek", "ur", "iss", "olm", "ahn", "esh", "irr", "ot"]);
    let of = match c { Caste::Skimmer => "Far", Caste::Caller => "Near", Caste::Drover => "Hand", Caste::Ferrier => "Over", Caste::Teller => "Count", Caste::Wright => "Joint", Caste::Tender => "Warm", Caste::Warder => "Door", Caste::Proctor => "Word" };
    format!("{a}{b}-{of}")
}

impl Person {
    /// One of them, whatever face they have on just now.
    pub fn hatched(&self) -> bool {
        self.cuckoo.is_some()
    }
    /// One of them, and to be seen to be.
    pub fn bare_faced(&self) -> bool {
        self.cuckoo.as_ref().is_some_and(|c| c.mask.is_none())
    }
    /// Which place somebody says they are from. Whoever has a man's face on says what that man would, until they really live somewhere.
    pub fn says_from(&self, people: &[Person]) -> u16 {
        match self.cuckoo.as_deref().filter(|c| self.town == c.nest).and_then(|c| c.mask.as_ref()) { Some(m) => people.get(m.of as usize).map_or(self.town, |o| o.town), None => self.town }
    }
    /// One of them with a man's face on.
    pub fn masked(&self) -> bool {
        self.cuckoo.as_ref().is_some_and(|c| c.mask.is_some())
    }
}

impl Society {
    /// Somebody hatches: grown, as they all are, and somewhere in a place that has a nest in it.
    pub fn hatch(&mut self, caste: Caste, nest: u16, at: [f32; 3], r: &mut Rng) -> Id {
        let s = &self.land.history.places[nest as usize];
        // (they speak as whoever they have been listening to: the people nearest by)
        let tongue = self.land.history.living().filter(|p| p.culture < 9 && !p.kept()).min_by_key(|p| ((p.x - s.x) as i64).pow(2) + ((p.z - s.z) as i64).pow(2)).map_or(0, |p| p.culture);
        let genome = crate::life::folk::founder(tongue, true, self.seed, r);
        let year = self.clock.year_days() as f64 * crate::time::DAY;
        let born = self.clock.t - (24.0 + 30.0 * r.f32() as f64) * year;
        let mut p = crate::life::folk::newborn(genome, tongue, "", born, nest, r);
        p.id = self.people.len() as Id;
        (p.given, p.family, p.role, p.at, p.wear, p.coins) = (name(caste, r), String::new(), Role::Cuckoo, at, Outfit::default(), 0.0);
        p.tags = r.pick(&[["patient", "exact"], ["curious", "cold"], ["dutiful", "proud"], ["quiet", "watchful"], ["impatient", "exact"], ["tender", "sad"]]).map(String::from).to_vec();
        p.muscle = match caste { Caste::Warder => 1.0, Caste::Drover => 0.85, Caste::Wright => 0.6, _ => 0.4 };
        p.fat = 0.1;
        p.cuckoo = Some(Box::new(Cuckoo { caste, seed: r.next_u64() as u32, nest, mask: None, duty: Default::default(), bid: None, out: None, trail: vec![] }));
        let id = p.id;
        self.people.push(p);
        self.grow();
        self.towns[nest as usize].folk.push(id);
        id
    }

    /// Whose face one of them could have: a grown man's, alive, born, who lives neither here nor there, and whom nobody has on already. The farther off he is from `there` the better, within reason.
    pub fn face_for(&mut self, there: u16) -> Option<Id> {
        let to = &self.land.history.places[there as usize];
        let at = (to.x as f32, to.z as f32);
        let worn: Vec<Id> = self.people.iter().filter_map(|p| p.cuckoo.as_ref()?.mask.as_ref().map(|m| m.of)).collect();
        let mut towns: Vec<(f32, u16)> = self.land.history.living().filter(|p| p.culture < 9 && p.id != there && !p.kept() && self.towns[p.id as usize].folk.len() > 8).map(|p| (((p.x as f32 - at.0).hypot(p.z as f32 - at.1) - 1600.0).abs(), p.id)).collect();
        towns.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut r = self.rng.fork("face");
        for (_, t) in towns.into_iter().take(6) {
            let v: Vec<Id> = self.towns[t as usize].folk.iter().copied().filter(|i| { let p = self.p(*i); let a = p.age(&self.clock); p.male && p.alive() && !p.made() && !p.hatched() && !p.elder && p.role != Role::Stock && (22.0..58.0).contains(&a) && p.severed().is_empty() && !p.ties.iter().any(|q| q.who > 1 && self.p(q.who).town == there) && !worn.contains(i) }).collect();
            if !v.is_empty() { return Some(*r.pick(&v)) }
        }
        None
    }
    /// They put his face on. From now on, whoever looks sees him.
    pub fn puts_on(&mut self, id: Id, of: Id) -> bool {
        if id == of || !self.p(id).bare_faced() || !self.p(of).male || self.p(of).made() || self.p(of).hatched() || !self.p(of).adult(&self.clock) { return false }
        let now = self.clock.t;
        let q = self.p(of).clone();
        let p = self.p_mut(id);
        let own = Own { given: std::mem::take(&mut p.given), family: std::mem::take(&mut p.family), culture: p.culture, genome: p.genome.clone(), hair: p.hair.clone(), wear: std::mem::take(&mut p.wear), fat: p.fat, muscle: p.muscle, role: p.role, tags: std::mem::take(&mut p.tags) };
        (p.given, p.family, p.culture, p.genome, p.hair, p.wear) = (q.given, q.family, q.culture, q.genome, q.hair, q.wear);
        (p.fat, p.tags, p.pheno, p.born) = (q.fat, q.tags, None, q.born);
        // (nobody believes in a mayor who comes in on foot: somebody who is looking for work has a reason to be new)
        p.role = Role::Wanderer;
        p.dressed = p.outfit_key();
        if let Some(c) = p.cuckoo.as_mut() { c.mask = Some(Box::new(Mask { of, since: now, slip: 0.0, doubts: Default::default(), shied: -1e9, own })) }
        true
    }
    /// It comes off, or is taken off.
    pub fn takes_off(&mut self, id: Id) -> bool {
        let p = self.p_mut(id);
        let Some(m) = p.cuckoo.as_mut().and_then(|c| c.mask.take()) else { return false };
        let o = m.own;
        (p.given, p.family, p.culture, p.genome, p.hair, p.wear, p.fat, p.muscle, p.role, p.tags, p.pheno) = (o.given, o.family, o.culture, o.genome, o.hair, o.wear, o.fat, o.muscle, o.role, o.tags, None);
        p.dressed = p.outfit_key();
        true
    }
}
