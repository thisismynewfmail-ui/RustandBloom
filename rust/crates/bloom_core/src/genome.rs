//! Diploid genetics for people, livestock, wildlife and plants, and for androids, who have boards for chromosomes.
//!
//! A species is a table of loci on chromosomes. A genome is two haplotypes. Gametes
//! are made by meiosis with map-distance crossover, so nearby genes really are
//! inherited together, X-linked conditions really do surface mostly in sons, and
//! recessive traits skip generations.

use crate::rng::{hash01, Rng};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Quantitative traits that loci push up or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum T {
    // body plan
    Height, Limb, Frame, Shoulder, Hip, Waist, Bust, Seat, Fat, FatLow, Muscle,
    // face
    EyeW, EyeH, EyeTilt, EyeGap, Brow, BrowArch, Nose, Lip, Jaw, Cheek, Face, Ear, Lash,
    // pigment and hair
    Skin, Freckle, Eumel, Pheomel, Grey, IrisMel, IrisYel, IrisRing, Curl, HairThick, Beard, Bald,
    // physiology
    Pain, Clot, Immune, Alcohol, Metab, Heart, Bone, Lung, Vision, Hearing, ColorDef, Sickle, Toxin, Life, Fertility,
    // temperament
    Open, Consc, Extra, Agree, Neuro, Novelty, Aggro, Empathy, SelfCtl, Bond, Chrono, Learn, Passion,
    // graft: tissue that machine growth will take to
    Graft,
    // plants
    PWhite, PRed, PBlue, PYellow, PDepth, PEdge, PVein, PSpot, PDouble, PCount, PSize, PHeight, PScent, PHardy, PGlow, PYield, PShape,
    // animals
    ASize, AEumel, APheo, ADilute, AWhite, ARoan, ACoat, AHorn, AMilk, AWool, ATame, ASpeed, AEgg,
    // androids: the casting, the lacquer, the wig, the voice, the joints, and what was meant to keep them in hand
    DScale, DGirth, DTint, DWarm, DGloss, DBlemish, DSeam, DEye, DEyeHue, DLid, DRouge, DWigHue, DWigLight, DWigCurl, DWigLong, DPitch, DTempo, DServo, DPoise, DGovern, DLion, DGhost, DNerve,
    // more of a body: how the whole of it is cut, and what each of these is by itself. (At the end: a trait's number is part of everybody's dice.)
    Figure, Thigh, Neck, Chin, Forehead, Mouth,
    Count,
}
pub const NT: usize = T::Count as usize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Every copy counts.
    Add,
    /// One copy of a non-reference allele is as good as two.
    Dom,
    /// Non-reference alleles act only when both copies are non-reference.
    Rec,
}

pub struct Allele {
    pub name: &'static str,
    pub freq: f32,
    pub fx: &'static [(T, f32)],
}

pub struct Locus {
    pub gene: &'static str,
    /// 1-22 autosomes, 23 is X.
    pub chr: u8,
    /// Map position in centimorgans.
    pub cm: f32,
    pub mode: Mode,
    pub alleles: &'static [Allele],
}

pub struct Species {
    pub name: &'static str,
    pub loci: &'static [Locus],
    /// Has an X/Y system. Plants here are hermaphrodite.
    pub sexual: bool,
    pub mutation: f32,
}

const ABSENT: u8 = 255;

/// Genes that nobody had looked for when the first people were written down. They stand in the table where they belong on their chromosome, never first on it; and they are drawn with dice of
/// their own, so that whoever comes of a seed is the person they always were, with this besides.
const LATER: [&str; 8] = ["GRB14", "PPARG", "DCHS2", "MSX1", "SUPT3H", "HOXA4", "IGF1R", "GSC"];
fn later(l: &Locus) -> Option<usize> {
    LATER.iter().position(|g| *g == l.gene)
}

/// On paper a haplotype is a word: one letter to a locus, a dash where there is none.
mod letters {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&v.iter().map(|a| if *a == super::ABSENT { '-' } else { char::from(b'A' + (*a).min(57)) }).collect::<String>())
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        Ok(String::deserialize(d)?.bytes().map(|b| if b == b'-' { super::ABSENT } else { b.saturating_sub(b'A') }).collect())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Written")]
pub struct Genome {
    /// Haplotype from the mother.
    #[serde(with = "letters")]
    pub mat: Vec<u8>,
    /// Haplotype from the father; X loci are absent in males.
    #[serde(with = "letters")]
    pub pat: Vec<u8>,
    /// Developmental noise: what identical twins differ by.
    pub dev: u64,
    pub male: bool,
    /// Mitochondrial line, passed mother to child unchanged.
    pub mt: u32,
    /// Paternal line, passed father to son unchanged.
    pub y: u32,
}

/// A genome as it stands on paper. An old one has fewer letters than there are genes in the table now.
#[derive(Deserialize)]
struct Written {
    #[serde(with = "letters")]
    mat: Vec<u8>,
    #[serde(with = "letters")]
    pat: Vec<u8>,
    dev: u64,
    male: bool,
    mt: u32,
    y: u32,
}
impl From<Written> for Genome {
    fn from(w: Written) -> Genome {
        let mut g = Genome { mat: w.mat, pat: w.pat, dev: w.dev, male: w.male, mt: w.mt, y: w.y };
        if g.mat.len() + LATER.len() == HUMAN.loci.len() && g.pat.len() == g.mat.len() {
            // what nobody had asked about they had all the same: from her mother's side by the line that goes from mother to child, from his father's by the other
            for (i, l) in HUMAN.loci.iter().enumerate() {
                let Some(j) = later(l) else { continue };
                let w: Vec<f32> = l.alleles.iter().map(|a| a.freq).collect();
                g.mat.insert(i, Rng::new(crate::rng::hash(g.mt as u64, &[j as i64, 1])).weighted(&w) as u8);
                g.pat.insert(i, Rng::new(crate::rng::hash(if g.male { g.y as u64 } else { g.dev }, &[j as i64, 2])).weighted(&w) as u8);
            }
        }
        g
    }
}

/// Regional allele-frequency differences, so cultures look like themselves.
#[derive(Clone, Debug, Default)]
pub struct Population {
    pub seed: u64,
    /// Founder-effect strength, 0..1.
    pub drift: f32,
    /// `(gene, allele index, frequency multiplier)`
    pub bias: Vec<(&'static str, u8, f32)>,
}

impl Genome {
    /// Draw a founder from a population.
    pub fn founder(sp: &Species, pop: &Population, male: bool, rng: &mut Rng) -> Genome {
        let mut own = rng.clone().fork("later");
        let mut word = |rng: &mut Rng, absent: &dyn Fn(&Locus) -> bool| -> Vec<u8> {
            let mut n = 0;
            sp.loci
                .iter()
                .map(|l| {
                    // (its number is the place it had among those there have been from the beginning)
                    let (i, dice) = match later(l) { Some(j) => (1000 + j, &mut own), None => { n += 1; (n - 1, &mut *rng) } };
                    if absent(l) {
                        return ABSENT;
                    }
                    let w: Vec<f32> = l
                        .alleles
                        .iter()
                        .enumerate()
                        .map(|(k, a)| {
                            let mut f = a.freq;
                            for (g, ai, m) in &pop.bias {
                                if *g == l.gene && *ai as usize == k {
                                    f *= m;
                                }
                            }
                            let d = hash01(pop.seed, &[i as i64, k as i64]) * 2.0 - 1.0;
                            f * (1.0 + d * pop.drift)
                        })
                        .collect();
                    dice.weighted(&w) as u8
                })
                .collect()
        };
        let mat = word(rng, &|_| false);
        let pat = word(rng, &|l| sp.sexual && male && l.chr == 23);
        Genome { mat, pat, dev: rng.next_u64(), male, mt: rng.next_u64() as u32, y: rng.next_u64() as u32 }
    }

