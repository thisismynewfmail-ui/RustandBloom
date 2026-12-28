//! Putting a body together out of whatever parts there are, dressing it in what will go on it, and painting all of it.
//!
//! Every part is drawn by its own class, to its own size, on a skeleton whose joints are where this particular set of
//! parts puts them (`Shape::joined`). Clothes are cut to that same body, so a dress made for a nandroid sits on her torso
//! whoever's arm comes out of its sleeve; and if it is an arm that nothing could be sewn for, there is no sleeve.

use super::code::Cast;
use super::kit::{Clad, Kit};
use super::press::{self, Press, Pressed};
use super::shell::{self, Coat};
use super::visage::Mask;
use super::{basic, book, fem, labor, misc, nan, wig, Class, Droid, Limb, Lump, Seat};
use crate::body::build::{self, PersonLook, PersonMesh};
use crate::body::drape::Drape;
use crate::anim::ik::limb;
use crate::body::face::{FaceLook, FaceState, FACE};
use crate::body::mesh::{Builder, Surf, V, W};
use crate::body::paint::{self, Layer, Part, ATLAS};
use crate::body::shape::{Shape, PX};
use crate::body::skeleton::*;
use crate::body::wardrobe::*;
use crate::color::{Canvas, Rgb};
use crate::rng::Rng;
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// What there is to see of an android, or of a piece of one: enough to build it from on another thread.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Figure {
    pub head: Option<Limb>,
    pub torso: Option<Limb>,
    pub limbs: [Option<Limb>; 4],
    pub cast: Cast,
    pub on: bool,
    pub charge: f32,
    pub dread: f32,
    /// it has been through a press, and what was pressed together with the head
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press: Option<Pressed>,
}

impl Figure {
    pub fn of(d: &Droid, cast: Cast, charge: f32) -> Figure {
        Figure { head: Some(d.head), torso: d.torso, limbs: d.limbs, cast, on: d.on, charge, dread: d.dread, press: d.press.as_deref().cloned() }
    }
    /// Something with nobody in it. (A head may have, and then one sees that: the lamps behind its eyes are lit.)
    pub fn lump(l: &Lump) -> Figure {
        let awake = l.limb.soul != 0;
        let mut f = Figure { head: None, torso: None, limbs: [None; 4], cast: Cast::plain(), on: awake, charge: awake as u8 as f32, dread: 0.0, press: None };
        match l.limb.seat {
            Seat::Head => f.head = Some(l.limb),
            Seat::Torso => (f.torso, f.limbs) = (Some(l.limb), l.on),
            s => f.limbs[s.hook().expect("a limb")] = Some(l.limb),
        }
        f
    }
    fn limb(&self, s: Seat) -> Option<&Limb> {
        match s { Seat::Head => self.head.as_ref(), Seat::Torso => self.torso.as_ref(), _ => self.limbs[s.hook()?].as_ref() }
    }
    /// Changes when it has to be built again.
    pub fn key(&self) -> u64 {
        let k = Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
        self.press.as_ref().map_or(k, |p| crate::rng::splitmix(k ^ p.key()))
    }
    fn parts(&self) -> impl Iterator<Item = &Limb> {
        Seat::ALL.into_iter().filter_map(|s| self.limb(s))
    }
    /// What they are painted: shell, second colour, trim, and the metal of the joints.
    fn hues(&self) -> [Rgb; 4] {
        let l = self.torso.as_ref().or_else(|| self.parts().next());
        l.map_or([Rgb::BLACK; 4], |l| { let t = shell::tints(l, &l.model().paint); [t.shell, t.second, t.trim, t.joint] })
    }
    /// What it does to a shell to be bent like that. (Whoever is in there has had theirs already, `Limb::wear_by`.)
    fn cracked(mut self) -> Figure {
        let worn = |l: Limb| {
            let a = shell::age(&l);
            let a = (a + 0.35).max(1.3 + 1.1 * crate::rng::hash01(l.seed as u64, &[0x9E55]).powi(2)).min(4.3);
            let mut l = Limb { grade: (5.0 - a).ceil() as u8, wear: ((a - a.floor()) * 100.0) as u8, ..l };
            l.get_on(super::Soil::Oil, 0.22);
            l
        };
        self.torso = self.torso.map(worn);
        self.limbs = self.limbs.map(|l| l.map(worn));
        self
    }
    /// As they were before they went into the press, if they have been through one.
    fn whole(&self) -> Figure {
        let with = self.press.as_ref().and_then(|p| p.with);
        let mut f = Figure { press: None, ..self.clone() };
        if let Some(l) = with {
            let g = Figure::lump(&l);
            (f.torso, f.limbs) = (g.torso, g.limbs);
        }
        f
    }
    /// The measurements of the whole.
    pub fn shape(&self) -> Shape {
        if let Some(p) = &self.press {
            let size = p.press.half() * 2.0 * PX;
            let mut s = Figure { press: None, torso: None, limbs: [None; 4], ..self.clone() }.shape();
            // (with the head on top of it all of that is one thing, and as high as both)
            let high = size.y + if p.out && self.head.is_some() { s.h } else { 0.0 };
            (s.chin, s.h, s.head_h, s.head_w, s.head_d) = (0.0, high, high, size.x, size.z);
            return s;
        }
        let own = |s: Seat| self.limb(s).map(|l| l.shape());
        let head = own(Seat::Head);
        let Some(torso) = own(Seat::Torso) else {
            return match head {
                Some(h) => h.only_head(),
                // (a single arm, a single leg: it is measured by the body it was made for)
                None => Seat::LIMBS.into_iter().find_map(own).unwrap_or_else(|| book::HER.shape(0.0, 0.0)),
            };
        };
        let gear = self.torso.expect("just measured").model().gear;
        let limbs = Seat::LIMBS.map(own);
        let [al, ar, ll, lr] = &limbs;
        // what it stands on: legs, or its own works, or what is left of its hips
        let stand = if gear.legs() { torso.hip - torso.crotch + 1.1 * torso.s } else { torso.hip };
        let legs = if gear.legs() { [ll.as_ref(), lr.as_ref()] } else { [None, None] };
        let head = head.unwrap_or_else(|| torso.clone());
        Shape::joined(&head, &torso, [al.as_ref().or(ar.as_ref()).unwrap_or(&torso), ar.as_ref().or(al.as_ref()).unwrap_or(&torso)], legs, stand)
    }
}