    /// Meiosis: walk each chromosome, switching haplotype at crossovers.
    fn gamete(&self, sp: &Species, want_y: bool, rng: &mut Rng) -> Vec<u8> {
        let mut own = rng.clone().fork("later");
        let mut out = vec![ABSENT; sp.loci.len()];
        let mut chr = 0u8;
        let mut side = false;
        let mut last = 0.0f32;
        for (i, l) in sp.loci.iter().enumerate() {
            if later(l).is_some() {
                // (it goes with what is before it on the chromosome, or a break has fallen between the two)
                let here = side ^ own.chance(0.5 * (1.0 - (-2.0 * (l.cm - last).abs() / 100.0).exp()));
                out[i] = if own.chance(sp.mutation) { own.below(l.alleles.len()) as u8 } else if here { self.mat[i] } else { self.pat[i] };
                continue;
            }
            if l.chr != chr {
                chr = l.chr;
                side = rng.chance(0.5);
                last = l.cm;
            } else {
                // Haldane map function
                let p = 0.5 * (1.0 - (-2.0 * (l.cm - last).abs() / 100.0).exp());
                if rng.chance(p) {
                    side = !side;
                }
                last = l.cm;
            }
            if sp.sexual && l.chr == 23 && self.male {
                // Sperm carries either the mother's X untouched, or a Y.
                out[i] = if want_y { ABSENT } else { self.mat[i] };
                continue;
            }
            let mut a = if side { self.mat[i] } else { self.pat[i] };
            if rng.chance(sp.mutation) {
                a = rng.below(l.alleles.len()) as u8;
            }
            out[i] = a;
        }
        out
    }

    /// A child of two parents.
    pub fn cross(sp: &Species, mother: &Genome, father: &Genome, rng: &mut Rng) -> Genome {
        let male = sp.sexual && rng.chance(0.512);
        Genome {
            mat: mother.gamete(sp, false, rng),
            pat: father.gamete(sp, male, rng),
            dev: rng.next_u64(),
            male,
            mt: mother.mt,
            y: if male { father.y } else { rng.next_u64() as u32 },
        }
    }

    /// Raw additive trait sums.
    pub fn express(&self, sp: &Species) -> [f32; NT] {
        let mut t = [0.0f32; NT];
        for (i, l) in sp.loci.iter().enumerate() {
            let (a, b) = (self.mat[i], self.pat[i]);
            let mut add = |al: u8, k: f32| {
                if let Some(al) = l.alleles.get(al as usize) {
                    for (tr, e) in al.fx {
                        t[*tr as usize] += e * k;
                    }
                }
            };
            if b == ABSENT || a == ABSENT {
                // hemizygous: the single copy does all the work
                add(if a == ABSENT { b } else { a }, 2.0);
                continue;
            }
            match l.mode {
                Mode::Add => {
                    add(a, 1.0);
                    add(b, 1.0);
                }
                Mode::Dom => {
                    if a > 0 && b > 0 {
                        add(a, 1.0);
                        add(b, 1.0);
                    } else if a > 0 {
                        add(a, 2.0);
                    } else if b > 0 {
                        add(b, 2.0);
                    } else {
                        add(a, 2.0);
                    }
                }
                Mode::Rec => {
                    if a > 0 && b > 0 {
                        add(a, 1.0);
                        add(b, 1.0);
                    } else {
                        add(0, 2.0);
                    }
                }
            }
        }
        t
    }

    /// Alleles at a named gene, e.g. `("A", "O")` at ABO.
    pub fn genotype(&self, sp: &Species, gene: &str) -> Option<(&'static str, &'static str)> {
        let i = sp.loci.iter().position(|l| l.gene == gene)?;
        let n = |k: u8| sp.loci[i].alleles.get(k as usize).map_or("-", |a| a.name);
        Some((n(self.mat[i]), n(self.pat[i])))
    }

    /// Fraction of loci identical by state, a cheap kinship signal.
    pub fn similarity(&self, o: &Genome) -> f32 {
        let mut s = 0.0;
        for i in 0..self.mat.len() {
            let (a, b, c, d) = (self.mat[i], self.pat[i], o.mat[i], o.pat[i]);
            s += (((a == c) as i32 + (b == d) as i32).max((a == d) as i32 + (b == c) as i32)) as f32 * 0.5;
        }
        s / self.mat.len().max(1) as f32
    }