impl Limb {
    /// The measurements of the body it was made for, as this casting of it came out.
    pub fn shape(&self) -> Shape {
        self.model().build.shape(self.cast(2) * 2.6, self.cast(3) * 2.6)
    }
}
/// Metres, from the soles to the crown.
pub fn tall(d: &Droid) -> f32 {
    Figure::of(d, Cast::plain(), 1.0).shape().h / PX
}

/// Will this part take anything over it?
fn takes(l: Option<&Limb>) -> bool {
    l.is_some_and(|l| l.class.wears())
}
/// What of an outfit will go on a body with these parts.
pub fn goes_on(f: &Figure, s: Slot) -> bool {
    let (h, t) = (takes(f.head.as_ref()), takes(f.torso.as_ref()));
    let leg = takes(f.limbs[2].as_ref()) || takes(f.limbs[3].as_ref());
    let arm = takes(f.limbs[0].as_ref()) || takes(f.limbs[1].as_ref());
    match s {
        Slot::Hat | Slot::Face => h,
        Slot::InnerTop | Slot::OuterTop | Slot::Jacket | Slot::Waist | Slot::Neck | Slot::Back => t,
        Slot::InnerBottom | Slot::OuterBottom => t,
        Slot::FeetInner | Slot::FeetOuter => leg,
        Slot::Hands => arm,
    }
}

fn draw(k: &mut Kit) {
    match k.l.class { Class::Basic => basic::part(k), Class::Fembot => fem::part(k), Class::Nandroid => nan::part(k), Class::Labor => labor::part(k), Class::Misc => misc::draw(k) }
}
fn colour(c: &mut Canvas, q: &Coat, seat: Seat) {
    match q.l.class { Class::Basic => basic::paint(c, q, seat), Class::Fembot => fem::paint(c, q, seat), Class::Nandroid => nan::paint(c, q, seat), Class::Labor => labor::paint(c, q, seat), Class::Misc => misc::colour(c, q, seat) }
}
/// The wig on a head, if it has one: which, and its colour.
fn hair(l: &Limb, cast: &Cast) -> Option<(&'static wig::Wig, Rgb)> {
    let (w, c) = match l.model().art { book::Art::Nan(a) => (a.wig, a.hair), book::Art::Fem(a) => (a.wig?, a.hair), book::Art::Basic(a) => (a.wig?, a.hair), _ => return None };
    Some((w, cast.wig(Rgb::hex(c))))
}

/// Every face of an android catches the light by itself: they are cut, not grown. Degrees, as `Builder::finish` takes them.
const FACET: f32 = 2.0;

struct Made {
    body: Builder,
    face: Builder,
    atlas: Canvas,
    shape: Shape,
    rest: Rest,
}

/// Build whatever there is of it, in whatever it has on.
fn make(f: &Figure, look: Option<&PersonLook>, seed: u64) -> Made {
    let none = Outfit::default();
    let o = look.map_or(&none, |p| &p.outfit);
    let shown = |s: Slot| o.get(s).filter(|_| goes_on(f, s));
    let mut s = f.shape();
    s.drape = if f.torso.is_some_and(|t| t.class.wears() && t.model().gear.legs()) { Drape::of(shown, &s) } else { None };
    let rest = Rest::new(&s);
    let (mut b, mut face) = (Builder::default(), Builder::default());
    // what is hard is painted finer than what is woven (`shell::FINE`)
    let mut atlas = Canvas::new(shell::SHEET, shell::SHEET);
    let mut cloth = Canvas::new(ATLAS, ATLAS);

    // what is over what
    let top = shown(Slot::OuterTop).or(shown(Slot::Jacket)).map(|g| g.def().cut);
    let coat = shown(Slot::Jacket).map(|g| g.def().cut);
    let low = shown(Slot::OuterBottom).map(|g| g.def().cut);
    let sleeve = top.map_or(0.0, |c| c.sleeve).max(coat.map_or(0.0, |c| c.sleeve)).max(0.0);
    let skirt = [top, coat, low].into_iter().flatten().any(|c| c.skirt > 4.0);
    let hat = shown(Slot::Hat).and_then(|g| crate::body::hair::hidden(Some(g.def().form)));
    let clad = Clad {
        chest: top.is_some_and(|c| c.hem > 6.0), hips: low.is_some() || skirt, sleeve: sleeve as u8, legs: low.map_or(0.0, |c| c.legs.max(0.0)) as u8, shoes: shown(Slot::FeetOuter).is_some_and(|g| g.def().form != Form::Sandal), gloves: shown(Slot::Hands).is_some(),
        hat: hat.is_some_and(|h| h.1 > 0.5), face: shown(Slot::Face).is_some(), skirt,
        lenses: shown(Slot::Face).map_or(0, |g| match g.def().form { Form::Glasses => 1, Form::Round => 2, Form::Shades => 3, Form::Monocle => 4, _ => 0 }),
    };
    let bare = [f.head.is_none(), f.limbs[0].is_none(), f.limbs[1].is_none(), f.limbs[2].is_none(), f.limbs[3].is_none()];
    let legless = f.torso.is_some_and(|t| !t.model().gear.legs());

    for seat in Seat::ALL {
        let Some(l) = f.limb(seat) else { continue };
        if seat.leg() && legless {
            continue;
        }
        let k = match seat { Seat::Head => s.head_h / 12.6, Seat::Torso => s.s, _ if seat.arm() => s.arm_at(seat.side()).s, _ => s.leg_at(seat.side()).s };
        let mut kit = Kit { b: &mut b, f: &mut face, s: &s, rest: &rest, l: *l, m: l.model(), seat, k, clad: if l.class.wears() { clad } else { Clad::default() }, bare, cast: f.cast, r: l.dice(0xA55E) };
        let from = kit.b.v.len();
        draw(&mut kit);
        kit.polish(from);
        colour(&mut atlas, &Coat::of(l, &l.model().paint), seat);
        if let Some(word) = l.stamped() {
            stamped(&mut b, from, &s, word, l.seed);
        }
    }
    // straps, buckles and spectacles are coloured from the ordinary dabs of the skin layer
    paint::plain_dabs(&mut cloth);
    if let Some((w, c)) = f.head.as_ref().and_then(|h| hair(h, &f.cast)) {
        let h = f.head.expect("it has hair");
        let keep = match h.grade { 0 => 0.0, 1 => 0.34, 2 => 0.80, _ => 1.0 };
        wig::build(&mut b, &s, w, &f.cast, h.seed as u64, hat.map(|h| h.1), keep);
        wig::dye(&mut atlas, c, w.up, w.rolled(), h.seed as u64, (5 - h.grade.min(5)) as f32);
    }

    // ---- clothes, on whatever will take them
    let gone = |x: B| {
        let side = |s: Seat| build::descends(x, s.bone());
        Seat::LIMBS.into_iter().any(|s| side(s) && !takes(f.limb(s)))
    };
    let cx = build::Ctx { s: &s, rest: &rest };
    let on_leg = |p: Part| match p { Part::Leg(q) | Part::Foot(q) => takes(f.limbs[2 + (q > 0) as usize].as_ref()), _ => true };
    if let Some(g) = shown(Slot::FeetInner) {
        paint::garment_on(&mut cloth, Layer::Skin, g, &on_leg);
    }
    for (slot, layer) in [(Slot::OuterBottom, Layer::Bottom), (Slot::OuterTop, Layer::Top), (Slot::FeetOuter, Layer::Over), (Slot::Hands, Layer::Over), (Slot::Jacket, Layer::Over)] {
        if let Some(g) = shown(slot) {
            build::wear(&mut b, &cx, g, layer, &gone, o);
            paint::garment(&mut cloth, layer, g);
        }
    }
    for slot in [Slot::Waist, Slot::Neck, Slot::Back] {
        if let Some(g) = shown(slot) {
            build::extra(&mut b, &cx, g.def().cut.extra, Layer::Skin, 0.9 * s.s, true);
        }
    }
    if let Some(g) = shown(Slot::Hat) {
        build::hat_mesh(&mut b, &s, g);
        paint::hat(&mut cloth, g);
    }
    // (glasses are ground for eyes where a person has them; hers are as large as saucers, and she sees to it herself)
    if let Some(g) = shown(Slot::Face).filter(|_| clad.lenses == 0 || f.head.is_none_or(|h| !(h.class == Class::Nandroid || h.class == Class::Fembot && super::fem::OWN_GLASSES))) {
        build::face_wear(&mut b, &s, g);
    }
    let _ = seed;
    shell::lay(&mut atlas, &cloth);
    Made { body: b, face, atlas, shape: s, rest }
}