    /// Deterministic per-individual noise for a trait, roughly N(0, 1).
    fn devn(&self, tr: T) -> f32 {
        let a = hash01(self.dev, &[tr as i64, 1]);
        let b = hash01(self.dev, &[tr as i64, 2]);
        let c = hash01(self.dev, &[tr as i64, 3]);
        (a + b + c - 1.5) * 2.0
    }
}

struct Norm {
    mean: [f32; NT],
    sd: [f32; NT],
}

fn norms(sp: &Species) -> Norm {
    let mut rng = Rng::new(0x5EED);
    let pop = Population::default();
    let n = 1500;
    let mut m = [0.0f64; NT];
    let mut v = [0.0f64; NT];
    for i in 0..n {
        let g = Genome::founder(sp, &pop, i % 2 == 0, &mut rng).express(sp);
        for k in 0..NT {
            m[k] += g[k] as f64;
            v[k] += (g[k] * g[k]) as f64;
        }
    }
    let mut out = Norm { mean: [0.0; NT], sd: [1.0; NT] };
    for k in 0..NT {
        let mean = m[k] / n as f64;
        out.mean[k] = mean as f32;
        out.sd[k] = ((v[k] / n as f64 - mean * mean).max(0.0).sqrt() as f32).max(1e-3);
    }
    out
}

macro_rules! al {
    ($($n:literal $f:literal [$($t:ident $e:expr),*]);* $(;)?) => {
        &[$(Allele { name: $n, freq: $f, fx: &[$((T::$t, $e)),*] }),*]
    };
}
macro_rules! loci {
    ($($g:literal $c:literal $p:literal $m:ident { $($a:tt)* })*) => {
        &[$(Locus { gene: $g, chr: $c, cm: $p, mode: Mode::$m, alleles: al!($($a)*) }),*]
    };
}

/// Human loci. Genes, chromosomes and rough positions are real; effect sizes are
/// tuned for a readable game rather than for a clinic.
pub static HUMAN: Species = Species {
    name: "Homo sapiens",
    sexual: true,
    mutation: 0.004,
    loci: loci! {
        "MTHFR"   1 21.0  Rec { "C677" 0.68 []; "T677" 0.32 [Fertility -0.2, Heart -0.2] }
        "FAAH"    1 70.0  Add { "P129" 0.75 []; "T129" 0.25 [Neuro -0.5, Pain -0.4] }
        "TBX15"   1 135.0 Add { "ref" 0.5 [FatLow -0.6, Shoulder 0.3]; "alt" 0.5 [FatLow 0.6, Hip 0.3] }
        "FLG"     1 160.0 Rec { "ref" 0.92 []; "null" 0.08 [Immune -0.6] }
        "TCHH"    1 162.0 Add { "L790" 0.55 [Curl 0.7]; "M790" 0.45 [Curl -0.7] }
        "F5"      1 182.0 Dom { "ref" 0.95 []; "Leiden" 0.05 [Clot 0.8] }
        "EDAR"    2 120.0 Add { "V370" 0.6 [HairThick -0.5, Curl 0.2]; "A370" 0.4 [HairThick 0.9, Curl -0.5, Beard -0.4] }
        "LCT"     2 150.0 Dom { "restricted" 0.45 []; "persistent" 0.55 [Metab 0.3, Height 0.15] }
        "GRB14"   2 165.0 Add { "ref" 0.5 [Thigh -0.6]; "alt" 0.5 [Thigh 0.6] }
        "SCN9A"   2 175.0 Add { "ref" 0.80 []; "gain" 0.17 [Pain 1.0]; "null" 0.03 [Pain -2.6] }
        "PAX3"    2 224.0 Add { "ref" 0.5 [EyeGap -0.5, Nose -0.4, Brow 0.3]; "alt" 0.5 [EyeGap 0.5, Nose 0.4] }
        "IHH"     2 219.0 Add { "short" 0.5 [Height -0.5]; "tall" 0.5 [Height 0.5] }
        "OXTR"    3 22.0  Add { "A" 0.4 [Empathy -0.6, Bond -0.4]; "G" 0.6 [Empathy 0.5, Bond 0.4] }
        "PPARG"   3 12.0  Add { "ref" 0.6 [Thigh -0.4, Figure -0.5]; "A12" 0.4 [Thigh 0.5, Figure 0.7] }
        "CCR5"    3 70.0  Rec { "ref" 0.9 []; "delta32" 0.1 [Immune 0.9] }
        "ZBTB38"  3 146.0 Add { "short" 0.5 [Height -0.6, Limb -0.3]; "tall" 0.5 [Height 0.6, Limb 0.3] }
        "BCHE"    3 170.0 Rec { "ref" 0.95 []; "atypical" 0.05 [Toxin -1.2] }
        "HTT"     4 3.0   Dom { "ref" 0.997 []; "CAG40" 0.003 [Life -2.0, SelfCtl -0.8] }
        "MSX1"    4 5.0   Add { "ref" 0.5 [Mouth -0.6]; "alt" 0.5 [Mouth 0.6] }
        "KIT"     4 68.0  Add { "ref" 0.5 [Hip -0.4]; "alt" 0.5 [Hip 0.4] }
        "CLOCK"   4 70.0  Add { "T3111" 0.72 [Chrono -0.4]; "C3111" 0.28 [Chrono 0.9] }
        "ADH1B"   4 102.0 Dom { "ref" 0.8 []; "H48" 0.2 [Alcohol -0.6] }
        "LCORL"   4 32.0  Add { "short" 0.5 [Height -0.6, Hip -0.2]; "tall" 0.5 [Height 0.6, Hip 0.2] }
        "DCHS2"   4 155.0 Add { "ref" 0.5 [Chin -0.6]; "alt" 0.5 [Chin 0.6] }
        "SLC6A3"  5 2.0   Add { "10R" 0.7 [Novelty -0.2]; "9R" 0.3 [Novelty 0.6, Extra 0.3] }
        "SLC45A2" 5 50.0  Add { "L374" 0.35 [Skin 0.8, Eumel 0.5]; "F374" 0.65 [Skin -0.4, Eumel -0.2] }
        "HTR1A"   5 74.0  Add { "C" 0.5 [Neuro -0.4]; "G" 0.5 [Neuro 0.5] }
        "DRD1"    5 185.0 Add { "ref" 0.5 [Consc -0.3]; "alt" 0.5 [Consc 0.5, Learn 0.2] }
        "IRF4"    6 0.5   Add { "C" 0.8 []; "T" 0.2 [Freckle 0.8, Grey 0.8, IrisMel -0.10, Eumel -0.2] }
        "RUNX2"   6 70.0  Add { "ref" 0.5 [Jaw -0.4, Cheek -0.3]; "alt" 0.5 [Jaw 0.4, Cheek 0.3] }
        "SUPT3H"  6 71.0  Add { "ref" 0.5 [Forehead -0.6]; "alt" 0.5 [Forehead 0.6] }
        "HLA-DRB1" 6 50.0 Add { "03" 0.3 [Immune 0.3]; "04" 0.3 [Immune 0.1]; "07" 0.2 [Immune -0.2]; "15" 0.2 [Immune -0.4] }
        "HFE"     6 45.0  Rec { "ref" 0.93 []; "C282Y" 0.07 [Life -0.5, Heart -0.3] }
        "OPRM1"   6 154.0 Add { "A118" 0.75 []; "G118" 0.25 [Pain 0.6, Bond 0.3] }
        "ESR1"    6 152.0 Add { "ref" 0.5 [Bust -0.5, Hip -0.3]; "alt" 0.5 [Bust 0.5, Hip 0.3] }
        "GLI3"    7 50.0  Add { "ref" 0.5 [Nose -0.5]; "alt" 0.5 [Nose 0.5] }
        "CFTR"    7 122.0 Rec { "ref" 0.975 []; "F508del" 0.025 [Lung -2.4, Life -1.5] }
        "LEP"     7 134.0 Add { "ref" 0.6 [Fat -0.4]; "alt" 0.4 [Fat 0.6] }
        "HOXA4"   7 27.0  Add { "ref" 0.5 [Neck -0.6]; "alt" 0.5 [Neck 0.6] }
        "DLX6"    7 105.0 Add { "ref" 0.5 [Face -0.5, Jaw -0.2]; "alt" 0.5 [Face 0.5, Jaw 0.2] }
        "NRG1"    8 55.0  Add { "ref" 0.6 []; "alt" 0.4 [Open 0.7, Neuro 0.2] }
        "ZNF703"  8 60.0  Add { "ref" 0.5 [Bust -0.6]; "alt" 0.5 [Bust 0.6] }
        "TYRP1"   9 22.0  Add { "ref" 0.7 [Eumel 0.35]; "lt" 0.3 [Eumel -0.65, IrisMel -0.06] }
        "BNC2"    9 30.0  Add { "ref" 0.6 [Freckle -0.4]; "alt" 0.4 [Freckle 0.6] }
        "FOXE1"   9 95.0  Add { "ref" 0.5 [Lip -0.5]; "alt" 0.5 [Lip 0.5] }
        "ABO"     9 136.0 Add { "O" 0.60 []; "A" 0.28 []; "B" 0.12 [] }
        "ADRB1"   10 125.0 Add { "G389" 0.3 [Heart -0.4]; "R389" 0.7 [Heart 0.2, Aggro 0.1] }
        "WNT8B"   10 118.0 Add { "ref" 0.5 [EyeH -0.6, EyeW -0.3]; "alt" 0.5 [EyeH 0.6, EyeW 0.3] }
        "DRD4"    11 1.0  Add { "4R" 0.72 [Novelty -0.3]; "7R" 0.28 [Novelty 1.1, SelfCtl -0.4] }
        "HBB"     11 6.0  Add { "A" 0.965 []; "S" 0.035 [Sickle 1.0] }
        "BDNF"    11 40.0 Add { "V66" 0.7 [Learn 0.3]; "M66" 0.3 [Learn -0.5, Neuro 0.3] }
        "ACTN3"   11 70.0 Add { "X577" 0.45 [Muscle -0.6, Lung 0.4]; "R577" 0.55 [Muscle 0.5] }
        "TYR"     11 92.0 Add { "ref" 0.72 [Skin 0.2]; "Q402" 0.27 [Skin -0.5, IrisMel -0.05, Freckle 0.2]; "null" 0.01 [Skin -1.6, Eumel -2.0, IrisMel -0.35] }
        "DRD2"    11 113.0 Add { "A2" 0.75 []; "A1" 0.25 [Passion 0.6, SelfCtl -0.5] }
        "LGR4"    11 45.0 Add { "ref" 0.5 [Bone -0.4]; "alt" 0.5 [Bone 0.4, Frame 0.4] }
        "KRT71"   12 65.0 Add { "ref" 0.6 [Curl -0.4]; "alt" 0.4 [Curl 0.7] }
        "HMGA2"   12 78.0 Add { "short" 0.5 [Height -0.8]; "tall" 0.5 [Height 0.8, Face 0.2] }
        "AVPR1A"  12 76.0 Add { "ref" 0.5 [Bond -0.5]; "334" 0.5 [Bond 0.5, Passion 0.2] }
        "KITLG"   12 100.0 Add { "ref" 0.68 [Eumel 0.35]; "blond" 0.32 [Eumel -0.75] }
        "TPH2"    12 84.0 Add { "ref" 0.6 [Neuro -0.3, SelfCtl 0.2]; "alt" 0.4 [Neuro 0.5, Aggro 0.2] }
        "ALDH2"   12 126.0 Dom { "ref" 0.85 []; "K504" 0.15 [Alcohol -1.4] }
        "HTR2A"   13 48.0 Add { "T102" 0.45 [Open 0.5]; "C102" 0.55 [Open -0.4] }
        "BRCA2"   13 33.0 Dom { "ref" 0.99 []; "6174delT" 0.01 [Life -0.8] }
        "DCT"     13 95.0 Add { "ref" 0.5 [Skin 0.3]; "alt" 0.5 [Skin -0.3] }
        "SLC24A4" 14 92.0 Add { "ref" 0.6 [IrisYel -0.3]; "alt" 0.4 [IrisYel 0.6, Eumel -0.2] }
        "PAX9"    14 36.0 Add { "ref" 0.5 [Cheek -0.5]; "alt" 0.5 [Cheek 0.5] }
        "GSC"     14 95.0 Add { "ref" 0.5 [Chin -0.4, Forehead 0.3]; "alt" 0.5 [Chin 0.4, Forehead -0.3] }
        "OCA2"    15 14.0 Add { "ref" 0.70 [IrisMel 0.10]; "R419" 0.30 [IrisMel -0.05, IrisYel 0.6] }
        "HERC2"   15 14.6 Rec { "A" 0.52 [IrisMel 0.22, Eumel 0.15]; "G" 0.48 [IrisMel -0.02, Eumel -0.25] }
        "SLC24A5" 15 48.0 Add { "A111" 0.15 [Skin 1.2]; "T111" 0.85 [Skin -0.4] }
        "CYP19A1" 15 51.0 Add { "ref" 0.5 [Bust -0.4, Hip -0.4, Seat -0.4]; "alt" 0.5 [Bust 0.4, Hip 0.4, Seat 0.4] }
        "ACAN"    15 89.0 Add { "short" 0.5 [Height -0.5, Limb -0.5]; "tall" 0.5 [Height 0.5, Limb 0.5] }
        "IGF1R"   15 99.0 Add { "fine" 0.3 [Figure -0.9]; "ref" 0.45 []; "full" 0.25 [Figure 0.9] }
        "FTO"     16 54.0 Add { "T" 0.58 [Fat -0.5]; "A" 0.42 [Fat 0.8] }
        "MC1R"    16 90.0 Rec { "ref" 0.70 []; "R151C" 0.12 [Pheomel 1.0, Freckle 1.2, Skin -0.9, Pain -0.2]; "R160W" 0.10 [Pheomel 0.9, Freckle 1.0, Skin -0.8]; "V60L" 0.08 [Pheomel 0.35, Freckle 0.5, Eumel -0.4] }
        "SLC6A4"  17 28.0 Add { "L" 0.56 [Neuro -0.6]; "S" 0.44 [Neuro 0.7, Empathy 0.2] }
        "COL1A1"  17 48.0 Add { "ref" 0.8 [Bone 0.2]; "Sp1" 0.2 [Bone -0.9] }
        "ACE"     17 62.0 Add { "I" 0.45 [Lung 0.5]; "D" 0.55 [Muscle 0.3, Heart -0.2] }
        "SOX9"    17 70.0 Add { "ref" 0.5 [Jaw -0.4, Ear -0.4]; "alt" 0.5 [Jaw 0.4, Ear 0.4] }
        "MC4R"    18 58.0 Add { "ref" 0.76 [Fat -0.2]; "alt" 0.24 [Fat 0.7, Height 0.2] }
        "TCF4"    18 53.0 Add { "ref" 0.5 [Consc 0.4]; "alt" 0.5 [Consc -0.4, Open 0.3] }
        "RYR1"    19 38.0 Add { "ref" 0.5 [Shoulder -0.5, Muscle -0.2]; "alt" 0.5 [Shoulder 0.5, Muscle 0.2] }
        "APOE"    19 45.0 Add { "e3" 0.78 []; "e2" 0.08 [Life 0.5]; "e4" 0.14 [Life -0.7, Learn 0.1] }
        "GDF5"    20 34.0 Add { "short" 0.5 [Height -0.5, Bone -0.2]; "tall" 0.5 [Height 0.5] }
        "ASIP"    20 33.0 Add { "ref" 0.8 [Skin 0.1]; "alt" 0.2 [Skin -0.4, Freckle 0.5] }
        "PRDM16"  21 20.0 Add { "ref" 0.5 [EyeTilt -0.5, BrowArch -0.4]; "alt" 0.5 [EyeTilt 0.5, BrowArch 0.4] }
        "DYRK1A"  21 38.0 Add { "ref" 0.5 [Lash -0.4, EyeW -0.4]; "alt" 0.5 [Lash 0.4, EyeW 0.4] }
        "COMT"    22 20.0 Add { "V158" 0.5 [SelfCtl 0.4, Pain -0.3, Neuro -0.3]; "M158" 0.5 [SelfCtl -0.1, Pain 0.4, Learn 0.4, Neuro 0.3] }
        "TBX1"    22 19.0 Add { "ref" 0.5 [Waist -0.5]; "alt" 0.5 [Waist 0.5] }
        "GRFT1"   22 45.0 Dom { "none" 0.985 []; "scion" 0.015 [Graft 1.0, Immune 0.6, Pain -0.5] }
        "MAOA"    23 45.0 Add { "4R" 0.62 [Aggro -0.4, SelfCtl 0.3]; "3R" 0.38 [Aggro 0.8, SelfCtl -0.3] }
        "HTR2C"   23 115.0 Add { "C23" 0.8 []; "S23" 0.2 [Fat 0.3, Passion 0.3] }
        "AR"      23 68.0 Add { "long" 0.5 [Bald -0.5, Beard -0.4]; "short" 0.5 [Bald 0.7, Beard 0.5, Aggro 0.2, Muscle 0.2] }
        "F8"      23 155.0 Rec { "ref" 0.985 []; "inv22" 0.015 [Clot -2.5] }
        "OPN1LW"  23 154.0 Rec { "ref" 0.92 []; "deutan" 0.05 [ColorDef 0.5]; "protan" 0.03 [ColorDef 0.5] }
        "EDA"     23 70.0 Add { "ref" 0.5 [Seat -0.4, HairThick -0.2]; "alt" 0.5 [Seat 0.4, HairThick 0.2] }
    },
};

/// Flowering plants. Pigment genes follow the real anthocyanin pathway, so colour
/// is something you breed for step by step rather than pick from a list.
pub static FLOWER: Species = Species {
    name: "Flora",
    sexual: false,
    mutation: 0.012,
    loci: loci! {
        "CHS"   1 10.0 Rec { "CHS" 0.8 []; "null" 0.2 [PWhite 0.5] }
        "F3H"   1 55.0 Add { "lo" 0.5 [PDepth 0.10]; "hi" 0.5 [PDepth 0.25] }
        "F3'H"  2 12.0 Add { "off" 0.45 []; "on" 0.55 [PRed 0.5] }
        "F35H"  2 60.0 Add { "off" 0.70 []; "on" 0.30 [PBlue 0.5] }
        "MYB"   3 20.0 Add { "pale" 0.4 [PDepth 0.02]; "mid" 0.4 [PDepth 0.18]; "deep" 0.2 [PDepth 0.32] }
        "CCD4"  3 70.0 Rec { "CCD4" 0.65 []; "null" 0.35 [PYellow 0.5] }
        "PH1"   4 15.0 Rec { "acid" 0.75 []; "alkaline" 0.25 [PBlue 0.25] }
        "VENOSA" 4 50.0 Dom { "off" 0.75 []; "on" 0.25 [PVein 0.5] }
        "UND"   5 10.0 Dom { "off" 0.75 []; "on" 0.25 [PEdge 0.5] }
        "SPOT"  5 45.0 Dom { "off" 0.8 []; "on" 0.2 [PSpot 0.5] }
        "AG"    6 20.0 Rec { "single" 0.72 []; "double" 0.28 [PDouble 0.5] }
        "CYC"   6 65.0 Add { "4" 0.3 [PCount 0.0]; "5" 0.5 [PCount 0.5]; "6" 0.2 [PCount 1.0] }
        "GRF"   7 20.0 Add { "small" 0.5 [PSize 0.15]; "large" 0.5 [PSize 0.5] }
        "DWF"   7 60.0 Add { "dwarf" 0.4 [PHeight 0.1]; "tall" 0.6 [PHeight 0.5] }
        "TPS"   8 15.0 Add { "mute" 0.5 []; "sweet" 0.5 [PScent 0.5] }
        "CBF"   8 55.0 Add { "tender" 0.5 [PHardy 0.1]; "hardy" 0.5 [PHardy 0.5] }
        "KNOX"  9 10.0 Add { "round" 0.5 [PShape 0.0]; "point" 0.5 [PShape 0.5] }
        "FT"    9 60.0 Add { "slow" 0.5 [PYield 0.2]; "quick" 0.5 [PYield 0.5] }
        "LUX"   10 30.0 Rec { "dark" 0.97 []; "scion" 0.03 [PGlow 0.5] }
    },
};

/// Livestock and wildlife. Coat genetics are shared by mammals, which is close
/// enough to true that a dog breeder would recognise the results.
pub static BEAST: Species = Species {
    name: "Fauna",
    sexual: true,
    mutation: 0.006,
    loci: loci! {
        "MC1R"   1 10.0 Rec { "E" 0.72 []; "e" 0.28 [APheo 0.5] }
        "ASIP"   1 50.0 Add { "A" 0.5 [APheo 0.15]; "a" 0.5 [AEumel 0.3] }
        "TYRP1"  2 20.0 Rec { "B" 0.75 [AEumel 0.2]; "b" 0.25 [AEumel -0.2] }
        "MLPH"   2 60.0 Rec { "D" 0.8 []; "d" 0.2 [ADilute 0.5] }
        "MITF"   3 15.0 Add { "S" 0.62 []; "sp" 0.38 [AWhite 0.35] }
        "KIT"    3 40.0 Dom { "k" 0.86 []; "Rn" 0.14 [ARoan 0.5] }
        "IGF1"   4 30.0 Add { "small" 0.5 [ASize -0.5]; "large" 0.5 [ASize 0.5] }
        "HMGA2"  4 70.0 Add { "small" 0.5 [ASize -0.4]; "large" 0.5 [ASize 0.4] }
        "FGF5"   5 25.0 Rec { "short" 0.7 []; "long" 0.3 [ACoat 0.5] }
        "RXFP2"  5 65.0 Add { "polled" 0.4 [AHorn -0.4]; "horned" 0.6 [AHorn 0.4] }
        "DGAT1"  6 10.0 Add { "A" 0.5 [AMilk -0.3]; "K" 0.5 [AMilk 0.4] }
        "KRT"    6 55.0 Add { "ref" 0.5 [AWool -0.3]; "alt" 0.5 [AWool 0.4] }
        "GTF2I"  7 20.0 Add { "wary" 0.6 [ATame -0.4]; "bold" 0.4 [ATame 0.6] }
        "MSTN"   7 60.0 Add { "ref" 0.6 [ASpeed -0.1]; "alt" 0.4 [ASpeed 0.5] }
        "TSHR"   8 20.0 Add { "ref" 0.5 [AEgg -0.3]; "alt" 0.5 [AEgg 0.4] }
        "TLR"    8 60.0 Add { "a" 0.5 [Immune -0.4]; "b" 0.5 [Immune 0.4] }
    },
};

/// Androids. The two copies are the two images every head carries, the one it runs and the one it falls back on, and
/// neither is ever quite clean. A works that wants more of a good line crosses two of its best units; what comes off the
/// line resembles both and is neither. Boards stand in for chromosomes: what is on one board is usually copied together.
pub static DROID: Species = Species {
    name: "Machina",
    sexual: false,
    mutation: 0.010,
    loci: loci! {
        // ---- the casting shop
        "JIG"      1 5.0  Add { "short" 0.3 [DScale -0.6]; "true" 0.5 []; "long" 0.2 [DScale 0.7] }
        "LAST"     1 28.0 Add { "slim" 0.4 [DGirth -0.5, Hip -0.3]; "full" 0.6 [DGirth 0.4, Hip 0.3, Bust 0.3] }
        "KILN"     1 55.0 Add { "cool" 0.5 [DTint -0.5, DBlemish -0.2]; "hot" 0.5 [DTint 0.5, DBlemish 0.3] }
        "SLIP"     1 80.0 Add { "white" 0.45 [DWarm -0.6]; "cream" 0.55 [DWarm 0.5] }
        // ---- finishing
        "GLAZE"    2 10.0 Add { "matt" 0.4 [DGloss -0.6]; "gloss" 0.6 [DGloss 0.5] }
        "SEAM"     2 40.0 Add { "fine" 0.6 [DSeam -0.4]; "wide" 0.4 [DSeam 0.6, DBlemish 0.2] }
        "PINHOLE"  2 66.0 Rec { "clean" 0.7 []; "pitted" 0.3 [DBlemish 0.9] }
        "ROUGE"    2 90.0 Add { "pale" 0.4 [DRouge -0.6]; "rosy" 0.6 [DRouge 0.5] }
        // ---- optics
        "LENS"     3 12.0 Add { "small" 0.4 [DEye -0.6]; "large" 0.6 [DEye 0.5] }
        "GEL"      3 35.0 Add { "cold" 0.35 [DEyeHue -0.7]; "stock" 0.4 []; "warm" 0.25 [DEyeHue 0.8] }
        "SHUTTER"  3 60.0 Add { "drowsy" 0.35 [DLid -0.7]; "wide" 0.65 [DLid 0.4] }
        "LASHER"   3 85.0 Add { "ref" 0.5 [Lash -0.5, Brow -0.2]; "alt" 0.5 [Lash 0.5, Brow 0.3] }
        // ---- the wig room
        "DYE"      4 8.0  Add { "ash" 0.35 [DWigHue -0.7]; "stock" 0.35 []; "ember" 0.3 [DWigHue 0.8] }
        "BLEACH"   4 34.0 Add { "dark" 0.45 [DWigLight -0.5]; "light" 0.55 [DWigLight 0.5] }
        "PAPER"    4 58.0 Add { "straight" 0.5 [DWigCurl -0.5]; "curled" 0.5 [DWigCurl 0.5] }
        "SHEARS"   4 82.0 Add { "cropped" 0.4 [DWigLong -0.6]; "let be" 0.6 [DWigLong 0.4] }
        // ---- voice
        "REED"     5 15.0 Add { "low" 0.4 [DPitch -0.7]; "high" 0.6 [DPitch 0.5] }
        "BELLOWS"  5 50.0 Add { "slow" 0.45 [DTempo -0.6]; "quick" 0.55 [DTempo 0.5] }
        // ---- joints
        "SERVO"    6 20.0 Add { "smooth" 0.6 [DServo -0.4]; "stepping" 0.4 [DServo 0.7] }
        "GIMBAL"   6 55.0 Add { "stiff" 0.4 [DPoise -0.6]; "easy" 0.6 [DPoise 0.5] }
        // ---- the lattice: what it is like to be one
        "LEDGER"   7 6.0  Add { "loose" 0.35 [Consc -0.7]; "kept" 0.65 [Consc 0.4] }
        "PARLOUR"  7 20.0 Add { "shy" 0.45 [Extra -0.6]; "merry" 0.55 [Extra 0.5] }
        "NURSERY"  7 34.0 Add { "ref" 0.4 [Empathy -0.6, Agree -0.3]; "warm" 0.6 [Empathy 0.5, Agree 0.4] }
        "ATTIC"    7 48.0 Add { "shut" 0.5 [Open -0.5, Novelty -0.5]; "open" 0.5 [Open 0.5, Novelty 0.6] }
        "FLINT"    7 60.0 Add { "none" 0.72 [Aggro -0.3]; "struck" 0.28 [Aggro 0.9, SelfCtl -0.3] }
        "KEEPSAKE" 7 72.0 Add { "ref" 0.45 [Bond -0.6]; "kept" 0.55 [Bond 0.5, Passion 0.2] }
        "PRIMER"   7 84.0 Add { "ref" 0.5 [Learn -0.5]; "alt" 0.5 [Learn 0.5] }
        "NIGHTLY"  7 96.0 Add { "day" 0.5 [Chrono -0.6]; "night" 0.5 [Chrono 0.6] }
        // ---- the governor board, which nobody but the works is supposed to open
        "HARE"     8 10.0 Add { "calm" 0.5 [Neuro -0.6, DNerve 0.4]; "timid" 0.5 [Neuro 0.6, DNerve -0.4] }
        // (both copies, and there is nothing it was built to be afraid of that it is afraid of)
        "LION"     8 24.0 Rec { "none" 0.80 []; "lion" 0.20 [DLion 1.0] }
        "GOVERNOR" 8 50.0 Add { "worn" 0.22 [DGovern -1.0]; "sound" 0.58 [DGovern 0.2]; "strict" 0.2 [DGovern 0.9] }
        // (something in the fallback image that is nobody's work)
        "GHOST"    8 88.0 Rec { "quiet" 0.86 []; "ghost" 0.14 [DGhost 1.0, Open 0.4, Passion 0.8] }
    },
};

fn droid_norms() -> &'static Norm {
    static N: OnceLock<Norm> = OnceLock::new();
    N.get_or_init(|| norms(&DROID))
}
impl Genome {
    /// What an android's boards come to, trait by trait, in standard deviations from what the line was meant to be.
    pub fn casting(&self) -> impl Fn(T) -> f32 + '_ {
        let (raw, n) = (self.express(&DROID), droid_norms());
        move |t: T| {
            let k = t as usize;
            let z = if n.sd[k] <= 1.1e-3 { 0.0 } else { (raw[k] - n.mean[k]) / n.sd[k] };
            (z * 0.84 + self.devn(t) * 0.55).clamp(-3.2, 3.2)
        }
    }
    /// The same without anything else that shaped it: is it there, in both copies?
    pub fn board(&self, t: T) -> f32 {
        self.express(&DROID)[t as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyForm {
    /// Narrow arms and shoulders.
    Slim,
    Classic,
    Broad,
    /// Fine-boned, long and narrow everywhere.
    Narrow,
    /// Narrow arms and ribs, a small waist, and full hips over legs that taper: what people call the thin-skin figure.
    Full,
}
impl BodyForm {
    pub const ALL: [BodyForm; 5] = [BodyForm::Slim, BodyForm::Classic, BodyForm::Broad, BodyForm::Narrow, BodyForm::Full];
    pub fn name(self) -> &'static str {
        match self { BodyForm::Slim => "slim", BodyForm::Classic => "classic", BodyForm::Broad => "sturdy", BodyForm::Narrow => "slight", BodyForm::Full => "full" }
    }
    /// Three squares to an arm, as the narrower player skins have it, and not four?
    pub fn slim(self) -> bool {
        !matches!(self, BodyForm::Classic | BodyForm::Broad)
    }
}

/// What a human genome builds, before age and life get to it. Values named `z` are
/// standard deviations from the population mean.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pheno {
    pub male: bool,
    pub form: BodyForm,
    /// Adult height in centimetres.
    pub height: f32,
    pub limb: f32,
    pub frame: f32,
    pub shoulder: f32,
    pub hip: f32,
    pub waist: f32,
    pub bust: f32,
    pub seat: f32,
    pub fat_set: f32,
    pub fat_low: f32,
    pub muscle: f32,
    pub eye_w: f32,
    pub eye_h: f32,
    pub eye_tilt: f32,
    pub eye_gap: f32,
    pub brow: f32,
    pub brow_arch: f32,
    pub nose: f32,
    pub lip: f32,
    pub jaw: f32,
    pub cheek: f32,
    pub face: f32,
    pub ear: f32,
    pub lash: f32,
    /// 0 lightest .. 1 the darkest tone in the reference swatch.
    pub skin: f32,
    pub freckle: f32,
    /// 0 none .. 1 black
    pub eumelanin: f32,
    /// 0 none .. 1 vivid red
    pub pheomelanin: f32,
    pub grey_age: f32,
    pub iris_mel: f32,
    pub iris_yel: f32,
    /// Second iris differs from the first (rare).
    pub hetero: bool,
    pub curl: f32,
    pub hair_thick: f32,
    pub beard: f32,
    pub bald: f32,
    pub med: Med,
    pub temper: Temper,
    pub graft: f32,
    /// and what nobody had asked about at first: the thighs, the neck, how far the chin stands forward, how low the eyes sit under the forehead, how wide the mouth is
    #[serde(default)]
    pub more: More,
}
/// Traits by themselves, in standard deviations from what is usual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct More {
    pub thigh: f32,
    pub neck: f32,
    pub chin: f32,
    pub forehead: f32,
    pub mouth: f32,
}