/// What the carousel in a yard has put on somebody's breast: a frame with a word in it, by an arm that swings. It is red ink on whatever is there, so there is some only where the rubber got to; and it
/// lies on the shell like the shell itself, bends with it, and goes into the press with it.
fn stamped(b: &mut Builder, from: usize, s: &Shape, word: &str, seed: u32) {
    let (wide, high) = (shell::long(word) + 6, 11);
    let h = |k: &[i64]| crate::rng::hash01(seed as u64 ^ 0x57A3, k);
    // (as large as there is room for, a little askew, and never quite in the middle)
    let neck = s.chin - 0.55 * s.head_h / 12.6;
    let all = (0.36 * s.s).min(8.6 * s.s / wide as f32);
    let askew = Vec2::new((h(&[1]) - 0.5) * 1.4 * s.s, neck - (0.33 + 0.08 * h(&[2])) * (neck - s.hip));
    let (sin, cos) = ((h(&[3]) - 0.5) * 0.42).sin_cos();
    // ---- what there is in front of it to be printed on
    let skin: Vec<([Vec3; 3], W)> = b.v[from..].chunks_exact(4).flat_map(|q| [[0, 1, 2], [0, 2, 3]].map(|i| (i.map(|i| q[i].p), q[0].w))).filter(|(t, _)| t[0].z.min(t[1].z).min(t[2].z) < 0.0).collect();
    // where a point of the stamp comes to lie, if that is so far up or down, so far to one side, and so large
    let lies = |(up, aside, size): (f32, f32, f32)| {
        let px = all * size;
        let mid = askew + Vec2::new(aside * s.s, up * (neck - s.hip));
        // (whoever reads it stands in front of them: what is right for him is left for them)
        (px, mid, move |x: i32, y: i32| { let q = Vec2::new(x as f32 - wide as f32 * 0.5, high as f32 * 0.5 - y as f32) * px; mid + Vec2::new(-(q.x * cos - q.y * sin), q.x * sin + q.y * cos) })
    };
    let near = |mid: Vec2, far: f32| -> Vec<&([Vec3; 3], W)> {
        skin.iter().filter(|(t, _)| {
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            lo.x < mid.x + far && hi.x > mid.x - far && lo.y < mid.y + far && hi.y > mid.y - far
        }).collect()
    };
    let front = |near: &[&([Vec3; 3], W)], p: Vec2| near.iter().filter_map(|(t, w)| {
        let [a, b, c] = t.map(|q| q.truncate());
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 1e-6 { return None }
        let k = Vec3::new((b - p).perp_dot(c - p), (c - p).perp_dot(a - p), (a - p).perp_dot(b - p)) / area;
        (k.min_element() >= -1e-4).then(|| (t[0].z * k.x + t[1].z * k.y + t[2].z * k.z, *w))
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    // ---- pressed on there: what of it is to be seen, and how much there would have been of it
    let pressed = |place: (f32, f32, f32)| -> (Vec<V>, usize) {
        let (px, mid, at) = lies(place);
        if at(0, 0).y.max(at(wide, 0).y) > neck || at(0, high).y.min(at(wide, high).y) < s.hip { return (vec![], 0) }
        let near = near(mid, (wide + high) as f32 * px);
        let sheet: Vec<Option<(f32, W)>> = (0..=high).flat_map(|y| (0..=wide).map(move |x| (x, y))).map(|(x, y)| front(&near, at(x, y))).collect();
        let touched = |x: i32, y: i32| sheet[(y * (wide + 1) + x) as usize];
        // (it stops at whatever stands out furthest, and gives a little)
        let Some(first) = sheet.iter().flatten().map(|q| q.0).min_by(|a, b| a.total_cmp(b)) else { return (vec![], 0) };
        let uv = paint::Sw::Red.uv(Layer::Skin);
        let (mut v, mut all_of_it) = (vec![], 0);
        for y in 0..high {
            for x in 0..wide {
                let rim = x == 0 || y == 0 || x == wide - 1 || y == high - 1;
                let corner = (x == 0 || x == wide - 1) && (y == 0 || y == high - 1);
                let inked = rim && !corner || shell::written(word, x - 3, y - 3);
                // (the pad was dry in one place, and there is always hair on it)
                let dry = crate::noise::tile_value(seed as u64 ^ 0x1D, x as f32 / 6.0, y as f32 / 3.0, 64);
                if !inked || dry < 0.16 || h(&[x as i64, y as i64, 7]) < 0.05 {
                    continue;
                }
                all_of_it += 1;
                let c = [touched(x, y), touched(x, y + 1), touched(x + 1, y + 1), touched(x + 1, y)];
                let [Some(p), Some(q), Some(r), Some(t)] = c else { continue };
                let z = [p.0, q.0, r.0, t.0];
                let (lo, hi) = (z.iter().copied().fold(f32::MAX, f32::min), z.iter().copied().fold(f32::MIN, f32::max));
                if hi - lo > 1.6 * px || lo > first + 2.6 * s.s {
                    continue;
                }
                let ends = [at(x, y), at(x, y + 1), at(x + 1, y + 1), at(x + 1, y)];
                let uv = uv + Vec2::new(1.0 + (x % 6) as f32, 1.0 + (y % 6) as f32);
                let shade = (150.0 + 90.0 * dry) as u8;
                for i in 0..4usize {
                    v.push(V { p: ends[i].extend(z[i] - 0.05 * s.s), uv: uv + Vec2::new((i > 1) as u8 as f32, (i == 1 || i == 2) as u8 as f32) * 0.4, w: [p, q, r, t][i].1, c: [shade, shade, shade, 255] });
                }
            }
        }
        (v, all_of_it)
    };
    let enough = |(v, all_of_it): &(Vec<V>, usize)| v.len() / 4 * 10 >= all_of_it * 7 && !v.is_empty();
    let mut best = pressed((0.0, 0.0, 1.0));
    if !enough(&best) {
        // (where there is a grille or a hole it does not take. They have a look where there is most of somebody, lower or higher, to one side, and press it on there; or they take the small one)
        let mut v: Vec<(f32, (f32, f32, f32))> = [0.0f32, -0.10, 0.10, -0.20, -0.30, 0.17].into_iter().flat_map(|up| [0.0f32, -1.8, 1.8, -3.4, 3.4].into_iter().flat_map(move |aside| [1.0f32, 0.78, 0.6].map(move |size| (up, aside, size)))).map(|q| {
            let (px, mid, at) = lies(q);
            let near = near(mid, (wide + high) as f32 * px);
            let z: Vec<Option<f32>> = (0..4).flat_map(|y| (0..12).map(move |x| (x, y))).map(|(x, y)| front(&near, at(x * wide / 11, y * high / 3)).map(|f| f.0)).collect();
            let first = z.iter().flatten().copied().fold(f32::MAX, f32::min);
            let takes = z.iter().flatten().filter(|z| **z < first + 2.2 * s.s).count() as f32 / z.len() as f32;
            (takes - 0.5 * q.0.abs() - 0.03 * q.1.abs() - 0.5 * (1.0 - q.2), q)
        }).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, q) in v.into_iter().take(7) {
            let one = pressed(q);
            if one.0.len() > best.0.len() { best = one }
            if enough(&best) { break }
        }
    }
    let best = best.0;
    b.v.extend(best);
}

fn mask(f: &Figure, seed: u64) -> Option<Box<Mask>> {
    f.head.map(|head| Box::new(Mask { head, cast: f.cast, on: f.on, charge: f.charge, dread: f.dread, seed: seed ^ head.seed as u64 }))
}
/// A `FaceLook` that is all mask.
fn face_of(f: &Figure, seed: u64) -> FaceLook {
    FaceLook {
        skin: Rgb::hex(0xD9D6D5), hair: Rgb::BLACK, iris: [Rgb::BLACK; 2], male: false, age: 26.0, eye_w: 1.0, eye_h: 1.0, eye_gap: 0.0, tilt: 0.0, lash: 0.0, brow: 0.0, arch: 0.0, nose: 0.0, lip: 0.0, freckle: 0.0, liner: 0.0,
        shadow: None, lipstick: None, stubble: 0.0, mole: None, marks: vec![], seed, mask: mask(f, seed),
    }
}

/// The whole of somebody, as `body::build::build` gives it.
pub fn build(p: &PersonLook, f: &Figure) -> PersonMesh {
    let scale = 1.0 / PX;
    if let Some(q) = &f.press {
        return in_a_box(p, f, q);
    }
    let m = make(f, Some(p), p.seed);
    PersonMesh { body: m.body.finish(FACET, scale, Vec2::splat(ATLAS as f32)), face: m.face.finish(FACET, scale, Vec2::splat(FACE as f32)), atlas: m.atlas, look: face_of(f, p.seed), rest: m.rest, shape: m.shape }
}

/// Fold up whatever there was of them, in whatever they had on, and shut the walls on it. Somebody who is in there looks out of the front of it, or out of the
/// top of a slab, and that is where their face stays when there is nobody behind it any more. Of the husks the carts bring, who never were anybody, nobody
/// has seen to it which way up they went in.
fn squeezed(f: &Figure, p: &Press, look: Option<&PersonLook>, seed: u64) -> press::Squeezed {
    let front = f.head.is_some_and(|h| h.soul != 0 || h.first != 0);
    let whole = f.whole().cracked();
    let m = make(&whole, look, seed);
    // (what is on the plate is the number of the trunk, for that is where they have it on themselves; or of whatever else there is)
    let first = whole.torso.as_ref().or(whole.head.as_ref()).or(whole.limbs.iter().flatten().next());
    press::squeezed(&press::Whole { body: &m.body, face: &m.face, atlas: &m.atlas, shape: &m.shape, rest: &m.rest, front, lit: f.on, number: first.map_or(0, |l| l.seed), kilos: whole.parts().map(|l| l.mass()).sum(), hues: whole.hues() }, p)
}
/// The same, with the head on top of it, if it was left out: by the end of its neck, as it would stand on a shelf. It is one thing with the block all the same, and hangs on the one bone with it; and
/// there is one picture for both, the one beside the other.
fn blocked(f: &Figure, q: &Pressed, look: Option<&PersonLook>, seed: u64) -> press::Squeezed {
    if !q.out || f.head.is_none() {
        return squeezed(f, &q.press, look, seed);
    }
    let mut s = squeezed(&Figure { head: None, ..f.clone() }, &q.press, look, seed);
    let m = make(&Figure { press: None, torso: None, limbs: [None; 4], ..f.clone() }, look, seed);
    let mut both = Canvas::new(s.atlas.w + m.atlas.w, s.atlas.h.max(m.atlas.h));
    both.blit(&s.atlas, 0, 0);
    both.blit(&m.atlas, s.atlas.w, 0);
    let fine = shell::FINE as f32;
    // (it was set down before the iron was cold, and has gone in a little)
    let (up, along) = (Vec3::Y * (q.press.half().y * 2.0 * PX - 0.5), Vec2::X * s.atlas.w as f32 / fine);
    s.body.v.extend(m.body.v.iter().map(|v| V { p: v.p + up, uv: v.uv + along, w: W::one(B::Head), ..*v }));
    s.face.v.extend(m.face.v.iter().map(|v| V { p: v.p + up, w: W::one(B::Head), ..*v }));
    s.plan = Vec2::new(both.w as f32, both.h as f32) / fine;
    s.atlas = both;
    s
}
/// Somebody who has been through a press: a head whose skull is a cube (`press`), and everything they had with them is in it. All of it hangs on the bone of
/// the head, and the face on the front of it goes on as it always did.
fn in_a_box(p: &PersonLook, f: &Figure, q: &Pressed) -> PersonMesh {
    let mut s = blocked(f, q, Some(p), p.seed);
    // (what somebody looks out of on a slab is on top of it. In their own space it is in front, as anybody's is: `anim::laid` puts them down as they lie)
    let up = q.press.own().inverse();
    if up != Quat::IDENTITY {
        s.body.v.iter_mut().chain(&mut s.face.v).for_each(|v| v.p = up * v.p);
    }
    let shape = f.shape();
    PersonMesh { body: s.body.finish(FACET, 1.0 / PX, s.plan), face: s.face.finish(FACET, 1.0 / PX, Vec2::splat(FACE as f32)), atlas: s.atlas, look: face_of(f, p.seed), rest: Rest::new(&shape), shape }
}

/// A part with nobody using it: what lies on the ground, hangs on a hook, is in somebody's hand, or stands in a square of
/// the bag. It does not move, so its joints are where they were left.
#[derive(Clone)]
pub struct Loose {
    pub body: Surf,
    pub face: Surf,
    pub atlas: Canvas,
    pub mien: Canvas,
    /// the box it fills, metres, standing or hanging as it does on a body; the middle of it is at nought
    pub lo: Vec3,
    pub hi: Vec3,
    /// and where that middle is on the body it was cut to
    pub mid: Vec3,
}

/// How whatever there is of it hangs, when what held it straight is not holding it any more. `shut`: how far something in it is
/// closing its hand, or drawing up its foot, 0..1.
fn hung(l: &Lump, f: &Figure, shut: f32) -> Pose {
    let mut pose = Pose::default();
    let mut r = Rng::new(l.limb.seed as u64 ^ 0x1005E);
    let hang = |pose: &mut Pose, s: Seat, r: &mut Rng, k: f32| {
        let q = s.side();
        if s.arm() {
            let [_, ua, fa, ha, fi, th] = B::arm(q);
            pose.rot[ua.i()] = Quat::from_rotation_z(q * 0.14 * k) * Quat::from_rotation_x(0.10 * k);
            pose.rot[fa.i()] = Quat::from_rotation_x((0.35 + 0.5 * r.f32()) * k + 0.10 * shut);
            pose.rot[ha.i()] = Quat::from_rotation_x((r.f32() - 0.3) * 0.7 * k + 0.32 * shut) * Quat::from_rotation_z(-q * 0.2 * k);
            pose.rot[fi.i()] = Quat::from_rotation_z(-q * (0.5 + 0.7 * r.f32() + 0.95 * shut));
            pose.rot[th.i()] = Quat::from_rotation_z(-q * (0.3 + 0.75 * shut));
        } else {
            let [t, s2, ft, _] = B::leg(q);
            pose.rot[t.i()] = Quat::from_rotation_z(q * 0.08 * k) * Quat::from_rotation_x((0.05 + 0.25 * r.f32()) * k);
            pose.rot[s2.i()] = Quat::from_rotation_x(-(0.15 + 0.55 * r.f32()) * k - 0.16 * shut);
            pose.rot[ft.i()] = Quat::from_rotation_x(-0.45 * r.f32() * k + 0.55 * shut);
        }
    };
    for s in Seat::LIMBS {
        if f.limb(s).is_some() {
            hang(&mut pose, s, &mut r, if l.limb.seat == Seat::Torso { 0.8 } else { 1.0 });
        }
    }
    pose
}

/// Something in it has not heard yet. Where every corner of `q.body` is when it has closed its hand, or drawn up its foot, as far as it
/// goes, and which way the skin looks there: for a while it goes to and fro between the two (`life::spark`, `Stage::quick`).
pub fn clenched(l: &Lump, q: &Loose) -> Vec<(Vec3, Vec3)> {
    let f = Figure::lump(l);
    let rest = Rest::new(&f.shape());
    let [a, b] = [0.0, 1.0].map(|shut| Frames::solve(&rest, &hung(l, &f, shut)));
    let goes: Vec<glam::Affine3A> = (0..NB).map(|i| b.skin(&rest, i) * a.skin(&rest, i).inverse()).collect();
    let s = &q.body;
    (0..s.pos.len()).map(|i| {
        let (at, n) = ((Vec3::from(s.pos[i]) + q.mid) * PX, Vec3::from(s.nrm[i]));
        let (mut to, mut looks) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let (g, w) = (&goes[s.bone[i][k] as usize], s.wgt[i][k]);
            if w > 0.0 {
                to += g.transform_point3(at) * w;
                looks += g.transform_vector3(n) * w;
            }
        }
        (to / PX - q.mid, looks.normalize_or(n))
    }).collect()
}

pub fn loose(l: &Lump) -> Loose {
    let f = Figure::lump(l);
    let m = make(&f, None, l.limb.seed as u64);
    let pose = hung(l, &f, 0.0);
    baked(&f, m, &pose, l.limb.seed as u64, &Default::default())
}
/// Put into a pose for good, and the middle of it at nought.
fn baked(f: &Figure, m: Made, pose: &Pose, seed: u64, st: &FaceState) -> Loose {
    let fr = Frames::solve(&m.rest, pose);
    let skin: Vec<glam::Affine3A> = (0..NB).map(|i| fr.skin(&m.rest, i)).collect();
    let bake = |b: &Builder, tex: f32| {
        let mut b = b.clone();
        for v in &mut b.v {
            let p = v.p;
            v.p = v.w.0.iter().filter(|w| w.1 > 0.0).map(|(i, w)| skin[*i as usize].transform_point3(p) * *w).sum();
        }
        b.finish(FACET, 1.0 / PX, Vec2::splat(tex))
    };
    let (mut body, mut face) = (bake(&m.body, ATLAS as f32), bake(&m.face, FACE as f32));
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in &body.pos {
        (lo, hi) = (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)));
    }
    if body.pos.is_empty() {
        (lo, hi) = (Vec3::splat(-0.05), Vec3::splat(0.05));
    }
    let mid = (lo + hi) * 0.5;
    for p in body.pos.iter_mut().chain(face.pos.iter_mut()) {
        *p = (Vec3::from(*p) - mid).into();
    }
    Loose { body, face, atlas: m.atlas, mien: mien(f, seed, st), lo: lo - mid, hi: hi - mid, mid }
}
/// What is on the front of the head of it, if it has one: one picture, and it stays like that.
fn mien(f: &Figure, seed: u64, st: &FaceState) -> Canvas {
    if f.head.is_some() { crate::body::face::paint(&face_of(f, seed), st) } else { Canvas::filled(1, 1, Rgb::BLACK) }
}