/// Inherited physiology used by the medical simulation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Med {
    /// Multiplier on nociception. Zero is congenital insensitivity to pain.
    pub pain: f32,
    /// Clotting speed multiplier. Haemophilia is about 0.1.
    pub clot: f32,
    pub immune: f32,
    pub alcohol: f32,
    pub metab: f32,
    pub heart: f32,
    pub bone: f32,
    pub lung: f32,
    pub color_blind: bool,
    pub sickle: bool,
    pub toxin: f32,
    pub lifespan: f32,
    pub fertility: f32,
    pub blood: BloodType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BloodType {
    pub a: bool,
    pub b: bool,
    pub rh: bool,
}
impl BloodType {
    pub fn name(&self) -> String {
        let g = match (self.a, self.b) {
            (true, true) => "AB",
            (true, false) => "A",
            (false, true) => "B",
            _ => "O",
        };
        format!("{g}{}", if self.rh { "+" } else { "-" })
    }
    /// Can red cells of type `self` go into a recipient of type `to`?
    pub fn can_give(&self, to: &BloodType) -> bool {
        (!self.a || to.a) && (!self.b || to.b) && (!self.rh || to.rh)
    }
}

/// Inherited temperament, 0..1 with 0.5 average. Upbringing shifts these later.
#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Temper {
    pub open: f32,
    pub consc: f32,
    pub extra: f32,
    pub agree: f32,
    pub neuro: f32,
    pub novelty: f32,
    pub aggro: f32,
    pub empathy: f32,
    pub self_control: f32,
    pub bond: f32,
    /// 0 lark .. 1 night owl
    pub chrono: f32,
    pub learn: f32,
    pub passion: f32,
}