/// A part nobody is in that has been through a press: with its middle at nought, as `loose` has it, and it fills the box `Press::half` says. `mid` is said
/// from the middle of its underside.
pub fn pressed(l: &Lump, p: &Press) -> Loose {
    let mut f = Figure::lump(l);
    f.on = false;
    a_box(&f, &Pressed { press: *p, with: None, out: false }, l.limb.seed as u64)
}
fn a_box(f: &Figure, p: &Pressed, seed: u64) -> Loose {
    let s = blocked(f, p, None, seed);
    let half = p.press.half();
    let (mut body, mut face) = (s.body.finish(FACET, 1.0 / PX, s.plan), s.face.finish(FACET, 1.0 / PX, Vec2::splat(FACE as f32)));
    for q in body.pos.iter_mut().chain(face.pos.iter_mut()) {
        q[1] -= half.y;
    }
    Loose { body, face, atlas: s.atlas, mien: mien(f, seed, &dead(seed)), lo: -half, hi: half, mid: Vec3::Y * half.y }
}
/// The face of somebody there is nobody behind: no light in it, and nobody has closed its eyes.
fn dead(seed: u64) -> FaceState {
    let h = |k: i64| crate::rng::hash01(seed, &[k, 0xDEAD]);
    let lid = if h(1) < 0.25 { 0.0 } else { 0.35 + 0.65 * h(2) };
    FaceState { lid: [lid, (lid + 0.3 * h(3) - 0.1).clamp(0.0, 1.0)], gaze: [[1.2 * h(4) - 0.6, 0.8 * h(5) - 0.6]; 2], smile: -0.1, open: 0.35 * h(6) * h(6), power: 0.0, ..Default::default() }
}

/// One of those nobody is in, all of it, as it hangs on the rail: by the neck, its wrists where the yoke has them (`life::mill::view::yoked`), its head on its
/// breast. It does not move, and nothing in it is lit. `mid` is said from the end of the neck, which is where it is held: whoever hangs it up puts the
/// middle of it there. If it has been through a press it is that (`pressed`), and `mid` is said from the middle of its underside.
pub fn husked(d: &Droid) -> Loose {
    let seed = d.head.seed as u64;
    let f = Figure { on: false, charge: 0.0, ..Figure::of(d, Cast::plain(), 0.0) };
    if let Some(q) = &d.press {
        return a_box(&f, q, seed);
    }
    let mut m = make(&f, None, seed);
    press::dark(&mut m.atlas);
    let held = crate::life::mill::view::yoked(&crate::world::rig::cargo(d, 0.0));
    let pose = hanging(&f, &m.shape, &m.rest, &held.at, &mut Rng::new(seed ^ 0x4E6));
    let end = Vec3::Y * (m.shape.chin - 0.55 * m.shape.head_h / 12.6) / PX;
    let mut q = baked(&f, m, &pose, seed, &dead(seed));
    q.mid -= end;
    q
}
/// A dead weight on a hook. `at`: where the wrists are, from the end of the neck.
fn hanging(f: &Figure, s: &Shape, rest: &Rest, at: &[Option<Vec3>; 4], r: &mut Rng) -> Pose {
    let mut q = Pose::default();
    let mut j = |k: f32| (r.f32() - 0.5) * 2.0 * k;
    let (x, y, z) = (Quat::from_rotation_x, Quat::from_rotation_y, Quat::from_rotation_z);
    // the head on the breast, and what hangs from it hangs down
    let (nod, roll) = (0.58 + j(0.14), j(0.30));
    q.rot[B::Neck.i()] = x(-0.45 * nod) * z(0.4 * roll);
    q.rot[B::Head.i()] = x(-0.55 * nod) * z(0.6 * roll) * y(j(0.16));
    for b in [B::Tail1, B::LockL1, B::LockR1] {
        q.rot[b.i()] = z(-0.8 * roll) * x(0.8 * nod);
    }
    q.rot[B::Spine.i()] = x(j(0.04)) * z(j(0.05));
    for side in [-1.0f32, 1.0] {
        let [t, s2, ft, _] = B::leg(side);
        q.rot[t.i()] = z(side * (0.05 + j(0.03))) * x(0.06 + j(0.09));
        q.rot[s2.i()] = x(-0.14 + j(0.12));
        q.rot[ft.i()] = x(-0.52 + j(0.16)) * z(-side * 0.06);
    }
    let fr = Frames::solve(rest, &q);
    let end = Vec3::Y * (s.chin - 0.55 * s.head_h / 12.6);
    for (i, seat) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|a| f.limb(a.1).is_some()) {
        let side = seat.side();
        let [_, ua, fa, ha, fi, th] = B::arm(side);
        let sh = fr.pos(ua);
        let (ru, rl) = (rest.at(fa) - rest.at(ua), rest.at(ha) - rest.at(fa));
        let to = at[i].map_or(sh + Vec3::new(side * 0.30, -1.0, -0.12) * (ru.length() + rl.length()) * 0.96, |p| end + p);
        let l = limb(sh, to, Vec3::new(side * 0.6, -1.0, 0.35), ru, rl, false);
        q.rot[ua.i()] = fr.rot(B::Chest).inverse() * l.upper;
        q.rot[fa.i()] = l.upper.inverse() * l.lower;
        // (out of a cuff a hand hangs down again, as far as a wrist goes)
        let down = l.lower.inverse() * (x(j(0.2)) * z(side * 0.25));
        let far = down.to_scaled_axis().length();
        q.rot[ha.i()] = Quat::IDENTITY.slerp(down, (1.35 / far.max(0.01)).min(1.0));
        q.rot[fi.i()] = z(-side * (0.45 + j(0.25)));
        q.rot[th.i()] = z(-side * 0.25);
    }
    q
}

#[cfg(test)]
mod tests {
    use super::super::{founder, STAMPS};
    use super::*;
    use crate::droid::code;

    fn look(f: &Figure, o: Outfit) -> PersonLook {
        let p = f.head.unwrap().model().build.person(0.0);
        PersonLook { pheno: p, cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: o, seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None }
    }

    /// What the yard thinks of somebody is on the front of them, and can be read: it is on every shell there is, on nobody who was never there, and it goes when they are sprayed or made as new.
    #[test]
    fn it_says_what_they_thought_of_her() {
        for (n, c) in Class::ALL.into_iter().enumerate() {
            for i in 0..book::models(c).len() as u8 {
                let mut l = Lump { limb: Limb::new(c, i, Seat::Torso, 300 + n as u32 * 31 + i as u32), on: [None; 4] };
                let built = |l: &Lump| make(&Figure::lump(l), None, 7).body.v;
                let plain = built(&l);
                l.limb.mark = 1 + i % 3;
                let v = built(&l);
                let ink = &v[plain.len()..];
                assert!(ink.len() >= 4 * 40, "{c:?} {i}: {} squares of {}", ink.len() / 4, STAMPS[i as usize % 3]);
                let (neck, hip) = { let s = Figure::lump(&l).shape(); (s.chin, s.hip) };
                for q in ink.chunks_exact(4) {
                    let n = (q[2].p - q[0].p).cross(q[3].p - q[1].p);
                    assert!(n.z < 0.0 && q.iter().all(|v| v.p.z < 0.0 && v.p.y < neck && v.p.y > hip), "{c:?} {i}: {:?}", q[0].p);
                }
                assert!(l.limb.stamped().is_some() && l.limb.key() != Limb { mark: 0, ..l.limb }.key());
                l.limb.mend(5);
                assert!(l.limb.stamped().is_none());
            }
        }
    }

    /// An arm that lies there and does not know it yet closes its hand; what is nearest to the shoulder stays where it is. A leg draws up
    /// its foot. And whoever only looks at one sees it as it always lay.
    #[test]
    fn a_hand_that_closes_by_itself() {
        for c in Class::ALL {
            for s in [Seat::ArmL, Seat::ArmR, Seat::LegL, Seat::LegR] {
                for i in 0..book::models(c).len() as u8 {
                    let m = book::model(c, i);
                    if s.arm() && !m.arms || s.leg() && !m.gear.legs() {
                        continue;
                    }
                    let l = Lump::from(Limb::new(c, i, s, 40 + i as u32));
                    let q = loose(&l);
                    let v = clenched(&l, &q);
                    assert_eq!(v.len(), q.body.pos.len());
                    let far: Vec<(f32, f32)> = v.iter().zip(&q.body.pos).map(|(a, b)| (b[1], (a.0 - Vec3::from(*b)).length())).collect();
                    let most = far.iter().map(|f| f.1).fold(0.0, f32::max);
                    let still = far.iter().filter(|f| f.0 > q.hi.y - 0.05).map(|f| f.1).fold(0.0, f32::max);
                    assert!(v.iter().all(|a| a.0.is_finite() && (a.1.length() - 1.0).abs() < 0.01) && most > 0.015 && most < 0.60 * (q.hi - q.lo).length() && still < 0.012 + 0.2 * most, "{} {}: {most:.3} at the most, {still:.3} at the top", m.id, s.name());
                }
            }
        }
    }