fn human_norms() -> &'static Norm {
    static N: OnceLock<Norm> = OnceLock::new();
    N.get_or_init(|| norms(&HUMAN))
}

impl Pheno {
    pub fn of(g: &Genome) -> Pheno {
        let raw = g.express(&HUMAN);
        let n = human_norms();
        // genetic z-score blended with developmental noise
        let z = |t: T, h2: f32| -> f32 {
            let k = t as usize;
            let gz = if n.sd[k] <= 1.1e-3 { 0.0 } else { (raw[k] - n.mean[k]) / n.sd[k] };
            (gz * h2.sqrt() + g.devn(t) * (1.0 - h2).sqrt()).clamp(-3.2, 3.2)
        };
        let r = |t: T| raw[t as usize];
        let u = |t: T, h2: f32| 1.0 / (1.0 + (-1.25 * z(t, h2)).exp());

        let male = g.male;
        let frame = z(T::Frame, 0.7);
        let shoulder = z(T::Shoulder, 0.7);
        let figure = z(T::Figure, 0.85);
        let form = if frame + shoulder > 1.7 {
            BodyForm::Broad
        } else if figure < -0.95 && frame < 0.7 {
            BodyForm::Narrow
        } else if figure > if male { 1.15 } else { 0.70 } && frame + shoulder < 1.0 {
            BodyForm::Full
        } else if frame + shoulder < -0.9 || (!male && frame + shoulder < 0.4) {
            BodyForm::Slim
        } else {
            BodyForm::Classic
        };
        let (a1, a2) = g.genotype(&HUMAN, "ABO").unwrap_or(("O", "O"));
        // RHD is simple enough to derive from development and one tag allele.
        let rh = hash01(g.mt as u64, &[11]) > 0.12 || hash01(g.y as u64, &[12]) > 0.3;
        let mc1r = r(T::Pheomel);
        let eu = 1.0 / (1.0 + (-(0.55 + 1.35 * z(T::Eumel, 0.92))).exp());
        Pheno {
            male,
            form,
            height: if male { 177.0 } else { 164.5 } + 6.3 * z(T::Height, 0.8),
            limb: z(T::Limb, 0.8),
            frame,
            shoulder,
            hip: z(T::Hip, 0.75),
            waist: z(T::Waist, 0.7),
            bust: z(T::Bust, 0.7),
            seat: z(T::Seat, 0.7),
            fat_set: u(T::Fat, 0.6),
            fat_low: u(T::FatLow, 0.7),
            muscle: u(T::Muscle, 0.6),
            eye_w: z(T::EyeW, 0.8),
            eye_h: z(T::EyeH, 0.8),
            eye_tilt: z(T::EyeTilt, 0.8),
            eye_gap: z(T::EyeGap, 0.8),
            brow: z(T::Brow, 0.6),
            brow_arch: z(T::BrowArch, 0.7),
            nose: z(T::Nose, 0.8),
            lip: z(T::Lip, 0.8),
            jaw: z(T::Jaw, 0.8),
            cheek: z(T::Cheek, 0.8),
            face: z(T::Face, 0.8),
            ear: z(T::Ear, 0.8),
            lash: z(T::Lash, 0.6),
            skin: u(T::Skin, 0.93),
            freckle: ((r(T::Freckle) - 0.6) / 3.0 + 0.10 * g.devn(T::Freckle)).clamp(0.0, 1.0),
            eumelanin: eu,
            pheomelanin: (mc1r / 1.9).clamp(0.0, 1.0),
            grey_age: 47.0 - 7.0 * z(T::Grey, 0.7),
            iris_mel: (0.06 + r(T::IrisMel) + 0.05 * g.devn(T::IrisMel)).clamp(0.0, 1.0),
            iris_yel: (0.35 + 0.42 * r(T::IrisYel) + 0.12 * g.devn(T::IrisYel)).clamp(0.0, 1.0),
            hetero: hash01(g.dev, &[77]) < 0.006,
            curl: u(T::Curl, 0.9),
            hair_thick: u(T::HairThick, 0.85),
            beard: if male { u(T::Beard, 0.7) } else { 0.0 },
            bald: if male { u(T::Bald, 0.8) } else { 0.0 },
            med: Med {
                pain: if r(T::Pain) < -4.5 { 0.0 } else { (1.0 + 0.28 * z(T::Pain, 0.7)).clamp(0.35, 2.0) },
                clot: (1.0 + 0.32 * r(T::Clot)).clamp(0.08, 1.6) * if r(T::Clot) < -3.0 { 0.12 } else { 1.0 },
                immune: (1.0 + 0.25 * z(T::Immune, 0.7)).clamp(0.4, 1.7),
                alcohol: (1.0 + 0.4 * r(T::Alcohol)).clamp(0.2, 1.3),
                metab: 1.0 + 0.09 * z(T::Metab, 0.5),
                heart: (1.0 + 0.12 * z(T::Heart, 0.6)).clamp(0.6, 1.4),
                bone: (1.0 + 0.16 * z(T::Bone, 0.7)).clamp(0.5, 1.5),
                lung: (1.0 + 0.15 * z(T::Lung, 0.6)).clamp(0.4, 1.4),
                color_blind: r(T::ColorDef) > 0.7,
                sickle: r(T::Sickle) > 1.5,
                toxin: (1.0 + 0.4 * r(T::Toxin)).clamp(0.2, 1.2),
                lifespan: 81.0 + if male { -3.5 } else { 0.0 } + 5.5 * r(T::Life) + 6.0 * g.devn(T::Life),
                fertility: (1.0 + 0.2 * z(T::Fertility, 0.5)).clamp(0.2, 1.5),
                blood: BloodType {
                    a: a1 == "A" || a2 == "A",
                    b: a1 == "B" || a2 == "B",
                    rh,
                },
            },
            temper: Temper {
                open: u(T::Open, 0.5),
                consc: u(T::Consc, 0.45),
                extra: u(T::Extra, 0.5),
                agree: u(T::Empathy, 0.35) * 0.5 + u(T::Agree, 0.0) * 0.5,
                neuro: u(T::Neuro, 0.5),
                novelty: u(T::Novelty, 0.55),
                aggro: u(T::Aggro, 0.5),
                empathy: u(T::Empathy, 0.5),
                self_control: u(T::SelfCtl, 0.5),
                bond: u(T::Bond, 0.5),
                chrono: u(T::Chrono, 0.5),
                learn: u(T::Learn, 0.5),
                passion: u(T::Passion, 0.45),
            },
            graft: r(T::Graft).clamp(0.0, 1.0),
            more: More { thigh: z(T::Thigh, 0.75), neck: z(T::Neck, 0.75), chin: z(T::Chin, 0.8), forehead: z(T::Forehead, 0.75), mouth: z(T::Mouth, 0.75) },
        }
    }
}