    /// Every model of every class can be built, whole and in pieces, at every grade, in clothes and out of them.
    #[test]
    fn everybody_goes_together() {
        let mut r = Rng::new(21);
        for c in Class::ALL {
            for i in 0..book::models(c).len() as u8 {
                let mut d = Droid::new(c, i, &mut r);
                let cast = Cast::of(&founder(c, &mut r));
                let g = [5u8, 3, 2, 1][i as usize % 4];
                d.head.grade = g;
                for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
                    l.grade = g;
                }
                let f = Figure::of(&d, cast, 0.9);
                let mut o = Outfit::default();
                o.put(Garment::named("maiddress", 0x24262C, 0xEDE8DC, Pattern::Solid, 1));
                for (n, o) in [Outfit::default(), o].into_iter().enumerate() {
                    let m = build(&look(&f, o), &f);
                    let tris = m.body.idx.len() / 3;
                    assert!((200..26000).contains(&tris), "{} {n}: {tris} triangles", d.model().id);
                    assert!(!m.face.idx.is_empty(), "{} has no face", d.model().id);
                    for (p, w) in m.body.pos.iter().zip(&m.body.wgt) {
                        assert!(p.iter().all(|v| v.is_finite() && v.abs() < 5.5), "{}: {p:?}", d.model().id);
                        assert!((w.iter().sum::<f32>() - 1.0).abs() < 0.01);
                    }
                    for uv in &m.body.uv {
                        assert!(uv.iter().all(|v| (-0.001..=1.001).contains(v)), "{}: {uv:?}", d.model().id);
                    }
                    let low = m.body.pos.iter().map(|p| p[1]).fold(9.0f32, f32::min);
                    assert!(low > -0.12, "{}: {low} m under the ground", d.model().id);
                }
                for s in Seat::ALL {
                    if let Some(l) = d.limb(s) {
                        let q = loose(&Lump::from(*l));
                        assert!(q.body.idx.len() > 60 && (q.hi - q.lo).max_element() > 0.03 && (q.hi - q.lo).max_element() < 4.0, "{} {s:?}", d.model().id);
                    }
                }
            }
        }
    }

    /// Heads, torsos and limbs of any two makes go together, and it still stands on the ground it stands on.
    #[test]
    fn out_of_two_makes() {
        let mut r = Rng::new(22);
        for a in Class::ALL {
            for b in Class::ALL {
                let (mut x, mut y) = (Droid::new(a, r.below(book::models(a).len()) as u8, &mut r), Droid::new(b, r.below(book::models(b).len()) as u8, &mut r));
                for s in [Seat::ArmR, Seat::LegL] {
                    x.take(s);
                    if let Some(l) = y.take(s) {
                        let _ = x.fit(l, s);
                    }
                }
                let f = Figure::of(&x, Cast::plain(), 1.0);
                let m = build(&look(&f, Outfit::default()), &f);
                // (long arms on a low body hang through the floor as they are cut: it is the going about that holds them up, `Animator::props`)
                let arms: Vec<usize> = [-1.0f32, 1.0].into_iter().flat_map(|s| B::arm(s)[1..].iter().map(|b| b.i()).collect::<Vec<_>>()).collect();
                let held = |i: usize| (0..4).any(|j| m.body.wgt[i][j] > 0.2 && arms.contains(&(m.body.bone[i][j] as usize)));
                let (lo, hi) = m.body.pos.iter().enumerate().filter(|(i, _)| !held(*i)).map(|(_, p)| p[1]).fold((9.0f32, -9.0f32), |q, y| (q.0.min(y), q.1.max(y)));
                assert!(lo > -0.15 && hi > 0.12 && hi < 5.0, "{a:?} with parts of {b:?}: {lo} to {hi}");
                // and the head of one on the whole of the other
                let mut h = Droid::new(a, 0, &mut r);
                h.take(Seat::Torso);
                let alone = Figure::of(&h, Cast::plain(), 1.0).shape();
                assert!(alone.h < 24.0 && alone.chin < 3.0, "a head by itself is as high as a head: {}", alone.h);
                h.fit(Droid::new(b, 0, &mut r).take(Seat::Torso).unwrap(), Seat::Torso).unwrap();
                let f = Figure::of(&h, Cast::plain(), 1.0);
                assert!(!build(&look(&f, Outfit::default()), &f).face.idx.is_empty());
            }
        }
        let _ = code::governor(&founder(Class::Basic, &mut r));
    }

    /// Nothing can be sewn for a labour robot; and what is worn over one good arm and one iron one has one sleeve.
    #[test]
    fn clothes_go_where_they_can() {
        let mut r = Rng::new(23);
        let d = Droid::new(Class::Labor, 0, &mut r);
        let f = Figure::of(&d, Cast::plain(), 1.0);
        assert!([Slot::OuterTop, Slot::OuterBottom, Slot::FeetOuter, Slot::Hat, Slot::Hands].iter().all(|s| !goes_on(&f, *s)));
        let mut n = Droid::new(Class::Nandroid, 0, &mut r);
        let mut dress = Outfit::default();
        dress.put(Garment::named("shirt", 0x506070, 0xEDE8DC, Pattern::Solid, 1));
        let faces = |d: &Droid| { let f = Figure::of(d, Cast::plain(), 1.0); let (a, b) = (build(&look(&f, dress.clone()), &f).body.idx.len(), build(&look(&f, Outfit::default()), &f).body.idx.len()); a - b };
        let both = faces(&n);
        n.take(Seat::ArmR);
        let mut l = Droid::new(Class::Labor, 0, &mut r);
        n.fit(l.take(Seat::ArmR).unwrap(), Seat::ArmR).unwrap();
        assert!(faces(&n) < both - 200, "a sleeve on an arm it could never go on");
    }
}