/// A flower as you see it on the stem.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bloom {
    /// Petal colour, sRGB.
    pub petal: [u8; 3],
    pub accent: [u8; 3],
    pub petals: u8,
    pub double: bool,
    pub size: f32,
    pub height: f32,
    pub scent: f32,
    pub hardy: f32,
    pub yield_: f32,
    pub pointed: f32,
    pub edge: bool,
    pub vein: bool,
    pub spot: bool,
    pub glow: bool,
    /// What a gardener would call the colour.
    pub name: String,
}

impl Bloom {
    pub fn of(g: &Genome) -> Bloom {
        let t = g.express(&FLOWER);
        let r = |x: T| t[x as usize];
        let anth = if r(T::PWhite) > 0.75 { 0.0 } else { 1.0 };
        let depth = (r(T::PDepth)).clamp(0.05, 1.05);
        let red = r(T::PRed) * anth;
        let blue = r(T::PBlue) * anth;
        let base = if red + blue < 0.05 { 0.35 * anth } else { 0.0 }; // pelargonidin: salmon
        let yellow = r(T::PYellow).min(1.0);
        // Subtractive: each pigment eats part of the spectrum of a white petal.
        let absorb = |k: [f32; 3], q: f32| [(-k[0] * q).exp(), (-k[1] * q).exp(), (-k[2] * q).exp()];
        let cy = absorb([0.10, 2.2, 1.05], red * depth * 1.5);
        let de = absorb([1.25, 1.55, 0.12], blue * depth * 1.6);
        let pe = absorb([0.02, 1.0, 1.35], base * depth * 1.6);
        let ca = absorb([0.02, 0.22, 2.6], yellow * (0.45 + 0.55 * depth));
        let ch = |i: usize| ((cy[i] * de[i] * pe[i] * ca[i]).powf(0.55) * 250.0) as u8;
        let petal = [ch(0), ch(1), ch(2)];
        let accent = if yellow > 0.3 {
            [120, 52, 20]
        } else {
            [(petal[0] as f32 * 0.5) as u8, (petal[1] as f32 * 0.38) as u8, (petal[2] as f32 * 0.5) as u8]
        };
        let glow = r(T::PGlow) > 0.9;
        let name = {
            let c = crate::color::Rgb(petal[0], petal[1], petal[2]);
            let [l, a, b] = c.lab();
            let (ch, h) = ((a * a + b * b).sqrt(), b.atan2(a).to_degrees().rem_euclid(360.0));
            let hue = if ch < 0.035 {
                if l > 0.85 { "white" } else { "grey" }
            } else {
                match h as i32 {
                    0..=20 | 351..=360 => if l > 0.72 { "pink" } else { "crimson" },
                    21..=45 => if l > 0.72 { "salmon" } else { "scarlet" },
                    46..=75 => "orange",
                    76..=115 => "yellow",
                    116..=200 => "green",
                    201..=275 => "blue",
                    276..=318 => if l > 0.65 { "lilac" } else { "violet" },
                    _ => if l > 0.7 { "rose" } else { "magenta" },
                }
            };
            let tone = if l < 0.38 { "black-" } else if l > 0.88 && ch > 0.035 { "pale " } else { "" };
            format!("{tone}{hue}")
        };
        Bloom {
            petal,
            accent,
            petals: (4.0 + r(T::PCount)).round().clamp(4.0, 6.0) as u8,
            double: r(T::PDouble) > 0.9,
            size: 0.7 + 0.45 * r(T::PSize),
            height: 0.35 + 0.45 * r(T::PHeight),
            scent: r(T::PScent).min(1.0),
            hardy: r(T::PHardy).min(1.0),
            yield_: r(T::PYield).min(1.0),
            pointed: r(T::PShape),
            edge: r(T::PEdge) > 0.4,
            vein: r(T::PVein) > 0.4,
            spot: r(T::PSpot) > 0.4,
            glow,
            name,
        }
    }
}

/// An animal's inherited look and usefulness.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coat {
    pub base: [u8; 3],
    pub patch: [u8; 3],
    /// Fraction of the body that is white.
    pub white: f32,
    pub roan: bool,
    pub long: bool,
    pub size: f32,
    pub horn: f32,
    pub milk: f32,
    pub wool: f32,
    pub tame: f32,
    pub speed: f32,
    pub egg: f32,
    pub hardy: f32,
}

impl Coat {
    pub fn of(g: &Genome) -> Coat {
        let t = g.express(&BEAST);
        let r = |x: T| t[x as usize];
        let ph = r(T::APheo).clamp(0.0, 1.0);
        let eu = (0.35 + r(T::AEumel)).clamp(0.0, 1.0) * (1.0 - ph * 0.8);
        use crate::color::Rgb;
        let mut c = Rgb::hex(0xC58A4A).mix(Rgb::hex(0x8A4B22), ph * 0.6).mix(Rgb::hex(0x1E1815), eu);
        if r(T::ADilute) > 0.9 {
            c = c.mix(Rgb::hex(0xB9B0A4), 0.45);
        }
        Coat {
            base: [c.0, c.1, c.2],
            patch: [235, 228, 214],
            white: (r(T::AWhite) + 0.08 * g.devn(T::AWhite)).clamp(0.0, 0.85),
            roan: r(T::ARoan) > 0.5,
            long: r(T::ACoat) > 0.8,
            size: (1.0 + 0.10 * r(T::ASize) + 0.03 * g.devn(T::ASize)).clamp(0.75, 1.3),
            horn: (0.5 + r(T::AHorn)).clamp(0.0, 1.3),
            milk: (1.0 + 0.5 * r(T::AMilk)).max(0.2),
            wool: (1.0 + 0.5 * r(T::AWool)).max(0.2),
            tame: (0.5 + 0.4 * r(T::ATame)).clamp(0.0, 1.0),
            speed: 1.0 + 0.15 * r(T::ASpeed),
            egg: (1.0 + 0.5 * r(T::AEgg)).max(0.2),
            hardy: (1.0 + 0.3 * r(T::Immune)).max(0.3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sane() {
        for sp in [&HUMAN, &FLOWER, &BEAST, &DROID] {
            for l in sp.loci {
                let s: f32 = l.alleles.iter().map(|a| a.freq).sum();
                assert!((s - 1.0).abs() < 0.02, "{} {s}", l.gene);
            }
            // loci on a chromosome must be contiguous for crossover to be right
            let mut seen = vec![];
            for l in sp.loci {
                if seen.last() != Some(&l.chr) {
                    assert!(!seen.contains(&l.chr), "{} chr {} split", l.gene, l.chr);
                    seen.push(l.chr);
                }
            }
        }
    }

    #[test]
    fn sons_get_their_x_from_mother() {
        let mut r = Rng::new(1);
        let pop = Population::default();
        let ma = Genome::founder(&HUMAN, &pop, false, &mut r);
        let pa = Genome::founder(&HUMAN, &pop, true, &mut r);
        let mut sons = 0;
        for _ in 0..200 {
            let c = Genome::cross(&HUMAN, &ma, &pa, &mut r);
            for (i, l) in HUMAN.loci.iter().enumerate().filter(|(_, l)| l.chr == 23) {
                if c.male {
                    assert_eq!(c.pat[i], ABSENT, "{}", l.gene);
                } else {
                    assert_eq!(c.pat[i], pa.mat[i]);
                }
            }
            assert_eq!(c.mt, ma.mt);
            if c.male {
                sons += 1;
                assert_eq!(c.y, pa.y);
            }
        }
        assert!((70..130).contains(&sons));
    }

    #[test]
    fn children_resemble_parents() {
        let mut r = Rng::new(2);
        let pop = Population::default();
        let (mut kin, mut strangers) = (0.0, 0.0);
        for _ in 0..200 {
            let a = Genome::founder(&HUMAN, &pop, false, &mut r);
            let b = Genome::founder(&HUMAN, &pop, true, &mut r);
            let c = Genome::cross(&HUMAN, &a, &b, &mut r);
            kin += a.similarity(&c);
            strangers += a.similarity(&b);
        }
        assert!(kin > strangers + 10.0, "{kin} {strangers}");
    }

    #[test]
    fn height_is_heritable_and_plausible() {
        let mut r = Rng::new(4);
        let pop = Population::default();
        let (mut f, mut m, mut nf, mut nm) = (0.0, 0.0, 0, 0);
        for i in 0..1000 {
            let p = Pheno::of(&Genome::founder(&HUMAN, &pop, i % 2 == 0, &mut r));
            assert!((135.0..210.0).contains(&p.height), "{}", p.height);
            if p.male {
                m += p.height;
                nm += 1;
            } else {
                f += p.height;
                nf += 1;
            }
        }
        assert!((f / nf as f32 - 164.5).abs() < 2.0);
        assert!((m / nm as f32 - 177.0).abs() < 2.0);
    }

    #[test]
    fn haemophilia_is_mostly_male() {
        let mut r = Rng::new(9);
        let pop = Population { bias: vec![("F8", 1, 10.0)], ..Default::default() };
        let (mut m, mut f) = (0, 0);
        for i in 0..2000 {
            let p = Pheno::of(&Genome::founder(&HUMAN, &pop, i % 2 == 0, &mut r));
            if p.med.clot < 0.3 {
                if p.male { m += 1 } else { f += 1 }
            }
        }
        assert!(m > f * 2 && m > 20, "{m} {f}");
    }

    #[test]
    fn red_times_white_gives_blends() {
        // cross a deep red with a white and look for intermediate offspring
        let mut r = Rng::new(5);
        let pop = Population::default();
        let find = |r: &mut Rng, f: &dyn Fn(&Bloom) -> bool| loop {
            let g = Genome::founder(&FLOWER, &pop, false, r);
            if f(&Bloom::of(&g)) {
                return g;
            }
        };
        let red = find(&mut r, &|b| b.petal[0] > 180 && b.petal[1] < 90);
        let white = find(&mut r, &|b| b.petal.iter().all(|c| *c > 235));
        let mut mids = 0;
        for _ in 0..100 {
            let c = Bloom::of(&Genome::cross(&FLOWER, &red, &white, &mut r));
            if (90..235).contains(&(c.petal[1] as i32)) {
                mids += 1;
            }
        }
        assert!(mids > 10, "{mids}");
    }
}
