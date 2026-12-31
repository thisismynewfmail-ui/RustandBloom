//! Assembles a complete person: skin, face, hair, clothes, accessories.

use super::face::{FaceLook, FACE};
use super::folk::mien::Shadow;
use super::guise::Guise;
use super::hair::{self, Beard, HairStyle};
use super::mesh::*;
use super::paint::{self, Layer, Part, SkinLook, Sw, ATLAS};
use super::shape::*;
use super::drape::{self, Drape};
use super::skeleton::*;
use super::tone;
use super::wardrobe::*;
use crate::color::{Canvas, Rgb};
use crate::genome::Pheno;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::sync::Arc;

/// Everything needed to construct someone's visible body.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PersonLook {
    pub pheno: Pheno,
    pub cond: Condition,
    pub hair: HairStyle,
    pub outfit: Outfit,
    pub seed: u64,
    /// 0..1, from persona: how much make-up is worn
    pub makeup: f32,
    pub marks: Vec<Mark>,
    /// Bones that have been severed (everything below is gone).
    #[serde(skip)]
    pub severed: Vec<B>,
    /// An imported player skin, worn in place of shirt, trousers and shoes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guise: Option<Arc<Guise>>,
    /// An android: the parts it is made of. Then nothing above has anything to say about flesh.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub droid: Option<Arc<crate::droid::form::Figure>>,
}
impl PersonLook {
    /// What is worn on a slot and can be seen: a skin takes the place of ordinary clothes.
    pub(super) fn shown(&self, s: Slot) -> Option<&Garment> {
        let under = matches!(s, Slot::InnerTop | Slot::InnerBottom | Slot::OuterTop | Slot::OuterBottom | Slot::FeetInner | Slot::FeetOuter);
        self.outfit.get(s).filter(|_| !(under && self.guise.is_some()))
    }
}

/// A wound, scar, tattoo or stain at a place on the body.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub part: u8,
    /// column and row in the part's layout
    pub x: i16,
    pub y: i16,
    pub kind: MarkKind,
    pub size: f32,
    /// 0 fresh .. 1 fully healed
    pub heal: f32,
    pub seed: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MarkKind { Bullet, Slash, Bruise, Burn, Bite, Shock, Suture, Graft, Tattoo, Barcode, /** a raised stripe */ Welt, /** two burnt dots side by side */ Prongs, /** a round hole with charred edges */ Scorch, /** a scatter of small holes */ Pellets, /** where it came out again */ Exit, Frost, Acid, Bandage }

#[derive(Clone)]
pub struct PersonMesh {
    pub body: Surf,
    pub face: Surf,
    pub atlas: Canvas,
    pub look: FaceLook,
    pub rest: Rest,
    pub shape: Shape,
}

/// (Saved by its place in the list, with every scar: new ones go at the end.)
pub const PART_LIST: [Part; 12] = [
    Part::Torso, Part::Leg(1), Part::Leg(-1), Part::Arm(1), Part::Arm(-1), Part::Neck,
    Part::Foot(1), Part::Foot(-1), Part::Hand(1), Part::Hand(-1), Part::Head, Part::Skirt,
];

pub(super) fn side_of(p: i8) -> f32 {
    p as f32
}

pub(crate) struct Ctx<'a> {
    pub s: &'a Shape,
    pub rest: &'a Rest,
}

impl Ctx<'_> {
    pub(super) fn w_torso(&self, p: Vec3) -> W {
        let (pe, sp, ch) = (self.rest.at(B::Pelvis).y, self.rest.at(B::Spine).y, self.rest.at(B::Chest).y);
        let e = |t: f32| t * t * (3.0 - 2.0 * t);
        if p.y >= ch {
            W::one(B::Chest)
        } else if p.y >= sp {
            W::mix(B::Spine, B::Chest, e((p.y - sp) / (ch - sp)))
        } else {
            W::mix(B::Pelvis, B::Spine, e(((p.y - pe) / (sp - pe)).clamp(0.0, 1.0)))
        }
    }
    pub(super) fn w_leg(&self, side: f32, r: f32) -> W {
        let [t, s, f, _] = B::leg(side);
        if r < 14.8 {
            W::mix(t, s, ((r - 10.4) / 4.2).clamp(0.0, 1.0))
        } else {
            W::mix(s, f, ((r - 23.4) / 1.8).clamp(0.0, 1.0))
        }
    }
    pub(super) fn w_arm(&self, side: f32, r: f32) -> W {
        let [_, u, f, h, ..] = B::arm(side);
        if r < 12.0 {
            W::mix(u, f, ((r - 7.9) / 3.2).clamp(0.0, 1.0))
        } else {
            W::mix(f, h, ((r - 18.4) / 1.5).clamp(0.0, 1.0))
        }
    }

    /// A section of what is worn under a skirt, or of the body itself: a little slimmer where the
    /// skirt hides it.
    fn under(&self, mut q: Sec) -> Sec {
        if let Some(d) = &self.s.drape {
            let k = d.hides(self.s, q.y);
            q.hw *= 1.0 - 0.05 * k;
            q.hf *= 1.0 - 0.08 * k;
            q.hb *= 1.0 - 0.08 * k;
        }
        q
    }

    /// A leg under a skirt. Its upper end sits inside the hips, and turns out of them sideways
    /// when somebody squats.
    fn under_leg(&self, side: f32, r: f32) -> Sec {
        let mut q = self.under(self.s.leg(side, r));
        if self.s.drape.is_some() {
            let t = ((4.2 - r) / 3.0).clamp(0.0, 1.0);
            let k = 1.0 - 0.35 * t * t * (3.0 - 2.0 * t);
            (q.hw, q.hf, q.hb) = (q.hw * k, q.hf * k, q.hb * k);
        }
        q
    }

    /// Torso section as clothed: loose cloth hangs from the widest point above it.
    fn torso_cloth(&self, r: f32, ease: f32) -> Sec {
        let mut q = self.s.torso(r);
        if ease > 0.0 && r > 5.0 {
            let mut m = q;
            let mut k = 5.0;
            while k < r {
                let a = self.s.torso(k);
                let fall = 1.0 - 0.035 * (r - k);
                m.hw = m.hw.max(a.hw * fall);
                m.hf = m.hf.max(a.hf * fall);
                m.hb = m.hb.max(a.hb * fall);
                k += 0.5;
            }
            q.hw += (m.hw - q.hw) * ease;
            q.hf += (m.hf - q.hf) * ease;
            q.hb += (m.hb - q.hb) * ease;
        }
        q
    }

    /// Foot, ankle (row 0) to sole (row 4).
    fn foot(&self, side: f32, r: f32) -> Sec {
        self.s.foot(side, r)
    }
    fn w_foot(&self, side: f32, p: Vec3) -> W {
        let [_, _, f, t] = B::leg(side);
        let z = self.rest.at(t).z;
        W::mix(f, t, ((z - p.z) / (1.2 * self.s.leg_at(side).s) + 0.5).clamp(0.0, 1.0))
    }
}

/// Thickness of each worn layer over the skin.
fn thickness(d: &Def, s: f32) -> f32 {
    let base = match d.slot {
        Slot::Jacket => 0.95,
        Slot::OuterTop => 0.40,
        Slot::OuterBottom => 0.26,
        Slot::FeetOuter => 0.44,
        Slot::Hands => 0.24,
        _ => 0.15,
    };
    let bulk = match d.fabric {
        Fabric::Fur => 0.55,
        Fabric::Plate => 0.45,
        Fabric::Knit | Fabric::Wool => 0.12,
        Fabric::Stretch => -0.14,
        _ => 0.0,
    };
    (base + bulk + d.cut.ease * 0.28) * s
}

pub fn build(p: &PersonLook) -> PersonMesh {
    if let Some(f) = &p.droid {
        return crate::droid::form::build(p, f);
    }
    return super::folk::build(p);
    #[allow(unreachable_code)]
    let mut s = Shape::new(&p.pheno, &p.cond);
    s.drape = Drape::of(|x| p.shown(x), &s);
    let rest = Rest::new(&s);
    let cx = Ctx { s: &s, rest: &rest };
    let k = s.s;
    let mut b = Builder::default();
    let mut f = Builder::default();
    let gone = |x: B| p.severed.iter().any(|c| descends(x, *c));

    // --- skin --------------------------------------------------------------
    let skin = Layer::Skin;
    let zero = |_: f32| 0.0;
    b.loft(&rows(0.0, 20.0, 1.0), &|r| cx.under(s.torso(r)), &zero, &|_, v| cx.w_torso(v), skin.uv(paint::TORSO), None);
    b.cap(&s.torso(0.0), 0.0, true, W::one(B::Chest), Sw::Main.uv(skin), Vec2::splat(6.0));
    b.cap(&cx.under(s.torso(20.0)), 0.0, false, W::one(B::Pelvis), Sw::Second.uv(skin), Vec2::splat(6.0));
    b.loft(&rows(0.0, 4.0, 1.0), &|r| s.neck(r), &zero, &|r, _| W::mix(B::Neck, B::Chest, (r - 2.0) / 2.0), skin.uv(paint::NECK), None);
    for sd in [1i8, -1] {
        let side = side_of(sd);
        let [_, _, _, hand, fing, thumb] = B::arm(side);
        let [_, _, foot, _] = B::leg(side);
        if !gone(B::arm(side)[1]) {
            let end = if gone(B::arm(side)[2]) { 9.5 } else { 20.0 };
            b.loft(&rows(0.0, end, 1.0), &|r| s.arm(side, r), &zero, &|r, _| cx.w_arm(side, r), skin.uv(paint::unwrap(Part::Arm(sd))), None);
            b.cap(&s.arm(side, 0.0), 0.0, true, cx.w_arm(side, 0.0), Sw::MainLight.uv(skin), Vec2::splat(4.0));
            if end < 20.0 || gone(hand) {
                b.cap(&s.arm(side, end), 0.0, false, cx.w_arm(side, end), Sw::Red.uv(skin), Vec2::splat(4.0));
            }
        }
        if !gone(hand) {
            hand_mesh(&mut b, &cx, sd, [hand, fing, thumb], skin, 0.0);
        }
        if !gone(B::leg(side)[0]) {
            let end = if gone(B::leg(side)[1]) { 12.5 } else { 26.0 };
            b.loft(&rows(0.0, end, 1.0), &|r| cx.under_leg(side, r), &zero, &|r, _| cx.w_leg(side, r), skin.uv(paint::unwrap(Part::Leg(sd))), None);
            if end < 26.0 || gone(foot) {
                b.cap(&s.leg(side, end), 0.0, false, cx.w_leg(side, end), Sw::Red.uv(skin), Vec2::splat(5.0));
            }
        }
        if !gone(foot) {
            b.loft(&rows(0.0, 4.0, 1.0), &|r| cx.foot(side, r), &zero, &|_, v| cx.w_foot(side, v), skin.uv(paint::unwrap(Part::Foot(sd))), None);
        }
    }

    // --- head --------------------------------------------------------------
    let hw = |_: f32, _: Vec3| W::one(B::Head);
    let headrows = rows(0.0, 13.0, 1.0);
    b.loft(&headrows, &|r| s.head(r), &zero, &hw, skin.uv(paint::HEAD), Some(&|i, _| i > 1));
    let uvs = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
    b.cap(&s.head(0.0), 0.0, true, W::one(B::Head), uvs(paint::HEAD_TOP), Vec2::splat(13.0));
    b.cap(&s.head(13.0), 0.0, false, W::one(B::Head), uvs(paint::HEAD_BOT), Vec2::splat(13.0));
    // the front plane carries the live face texture
    for w in headrows.windows(2) {
        let (a, c) = (s.head(w[0]).ring(0.0), s.head(w[1]).ring(0.0));
        let m = |q: Vec3, u: f32, r: f32| V { p: q, uv: Vec2::new(u * FACE as f32, r / 13.0 * FACE as f32), w: W::one(B::Head), c: WHITE };
        for (i, u0, u1) in [(0usize, 0.0, 0.5), (1, 0.5, 1.0)] {
            f.quad(m(a[i], u0, w[0]), m(c[i], u0, w[1]), m(c[i + 1], u1, w[1]), m(a[i + 1], u1, w[0]));
        }
    }
    let hk = s.head_h / 13.0;
    use hair::Back as Bk;
    let ears = matches!(p.hair.back, Bk::Pixie | Bk::Short | Bk::Shaved | Bk::Bald | Bk::Topknot | Bk::Mohawk | Bk::Bun);
    for side in [1.0f32, -1.0].into_iter().filter(|_| ears) {
        let e = (1.0 + 0.12 * p.pheno.ear) * hk;
        b.slab(
            Vec3::new(side * (s.head_w * 0.5 + 0.35 * e), s.chin + 5.6 * hk, 0.6 * hk),
            Vec3::new(0.8 * e, 2.7 * e, 1.8 * e),
            Quat::from_rotation_y(side * 0.25),
            Vec2::splat(0.8),
            Sw::Main.uv(skin),
            WHITE,
            &|_| W::one(B::Head),
        );
    }

    // --- hair --------------------------------------------------------------
    let hat = p.outfit.get(Slot::Hat).map(|g| g.def().form);
    hair::build(&mut b, &s, &p.hair, p.pheno.curl, hat);

    // --- clothes -----------------------------------------------------------
    for (slot, layer) in [
        (Slot::OuterBottom, Layer::Bottom),
        (Slot::OuterTop, Layer::Top),
        (Slot::FeetOuter, Layer::Over),
        (Slot::Hands, Layer::Over),
        (Slot::Jacket, Layer::Over),
    ] {
        if let Some(g) = p.shown(slot) {
            wear(&mut b, &cx, g, layer, &gone, &p.outfit);
        }
    }
    if let Some(g) = &p.guise {
        second_skin(&mut b, &cx, g, &gone);
    }
    for slot in [Slot::Waist, Slot::Neck, Slot::Back] {
        if let Some(g) = p.outfit.get(slot) {
            extra(&mut b, &cx, g.def().cut.extra, Layer::Skin, 0.9 * k, true, &gone);
        }
    }
    if let Some(g) = p.outfit.get(Slot::Hat) {
        hat_mesh(&mut b, &s, g);
    }
    if let Some(g) = p.outfit.get(Slot::Face) {
        face_wear(&mut b, &s, g);
    }

    let atlas = atlas(p, &s);
    let tex = Vec2::splat(ATLAS as f32);
    let scale = 1.0 / PX;
    PersonMesh {
        body: b.finish(38.0, scale, tex),
        face: f.finish(38.0, scale, Vec2::splat(FACE as f32)),
        atlas,
        look: face_look(p),
        rest,
        shape: s,
    }
}

pub fn descends(mut x: B, anc: B) -> bool {
    loop {
        if x == anc {
            return true;
        }
        let p = PARENT[x.i()];
        if p == x {
            return false;
        }
        x = p;
    }
}

fn hand_mesh(b: &mut Builder, cx: &Ctx, sd: i8, [hand, fing, thumb]: [B; 3], l: Layer, t: f32) {
    let s = cx.s;
    let side = side_of(sd);
    let w = s.arm(side, 20.0);
    let u = paint::unwrap(Part::Hand(sd));
    let (ox, oy) = l.at();
    let uv = |x: f32, y: f32| Vec2::new(ox as f32 + u.x + x, oy as f32 + u.y + y);
    let (wx, wz) = ((w.hw * 1.90 + t * 2.0).max(1.2), w.hf * 1.96 + t * 2.0);
    let q = s.arm_at(side);
    let (len, wrist, k) = (q.hand_len, q.wrist, q.s);
    let x = side * q.x;
    // The palm continues the arm's box; the fingers taper it off.
    b.slab(Vec3::new(x, wrist - len * 0.22, 0.0), Vec3::new(wx, len * 0.52, wz), Quat::IDENTITY, Vec2::new(0.94, 0.98), uv(4.3, 0.0), WHITE, &|_| W::one(hand));
    b.slab(
        Vec3::new(x, wrist - len * 0.68, 0.0),
        Vec3::new(wx * 0.95, len * 0.46, wz * 0.97),
        Quat::IDENTITY,
        Vec2::new(0.90, 0.95),
        uv(4.3, 3.0),
        WHITE,
        &|v| W::mix(hand, fing, ((wrist - len * 0.42 - v.y) / (0.12 * len)).clamp(0.0, 1.0)),
    );
    b.slab(
        Vec3::new(x - side * 0.25 * k, wrist - len * 0.34, -wz * 0.5 - 0.12 * k),
        Vec3::new(wx * 0.40, len * 0.42, 0.55 * k + t),
        Quat::from_rotation_x(-0.32),
        Vec2::splat(0.85),
        uv(4.3, 2.0),
        WHITE,
        &|_| W::one(thumb),
    );
}

/// The outer layer of a player skin: jacket, sleeves and trouser legs, standing a little
/// off the body. Where nothing is drawn there is nothing there.
fn second_skin(b: &mut Builder, cx: &Ctx, g: &Guise, gone: &dyn Fn(B) -> bool) {
    let s = cx.s;
    let t = 0.42 * s.s;
    if g.covers(Part::Torso) {
        let l = Guise::layer(Part::Torso);
        b.loft(&rows(0.0, 20.0, 1.0), &|r| cx.torso_cloth(r, 0.3).lifted(r, t), &|_| t, &|_, v| cx.w_torso(v), l.uv(paint::TORSO), None);
    }
    for sd in [1i8, -1] {
        let side = side_of(sd);
        let [_, ua, fa, hand, fing, thumb] = B::arm(side);
        if !gone(ua) && g.covers(Part::Arm(sd)) {
            let end = if gone(fa) { 9.0 } else { 20.0 };
            b.loft(&rows(0.0, end, 1.0), &|r| s.arm(side, r).lifted(r, t * 0.8), &|_| t * 0.8, &|r, _| cx.w_arm(side, r), Guise::layer(Part::Arm(sd)).uv(paint::unwrap(Part::Arm(sd))), None);
        }
        if !gone(hand) && g.covers(Part::Hand(sd)) {
            hand_mesh(b, cx, sd, [hand, fing, thumb], Guise::layer(Part::Hand(sd)), t * 0.6);
        }
        let [th, sh, foot, _] = B::leg(side);
        if !gone(th) && g.covers(Part::Leg(sd)) {
            let end = if gone(sh) { 12.0 } else { 26.0 };
            b.loft(&rows(0.0, end, 1.0), &|r| s.leg(side, r), &|_| t * 0.8, &|r, _| cx.w_leg(side, r), Guise::layer(Part::Leg(sd)).uv(paint::unwrap(Part::Leg(sd))), None);
        }
        if !gone(foot) && g.covers(Part::Foot(sd)) {
            b.loft(&rows(0.0, 4.0, 1.0), &|r| cx.foot(side, r), &|_| t * 0.8, &|_, v| cx.w_foot(side, v), Guise::layer(Part::Foot(sd)).uv(paint::unwrap(Part::Foot(sd))), None);
        }
    }
}

pub(crate) fn wear(b: &mut Builder, cx: &Ctx, g: &Garment, l: Layer, gone: &dyn Fn(B) -> bool, o: &Outfit) {
    let s = cx.s;
    let k = s.s;
    let d = g.def();
    let q = d.cut;
    let mut t = thickness(d, k);
    if d.slot == Slot::OuterTop && o.get(Slot::OuterBottom).is_some_and(|x| x.def().cut.front == Front::Bib) {
        t *= 0.55; // tucked under overalls
    }
    let bib = q.front == Front::Bib && d.slot == Slot::OuterBottom;
    if bib {
        t = 0.62 * k;
    }
    match d.slot {
        Slot::OuterTop | Slot::Jacket | Slot::OuterBottom => {
            let hem = q.hem.max(q.top + 1.0);
            if q.top >= 0.0 {
                let ease = q.ease;
                let sec = |r: f32| if d.slot == Slot::OuterBottom { cx.under(cx.torso_cloth(r, 0.0)) } else { cx.torso_cloth(r, ease) }.lifted(r, t);
                let top = q.top.floor();
                let flare = move |r: f32| t + if d.slot != Slot::OuterBottom { ease * 0.5 * k * ((r - 9.0) / 5.0).clamp(0.0, 1.0) } else { 0.0 };
                let lo = if bib { 0.0 } else { top };
                b.loft(&rows(lo, hem, 1.0), &sec, &flare, &|_, v| cx.w_torso(v), l.uv(paint::TORSO), None);
                if q.top < 1.0 && q.neck != Neckline::Strap && !bib {
                    b.cap(&sec(0.0), t, true, W::one(B::Chest), Sw::MainLight.uv(l), Vec2::splat(6.5));
                }
                if q.hem >= 20.0 {
                    // (a hair below what is underneath: whoever lies with their knees up is seen from there)
                    let mut end = sec(20.0);
                    end.y -= 0.10 * k;
                    b.cap(&end, t, false, W::one(B::Pelvis), Sw::MainDark.uv(l), Vec2::splat(6.5));
                }
            }
            if matches!(q.neck, Neckline::Turtle | Neckline::High) && q.top >= 0.0 && q.extra != Extra::Cape && !q.extra.uniform() {
                b.loft(&rows(0.0, 4.0, 1.0), &|r| s.neck(r), &|r| t * 0.75 + r * 0.10 * k, &|r, _| W::mix(B::Neck, B::Chest, (r - 1.0) / 2.0), l.uv(paint::NECK), None);
            }
            if matches!(q.neck, Neckline::Collar | Neckline::Cowl | Neckline::Wrap) {
                collar(b, cx, l, q.neck, t);
            }
            for sd in [1i8, -1] {
                let side = side_of(sd);
                if q.sleeve > 0.0 && !gone(B::arm(side)[1]) {
                    let end = if gone(B::arm(side)[2]) { q.sleeve.min(9.5) } else { q.sleeve };
                    let wide = matches!(d.id, "kimono" | "haori" | "winterhaori" | "robe") as i32 as f32;
                    let th = move |r: f32| t * 0.72 + q.ease * 0.16 * k + wide * 1.6 * k * ((r - 7.0) / 9.0).clamp(0.0, 1.0);
                    b.loft(&rows(0.0, end.ceil(), 1.0), &|r| s.arm(side, r).lifted(r, th(0.0)), &th, &|r, _| cx.w_arm(side, r), l.uv(paint::unwrap(Part::Arm(sd))), None);
                    b.cap(&s.arm(side, 0.0).lifted(0.0, th(0.0)), th(0.0), true, cx.w_arm(side, 0.0), Sw::MainLight.uv(l), Vec2::splat(4.0));
                }
                if q.legs > 0.0 && !gone(B::leg(side)[0]) {
                    let boot = o.get(Slot::FeetOuter).map(|x| x.def()).filter(|x| matches!(x.form, Form::Boot | Form::TallBoot | Form::Sabaton));
                    let tuck = match boot {
                        Some(x) if q.ease < 0.65 => q.legs.min(x.cut.legs + 1.2),
                        _ => q.legs,
                    };
                    let end = if gone(B::leg(side)[1]) { tuck.min(12.5) } else { tuck };
                    // cloth gathers a little at the knee and again at the ankle
                    let th = move |r: f32| {
                        let ga = (1.0 - ((r - 13.0) / 1.2).abs()).max(0.0) * 0.16 + (1.0 - ((r - 23.0) / 2.0).abs()).max(0.0) * 0.18;
                        t + (q.ease * (0.35 + 0.45 * (r / 25.0)) + ga * (q.ease * 2.0).min(1.0)) * k + q.flare * 1.4 * k * ((r - 13.0) / 12.0).clamp(0.0, 1.0)
                    };
                    b.loft(&rows(0.0, end.ceil(), 1.0), &|r| cx.under_leg(side, r), &th, &|r, _| cx.w_leg(side, r), l.uv(paint::unwrap(Part::Leg(sd))), None);
                }
            }
            if q.skirt > 0.0 {
                skirt(b, cx, Drape { from: q.hem.min(14.0), len: q.skirt, flare: q.flare, bell: q.extra.uniform(), ..Drape::default() }, t + 0.05 * k, l);
            }
            if q.extra.uniform() {
                super::gown::fittings(b, cx, l, t, gone, q.extra);
            }
            extra(b, cx, q.extra, l, t, d.slot != Slot::OuterBottom || !matches!(q.extra, Extra::Belt) || o.get(Slot::OuterTop).is_none_or(|x| x.def().cut.hem < 12.5), gone);
        }
        Slot::FeetOuter if d.form == Form::Court => super::gown::court(b, cx, l, t, gone),
        Slot::FeetOuter => shoes(b, cx, g, l, t, gone),
        Slot::Hands => {
            for sd in [1i8, -1] {
                let side = side_of(sd);
                let [_, _, _, hand, fing, thumb] = B::arm(side);
                if gone(hand) {
                    continue;
                }
                b.loft(&rows(q.sleeve, 20.0, 1.0), &|r| s.arm(side, r), &|_| t, &|r, _| cx.w_arm(side, r), l.uv(paint::unwrap(Part::Arm(sd))), None);
                hand_mesh(b, cx, sd, [hand, fing, thumb], l, t);
            }
        }
        _ => {}
    }
}

fn collar(b: &mut Builder, cx: &Ctx, l: Layer, n: Neckline, t: f32) {
    let s = cx.s;
    let k = s.s;
    let y = s.shoulder + 0.25 * k;
    let z = -s.torso(0.5).hf - t;
    let sw = Sw::MainLight.uv(l);
    let w = |_: Vec3| W::one(B::Chest);
    for side in [1.0f32, -1.0] {
        match n {
            Neckline::Cowl => {
                // two broad pale wings that sit up off the shoulders
                b.slab(Vec3::new(side * 2.95 * k, y - 0.55 * k, z * 0.80), Vec3::new(3.5, 0.75, 2.9) * k, Quat::from_euler(glam::EulerRot::ZYX, side * -0.46, side * 0.42, -0.52), Vec2::new(0.9, 0.9), sw, WHITE, &w);
                b.slab(Vec3::new(side * 3.0 * k, y + 0.05 * k, 0.7 * k), Vec3::new(1.7, 0.7, 3.6) * k, Quat::from_rotation_z(side * -0.30), Vec2::ONE, sw, [232; 4], &w);
            }
            Neckline::Collar => {
                b.slab(Vec3::new(side * 1.75 * k, y - 0.5 * k, z * 0.96), Vec3::new(2.3, 1.25, 0.5) * k, Quat::from_euler(glam::EulerRot::ZYX, side * -0.55, side * 0.25, -0.35), Vec2::new(0.62, 1.0), sw, WHITE, &w);
                b.slab(Vec3::new(side * 2.45 * k, y + 0.05 * k, 0.4 * k), Vec3::new(0.55, 1.0, 3.4) * k, Quat::from_rotation_z(side * 0.2), Vec2::ONE, sw, [236; 4], &w);
            }
            _ => {
                b.cut(Vec3::new(side * 2.2 * k, y - 0.3 * k, 0.1 * k), Vec3::new(0.7, 1.1, 4.4) * k, Quat::from_rotation_z(side * 0.28), Vec2::ONE, Sw::Second.uv(l), WHITE, &w);
            }
        }
    }
    b.slab(Vec3::new(0.0, y + 0.05 * k, s.neck_r + 0.75 * k), Vec3::new(4.6, 1.05, 0.55) * k, Quat::from_rotation_x(-0.15), Vec2::ONE, sw, [226; 4], &w);
}

/// A hanging shell of cloth from the hips, carried by the net that hangs there.
fn skirt(b: &mut Builder, cx: &Ctx, cut: Drape, t: f32, l: Layer) {
    let s = cx.s;
    let len = cut.len;
    let net = s.drape.unwrap_or(cut);
    let uv = l.uv(paint::SKIRT);
    const N: usize = 24;
    // (the picture on it runs the other way about)
    let round = |i: usize| (N - i) as f32 / N as f32;
    let weight = |i: usize, p: Vec3| -> W {
        let (seam, mut v) = net.carry(s, round(i), p.y);
        if seam > 0.0 {
            // the first of it goes with the waistband
            v[0] = (B::Pelvis, seam);
            v[1].1 = 0.0;
        }
        W::four(v)
    };
    let rs = rows(0.0, len.ceil(), if cut.bell { 1.0 } else { 1.5 });
    let rings: Vec<(Vec<Vec3>, f32)> = rs.iter().map(|r| { let q = cut.ring(s, *r, t); ((0..N).map(|i| Drape::at(&q, round(i))).collect(), *r) }).collect();
    for w in rings.windows(2) {
        let ((p, r0), (q, r1)) = (&w[0], &w[1]);
        for i in 0..N {
            let j = (i + 1) % N;
            let (u0, u1) = (i as f32 / N as f32 * 64.0, (i + 1) as f32 / N as f32 * 64.0);
            // (a bell is made of gores, and every other one of them has its back to the light)
            let g = if cut.bell { [255u8, 244, 251, 239][i % 4] } else { 255 };
            let m = |v: Vec3, u: f32, r: f32, c: usize| V { p: v, uv: Vec2::new(uv.x + u.clamp(0.1, 63.9), uv.y + r), w: weight(c, v), c: [g, g, g, 255] };
            b.quad(m(p[i], u0, *r0, i), m(q[i], u0, *r1, i), m(q[j], u1, *r1, j), m(p[j], u1, *r0, j));
        }
    }
    if cut.bell {
        // the edge of the gown itself, that one sees between the apron and the lace, or between two hems
        let at = |r: f32| -> Vec<Vec3> { let q = cut.ring(s, r, t + 0.07 * s.s); (0..N).map(|i| Drape::at(&q, round(i))).collect() };
        let (p, q) = (at(len.ceil() - 3.14), at(len.ceil() - 2.90));
        let sw = Sw::Main.uv(l) + Vec2::splat(3.0);
        for i in 0..N {
            let j = (i + 1) % N;
            let m = |v: Vec3, c: usize| V { p: v, uv: sw, w: weight(c, v), c: [226, 226, 226, 255] };
            b.quad(m(p[i], i), m(q[i], i), m(q[j], j), m(p[j], j));
        }
    }
}

/// A piece lying on what hangs from the hips, and carried by it: an apron, a shirt tail, the end
/// of a sash. `mid` is how far from the middle it is and `half` half its width; `y` its upper
/// edge, `h` how long it is; `t` how far out it lies.
#[allow(clippy::too_many_arguments)]
fn patch(b: &mut Builder, cx: &Ctx, net: &Drape, back: bool, mid: f32, half: f32, y: f32, h: f32, t: f32, sw: Vec2, shade: u8) {
    let s = cx.s;
    let from = s.torso(net.from).y;
    let (r0, r1) = (((from - y) / drape::row(s)).max(0.0), ((from - y + h) / drape::row(s)).min(net.len * 0.96));
    let n = (half / (1.1 * s.s)).ceil().clamp(1.0, 5.0) as i32;
    let rs = rows(r0, r1.max(r0 + 0.5), 1.5);
    let c = [shade, shade, shade, 255];
    let at = |i: i32, r: f32| {
        let q = net.ring(s, r, t);
        let f = Drape::round(&q, mid + half * i as f32 / n as f32, back);
        let p = Drape::at(&q, f.rem_euclid(1.0));
        let (seam, mut v) = net.carry(s, f, p.y);
        if seam > 0.0 {
            v[0] = (B::Pelvis, seam);
            v[1].1 = 0.0;
        }
        let u = Vec2::new((i + n) as f32 / (2 * n) as f32, (r - r0) / (r1 - r0).max(0.1));
        V { p, uv: sw + u * 5.0, w: W::four(v), c }
    };
    for w in rs.windows(2) {
        for i in -n..n {
            let (l, r) = if back { (i, i + 1) } else { (i + 1, i) };
            b.quad(at(l, w[0]), at(l, w[1]), at(r, w[1]), at(r, w[0]));
        }
    }
}

/// A strip lying on the front (or back) of the torso, following its curve.
#[allow(clippy::too_many_arguments)]
fn strip(b: &mut Builder, cx: &Ctx, r0: f32, r1: f32, x: f32, half: f32, t: f32, sw: Vec2, back: bool, c: u8) {
    let k = cx.s.s;
    for w in rows(r0, r1, 1.5).windows(2) {
        let p = |r: f32, dx: f32| {
            let q = cx.s.torso(r);
            let z = if back { q.hb + t } else { -q.hf - t };
            Vec3::new((x + dx) * k, q.y, z)
        };
        let m = |v: Vec3, u: f32, r: f32| V { p: v, uv: sw + Vec2::new(u, (r * 0.9) % 6.5), w: cx.w_torso(v), c: [c, c, c, 255] };
        let (l, r) = if back { (-half, half) } else { (half, -half) };
        let (a, d) = (p(w[0], l), p(w[0], r));
        let (e, f) = (p(w[1], l), p(w[1], r));
        b.quad(m(a, 0.0, w[0]), m(e, 0.0, w[1]), m(f, (half * 2.0).min(6.5), w[1]), m(d, (half * 2.0).min(6.5), w[0]));
    }
}

pub(super) fn band(b: &mut Builder, cx: &Ctx, r0: f32, r1: f32, t: f32, sw: Vec2) {
    let u = Unwrap { x: sw.x, y: sw.y - r0, front: 1.75, side: 1.6 };
    b.loft(&[r0, (r0 + r1) * 0.5, r1], &|r| cx.s.torso(r), &|_| t, &|_, v| cx.w_torso(v), u, None);
    // top lip so the band reads as an object with thickness
    let (a, o) = (cx.s.torso(r0).ring(t), cx.s.torso(r0).ring(0.0));
    for i in 0..12 {
        let j = (i + 1) % 12;
        let m = |p: Vec3| V { p, uv: sw + Vec2::splat(1.0), w: cx.w_torso(p), c: [220, 220, 220, 255] };
        b.quad(m(o[i]), m(a[i]), m(a[j]), m(o[j]));
    }
}

pub(crate) fn extra(b: &mut Builder, cx: &Ctx, e: Extra, l: Layer, t: f32, show: bool, gone: &dyn Fn(B) -> bool) {
    let s = cx.s;
    let k = s.s;
    if !show {
        return;
    }
    let hipz = |r: f32| -s.torso(r).hf - t;
    let flap = |bone: B| move |_: Vec3| W::one(bone);
    match e {
        Extra::None => {}
        Extra::Sash => {
            // the reference's black sash: wide wrap, side knot, two ragged tails,
            // and the shirt's hem showing under it front and back
            band(b, cx, 10.9, 13.3, t + 0.46 * k, Sw::Second.uv(l));
            let y = s.torso(12.3).y;
            let x = -s.torso(12.3).hw * 0.66;
            let z = hipz(12.3) - 0.75 * k;
            let sw = Sw::Second.uv(l);
            b.slab(Vec3::new(x, y - 0.1 * k, z), Vec3::new(1.9, 1.8, 1.1) * k, Quat::from_rotation_z(0.35), Vec2::ONE, sw, WHITE, &flap(B::Pelvis));
            b.slab(Vec3::new(x - 1.5 * k, y + 0.5 * k, z + 0.1), Vec3::new(2.1, 1.15, 0.6) * k, Quat::from_rotation_z(0.62), Vec2::ONE, sw, [214; 4], &flap(B::Pelvis));
            if let Some(net) = &s.drape {
                // over a skirt it lies on the skirt
                for (dx, len, half) in [(-0.85f32, 5.6f32, 0.65f32), (0.75, 4.7, 0.6)] {
                    patch(b, cx, net, false, x + dx * k, half * k, y - 0.5 * k, len * k, t + 0.75 * k, sw, 236);
                }
                let (w, h) = (s.torso(13.0).hw * 0.75, 3.9 * k);
                patch(b, cx, net, false, 0.5 * k, w, s.torso(12.9).y, h, t + 0.35 * k, Sw::Main.uv(l), 206);
                patch(b, cx, net, true, 0.0, w, s.torso(12.9).y, h, t + 0.35 * k, Sw::Main.uv(l), 206);
                return;
            }
            let sway = |v: Vec3| W::mix(B::Sash1, B::Sash2, ((y - 2.6 * k - v.y) / (1.6 * k)).clamp(0.0, 1.0));
            for (dx, len, a) in [(-0.85f32, 5.6f32, 0.20f32), (0.75, 4.7, -0.10)] {
                b.slab(Vec3::new(x + dx * k, y - (0.5 + len * 0.25) * k, z - 0.05), Vec3::new(1.25, len * 0.5, 0.4) * k, Quat::from_rotation_z(-a), Vec2::ONE, sw, WHITE, &sway);
                b.slab(Vec3::new(x + (dx - a * 1.9) * k, y - (0.5 + len * 0.73) * k, z - 0.08), Vec3::new(1.35, len * 0.52, 0.36) * k, Quat::from_rotation_z(-a * 1.3), Vec2::new(0.8, 1.0), sw, [226; 4], &sway);
            }
            for (bone, dir) in [(B::FlapF, -1.0f32), (B::FlapB, 1.0)] {
                let q = s.torso(14.2);
                let zz = if dir < 0.0 { -q.hf } else { q.hb } + dir * (t + 0.25 * k);
                let (w, h) = (s.torso(13.0).hw * 1.5, 3.9 * k);
                b.cut(Vec3::new(if dir < 0.0 { 0.5 * k } else { 0.0 }, s.torso(12.9).y - h * 0.5, zz), Vec3::new(w, h, 0.32 * k), Quat::from_rotation_x(dir * -0.12), Vec2::new(1.08, 1.0), Sw::Main.uv(l), [206, 206, 206, 255], &flap(bone));
            }
        }
        Extra::Belt => {
            band(b, cx, 11.6, 13.0, t + 0.38 * k, Sw::Leather.uv(l));
            let y = s.torso(12.3).y;
            b.cut(Vec3::new(0.0, y, hipz(12.3) - 0.55 * k), Vec3::new(1.9, 1.6, 0.5) * k, Quat::IDENTITY, Vec2::ONE, Sw::Metal.uv(l), WHITE, &flap(B::Pelvis));
            b.cut(Vec3::new(0.0, y, hipz(12.3) - 0.72 * k), Vec3::new(0.9, 0.7, 0.4) * k, Quat::IDENTITY, Vec2::ONE, Sw::LeatherDark.uv(l), WHITE, &flap(B::Pelvis));
        }
        Extra::Obi => {
            band(b, cx, 8.4, 12.6, t + 0.5 * k, Sw::Second.uv(l));
            band(b, cx, 10.2, 10.9, t + 0.72 * k, Sw::MainLight.uv(l));
            let y = s.torso(10.2).y;
            let z = s.torso(10.0).hb + t + 1.3 * k;
            for (dx, w, h, a) in [(0.0f32, 4.6f32, 3.4f32, 0.0f32), (-2.9, 3.0, 2.8, 0.4), (2.9, 3.0, 2.8, -0.4)] {
                b.cut(Vec3::new(dx * k, y, z), Vec3::new(w, h, 1.2) * k, Quat::from_rotation_z(a), Vec2::ONE, Sw::Second.uv(l), if dx == 0.0 { WHITE } else { [222; 4] }, &|v| cx.w_torso(v));
            }
        }
        Extra::Tail => {}
        Extra::Hood => {
            let y = s.shoulder;
            let w = |_: Vec3| W::one(B::Chest);
            b.cut(Vec3::new(0.0, y - 0.3 * k, s.torso(1.0).hb + t + 0.6 * k), Vec3::new(8.0, 3.6, 2.6) * k, Quat::from_rotation_x(0.25), Vec2::new(0.7, 0.8), Sw::Main.uv(l), WHITE, &w);
            for side in [1.0f32, -1.0] {
                b.cut(Vec3::new(side * 3.1 * k, y + 0.35 * k, 0.6 * k), Vec3::new(1.7, 1.6, 5.2) * k, Quat::from_rotation_z(side * -0.3), Vec2::ONE, Sw::Main.uv(l), [236; 4], &w);
                b.cut(Vec3::new(side * 0.9 * k, s.torso(4.0).y, hipz(4.0) - 0.2 * k), Vec3::new(0.32, 4.4, 0.32) * k, Quat::IDENTITY, Vec2::ONE, Sw::White.uv(l), WHITE, &w);
            }
        }
        Extra::Pads => {
            for side in [1.0f32, -1.0] {
                // (where there is no arm they lie on the shoulder still, and go with that)
                let u = if gone(B::arm(side)[1]) { B::Chest } else { B::arm(side)[1] };
                let c = Vec3::new(side * (s.arm_at(side).x + 0.5 * k), s.shoulder - 0.4 * k, 0.0);
                b.cut(c, Vec3::new(5.0, 2.6, 5.6) * k, Quat::from_rotation_z(side * -0.22), Vec2::new(1.12, 1.08), Sw::Metal.uv(l), WHITE, &|_| W::one(u));
                b.cut(c + Vec3::new(side * 0.3, -1.9, 0.0) * k, Vec3::new(4.6, 1.7, 5.2) * k, Quat::from_rotation_z(side * -0.12), Vec2::new(1.08, 1.05), Sw::Main.uv(l), [226; 4], &|_| W::one(u));
            }
        }
        Extra::Bow => {
            let c = Vec3::new(0.0, s.torso(2.0).y, hipz(2.0) - 0.4 * k);
            let w = |_: Vec3| W::one(B::Chest);
            let sw = Sw::Second.uv(l);
            b.slab(c, Vec3::new(1.0, 1.1, 0.8) * k, Quat::IDENTITY, Vec2::ONE, sw, WHITE, &w);
            for side in [1.0f32, -1.0] {
                b.slab(c + Vec3::new(side * 1.45, 0.2, 0.1) * k, Vec3::new(2.0, 1.5, 0.5) * k, Quat::from_rotation_z(side * 0.25), Vec2::ONE, sw, [234; 4], &w);
                b.slab(c + Vec3::new(side * 0.6, -1.7, 0.1) * k, Vec3::new(0.9, 2.6, 0.35) * k, Quat::from_rotation_z(side * 0.18), Vec2::ONE, sw, [214; 4], &w);
            }
        }
        Extra::Tie => {
            strip(b, cx, 1.4, 10.4, 0.0, 0.85, t + 0.30 * k, Sw::Second.uv(l), false, 255);
            b.cut(Vec3::new(0.0, s.torso(1.1).y, hipz(1.1) - 0.35 * k), Vec3::new(1.4, 1.1, 0.7) * k, Quat::IDENTITY, Vec2::new(0.75, 1.0), Sw::SecondDark.uv(l), WHITE, &|_| W::one(B::Chest));
        }
        Extra::Scarf => {
            let u = Unwrap { x: Sw::Second.uv(l).x, y: Sw::Second.uv(l).y, front: 1.75, side: 1.6 };
            b.loft(&[1.2, 2.4, 3.8], &|r| s.neck(r), &|r| (1.25 + 0.28 * r) * k, &|_, _| W::mix(B::Neck, B::Chest, 0.6), u, None);
            strip(b, cx, 0.6, 8.0, 1.9, 1.15, t + 0.55 * k, Sw::Second.uv(l), false, 238);
        }
        Extra::Cape => cape(b, cx, l, t),
        Extra::Apron => {
            strip(b, cx, 4.0, 13.8, 0.0, 4.3, t + 0.30 * k, Sw::White.uv(l), false, 255);
            for side in [1.0f32, -1.0] {
                strip(b, cx, 0.2, 4.2, side * 3.4, 0.5, t + 0.32 * k, Sw::White.uv(l), false, 236);
            }
            band(b, cx, 11.0, 11.9, t + 0.34 * k, Sw::White.uv(l));
            let q = s.torso(14.0);
            let h = 9.5 * k;
            if let Some(net) = &s.drape {
                let long = net.len * drape::row(s) * 0.86;
                patch(b, cx, net, false, 0.0, 5.0 * k, q.y + 0.2 * k, h.min(long), t + 0.42 * k, Sw::White.uv(l), 255);
                return;
            }
            b.cut(Vec3::new(0.0, q.y - h * 0.5, -q.hf - t - 0.75 * k), Vec3::new(10.2 * k, h, 0.3 * k), Quat::from_rotation_x(0.10), Vec2::new(1.12, 1.0), Sw::White.uv(l), WHITE, &flap(B::FlapF));
        }
        Extra::Pack => {
            let z = s.torso(5.0).hb + t + 2.6 * k;
            let w = |_: Vec3| W::one(B::Chest);
            let y = s.torso(6.0).y;
            b.cut(Vec3::new(0.0, y, z), Vec3::new(9.4, 11.0, 4.8) * k, Quat::IDENTITY, Vec2::new(1.04, 1.06), Sw::Leather.uv(l), WHITE, &w);
            b.cut(Vec3::new(0.0, y + 4.6 * k, z + 0.5 * k), Vec3::new(9.8, 2.8, 5.4) * k, Quat::from_rotation_x(-0.08), Vec2::ONE, Sw::LeatherDark.uv(l), WHITE, &w);
            b.cut(Vec3::new(0.0, y - 2.6 * k, z + 2.7 * k), Vec3::new(6.4, 4.4, 1.6) * k, Quat::IDENTITY, Vec2::ONE, Sw::LeatherDark.uv(l), WHITE, &w);
            b.cut(Vec3::new(0.0, y + 7.0 * k, z), Vec3::new(10.6, 2.6, 2.6) * k, Quat::IDENTITY, Vec2::ONE, Sw::Rope.uv(l), WHITE, &w);
            for side in [1.0f32, -1.0] {
                strip(b, cx, 0.2, 8.0, side * 3.5, 0.6, t + 0.4 * k, Sw::LeatherDark.uv(l), false, 255);
            }
        }
        Extra::Quiver => {
            let c = Vec3::new(1.6 * k, s.torso(4.0).y, s.torso(4.0).hb + t + 1.6 * k);
            let rot = Quat::from_rotation_z(-0.42);
            let w = |_: Vec3| W::one(B::Chest);
            b.cut(c, Vec3::new(3.0, 13.0, 2.8) * k, rot, Vec2::splat(0.85), Sw::Leather.uv(l), WHITE, &w);
            for (dx, dz) in [(-0.7f32, -0.5f32), (0.5, 0.4), (0.0, -0.1)] {
                b.cut(c + rot * Vec3::new(dx, 8.0, dz) * k, Vec3::new(0.7, 3.4, 0.7) * k, rot, Vec2::ONE, Sw::White.uv(l), WHITE, &w);
            }
        }
        Extra::Suspenders | Extra::Pinafore | Extra::Reading | Extra::Ward => {}
        Extra::Pendant => {
            for side in [1.0f32, -1.0] {
                strip(b, cx, 0.2, 3.0, side * 1.4, 0.18, t + 0.25 * k, Sw::MetalLight.uv(l), false, 255);
            }
            b.cut(Vec3::new(0.0, s.torso(3.2).y, hipz(3.2) - 0.35 * k), Vec3::new(1.2, 1.2, 0.5) * k, Quat::from_rotation_z(0.785), Vec2::ONE, Sw::Second.uv(l), WHITE, &|_| W::one(B::Chest));
        }
        Extra::Cables => {
            // light-pipes stitched along the limbs
            for side in [1.0f32, -1.0] {
                let [th, sh, ..] = B::leg(side);
                let (q, g) = (s.leg(side, 7.0), s.leg_at(side));
                if gone(th) {
                    continue;
                }
                b.cut(Vec3::new(q.cx + side * (q.hw + t + 0.35 * k), (g.hip + g.knee) * 0.5, 0.0), Vec3::new(0.35, (g.hip - g.knee) / k * 0.7, 0.5) * k, Quat::IDENTITY, Vec2::ONE, Sw::Glow.uv(l), WHITE, &|_| W::one(th));
                if gone(sh) {
                    continue;
                }
                let q = s.leg(side, 18.0);
                b.cut(Vec3::new(q.cx + side * (q.hw + t + 0.45 * k), g.sole + (g.knee - g.sole + g.ankle) * 0.55, 0.2 * k), Vec3::new(0.35, (g.knee - g.sole - g.ankle) / k * 0.5, 0.5) * k, Quat::IDENTITY, Vec2::ONE, Sw::Glow.uv(l), WHITE, &|_| W::one(sh));
            }
        }
        Extra::Tag => {
            // the ear-tag of someone who belongs to the Husbandry
            let y = s.torso(3.6).y;
            b.cut(Vec3::new(2.4 * k, y, hipz(3.6) - 0.3 * k), Vec3::new(2.6, 1.9, 0.35) * k, Quat::from_rotation_z(0.08), Vec2::ONE, Sw::White.uv(l), WHITE, &|_| W::one(B::Chest));
            b.cut(Vec3::new(2.4 * k, y + 0.75 * k, hipz(3.6) - 0.45 * k), Vec3::new(0.5, 0.5, 0.4) * k, Quat::IDENTITY, Vec2::ONE, Sw::Metal.uv(l), WHITE, &|_| W::one(B::Chest));
        }
    }
}

fn cape(b: &mut Builder, cx: &Ctx, l: Layer, t: f32) {
    let s = cx.s;
    let k = s.s;
    const N: usize = 14;
    let net = s.drape.unwrap_or_default();
    let anchor = s.torso(net.from).y;
    let y0 = s.shoulder + 0.4 * k;
    let y1 = s.knee - 4.0 * k;
    let pt = |i: usize, v: f32| -> Vec3 {
        // from the left collarbone, round the back, to the right
        let a = -2.35 + 4.7 * i as f32 / N as f32;
        let e = (v * 5.0).min(1.0);
        let hw = 2.9 * k + (s.shoulder_x + 1.4 * k - 2.9 * k) * e + v * 2.6 * k + t;
        let hd = 2.8 * k + (s.torso(17.0).hb + 0.6 * k - 2.8 * k) * e.max(v) + v * 2.0 * k + t;
        let (x, z) = (-a.sin(), a.cos());
        let y = y0 + (y1 - y0) * v - if e < 1.0 { (1.0 - e) * -0.3 * k } else { 0.0 };
        Vec3::new(x.signum() * x.abs().powf(0.7) * hw, y, z.signum() * z.abs().powf(0.75) * hd)
    };
    let weight = |i: usize, y: f32| -> W {
        // it hangs from the shoulders; below the hips it is part of what hangs there
        let up = ((anchor + 3.0 * k - y) / (3.0 * k)).clamp(0.0, 1.0);
        if up < 1.0 {
            return W::mix(B::Chest, B::Pelvis, up);
        }
        let a = -2.35 + 4.7 * i as f32 / N as f32; // 0 is straight back
        W::four(net.carry(s, 0.5 - a / std::f32::consts::TAU, y).1)
    };
    let sw = Sw::Main.uv(l);
    let vs = [0.0f32, 0.05, 0.12, 0.22, 0.36, 0.5, 0.64, 0.78, 0.9, 1.0];
    for w in vs.windows(2) {
        for i in 0..N {
            let shade = if i % 2 == 0 { 255 } else { 226 };
            let m = |p: Vec3, c: usize, u: f32, r: f32| V { p, uv: sw + Vec2::new(u, r), w: weight(c, p.y), c: [shade, shade, shade, 255] };
            b.quad(m(pt(i, w[0]), i, 0.0, 0.0), m(pt(i, w[1]), i, 0.0, 5.0), m(pt(i + 1, w[1]), i + 1, 5.0, 5.0), m(pt(i + 1, w[0]), i + 1, 5.0, 0.0));
        }
    }
    b.cut(Vec3::new(0.0, s.torso(1.0).y, -s.torso(1.0).hf - t - 0.4 * k), Vec3::new(4.4, 0.8, 0.5) * k, Quat::IDENTITY, Vec2::ONE, Sw::MetalLight.uv(l), WHITE, &|_| W::one(B::Chest));
}

fn shoes(b: &mut Builder, cx: &Ctx, g: &Garment, l: Layer, t: f32, gone: &dyn Fn(B) -> bool) {
    let s = cx.s;
    let k = s.s;
    let d = g.def();
    for sd in [1i8, -1] {
        let side = side_of(sd);
        let [_, _, foot, _] = B::leg(side);
        if gone(foot) {
            continue;
        }
        let shaft = matches!(d.form, Form::Boot | Form::TallBoot | Form::Sabaton);
        let low = d.cut.legs.floor();
        if low < 25.0 {
            let lip = if shaft { 0.16 } else { 0.0 } * k;
            b.loft(&rows(low, 26.0, 1.0), &|r| s.leg(side, r), &|r| t + lip * (1.0 - (r - low) * 0.5).clamp(0.0, 1.0) + if shaft { 0.12 * k } else { 0.0 }, &|r, _| cx.w_leg(side, r), l.uv(paint::unwrap(Part::Leg(sd))), None);
        }
        let f = cx.foot(side, 4.0);
        let g = s.leg_at(side);
        let sole_w = |v: Vec3| cx.w_foot(side, v);
        if d.form == Form::Sandal {
            for z in [-g.foot_len * 0.38, -g.foot_len * 0.05] {
                b.cut(Vec3::new(f.cx, g.sole + g.ankle * 0.55, z), Vec3::new(g.foot_w + 0.7 * k, 1.3 * k, 1.0 * k), Quat::IDENTITY, Vec2::ONE, Sw::Leather.uv(l), WHITE, &sole_w);
            }
        } else {
            b.loft(&rows(0.0, 4.0, 1.0), &|r| cx.foot(side, r), &|_| t, &|_, v| cx.w_foot(side, v), l.uv(paint::unwrap(Part::Foot(sd))), None);
        }
        // sole, split at the toe joint so it can bend
        let sole = |z0: f32, z1: f32, w: f32, h: f32, y: f32, b: &mut Builder| {
            b.cut(Vec3::new(f.cx, g.sole + y, (z0 + z1) * 0.5), Vec3::new(w, h, (z1 - z0).abs()), Quat::IDENTITY, Vec2::ONE, if d.form == Form::Clog { Sw::Leather } else { Sw::Sole }.uv(l), WHITE, &sole_w);
        };
        let (toe, heel) = (-g.foot_len * 0.64 - t - 0.2 * k, g.foot_len * 0.31 + t + 0.15 * k);
        let mid = cx.rest.at(B::leg(side)[3]).z;
        let w = g.foot_w + 2.0 * t + 0.35 * k;
        sole(toe, mid, w, 0.6 * k, 0.12 * k, b);
        sole(mid, heel, w, 0.6 * k, 0.12 * k, b);
        match d.form {
            Form::Heel => sole(heel - 1.7 * k, heel, w * 0.55, 1.2 * k, 0.45 * k, b),
            Form::Clog => {
                sole(mid + 0.2 * k, mid + 1.2 * k, w, 1.2 * k, -0.1 * k, b);
                sole(heel - 2.0 * k, heel - 1.0 * k, w, 1.2 * k, -0.1 * k, b);
            }
            Form::Sneaker => {
                b.cut(Vec3::new(f.cx, g.sole + g.ankle * 0.55, mid - 1.0 * k), Vec3::new(g.foot_w * 0.55, 1.0 * k, 2.4 * k), Quat::from_rotation_x(0.45), Vec2::ONE, Sw::White.uv(l), WHITE, &sole_w);
            }
            _ => {}
        }
    }
}

pub(crate) fn hat_mesh(b: &mut Builder, s: &Shape, g: &Garment) {
    let k = s.head_h / 13.0;
    let d = g.def();
    let w = |_: Vec3| W::one(B::Head);
    // (most heads are as wide and as deep as they are high. Whoever has another sort of head has their hats made for it)
    let fit = |x: f32| { let q = x / s.head_h; if (0.94..1.07).contains(&q) { 1.0 } else { q.clamp(0.72, 1.7) } };
    let (wide, deep) = (fit(s.head_w), fit(s.head_d));
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * wide * k, s.chin + y * k, (z * deep - 0.35) * k);
    let sz = |x: f32, y: f32, z: f32| Vec3::new(x * wide, y, z * deep) * k;
    let (a, a_d, a_l, sec, met) = (Sw::Main.hat(), Sw::MainDark.hat(), Sw::MainLight.hat(), Sw::Second.hat(), Sw::Metal.hat());
    let id = Quat::IDENTITY;
    // a shell hugging the skull down to `r`
    let shell = |b: &mut Builder, r: f32, t: f32, sw: Vec2, keep: Option<&dyn Fn(usize, f32) -> bool>| {
        let u = Unwrap { x: sw.x, y: sw.y, front: 1.75, side: 1.6 };
        let sec = |q: f32| s.head(q).lifted(q, t * k);
        for (i, w0) in rows(0.0, r, 1.5).windows(2).enumerate() {
            let u = Unwrap { y: u.y + (i % 3) as f32 * 2.0 - w0[0], ..u };
            b.loft(w0, &sec, &|_| t * k, &|_, _| W::one(B::Head), u, keep);
        }
        b.cap(&s.head(0.0).lifted(0.0, t * k), t * k, true, W::one(B::Head), sw, Vec2::splat(6.5));
    };
    match d.form {
        Form::Cap => {
            shell(b, 3.4, 1.0, a, None);
            b.tiled(at(0.0, 10.2, -9.4), sz(10.5, 0.7, 5.6), Quat::from_rotation_x(0.16), Vec2::ONE, sec, WHITE, &w);
        }
        Form::Beanie => {
            shell(b, 4.4, 1.15, a, None);
            shell(b, 0.8, 1.5, a_l, None);
            b.tiled(at(0.0, 15.6, 0.0), sz(3.0, 2.8, 3.0), Quat::from_rotation_y(0.6), Vec2::ONE, sec, WHITE, &w);
        }
        Form::WideBrim | Form::Straw | Form::Fedora => {
            let (bw, h) = if d.form == Form::Fedora { (18.5, 4.8) } else { (24.0, 4.2) };
            b.tiled(at(0.0, 13.0 + h * 0.5 - 1.0, 0.0), sz(13.6, h, 13.6), id, Vec2::splat(1.06), a, WHITE, &w);
            b.tiled(at(0.0, 12.4, 0.0), sz(14.3, 1.3, 14.3), id, Vec2::ONE, sec, WHITE, &w);
            b.tiled(at(0.0, 11.6, 0.0), sz(bw, 0.8, bw), id, Vec2::ONE, a_l, WHITE, &w);
            b.tiled(at(0.0, 11.6, 0.0), sz(bw, 0.8, bw), Quat::from_rotation_y(0.785), Vec2::ONE, a, [238; 4], &w);
        }
        Form::TopHat => {
            b.tiled(at(0.0, 16.6, 0.0), sz(13.6, 9.0, 13.6), id, Vec2::splat(0.95), a, WHITE, &w);
            b.tiled(at(0.0, 13.0, 0.0), sz(14.2, 1.8, 14.2), id, Vec2::ONE, sec, WHITE, &w);
            b.tiled(at(0.0, 11.9, 0.0), sz(17.6, 0.8, 17.6), id, Vec2::ONE, a_d, WHITE, &w);
        }
        Form::Helmet => {
            shell(b, 3.6, 1.1, met, None);
            b.tiled(at(0.0, 9.7, 0.0), sz(19.0, 0.8, 19.0), id, Vec2::ONE, met, [226; 4], &w);
            b.cut(at(0.0, 13.9, 0.0), sz(1.2, 1.2, 14.0), id, Vec2::ONE, Sw::MetalLight.hat(), WHITE, &w);
        }
        Form::Hard => {
            shell(b, 3.8, 1.2, a, None);
            b.tiled(at(0.0, 9.4, -7.9), sz(14.0, 0.8, 4.0), Quat::from_rotation_x(0.1), Vec2::ONE, a_d, WHITE, &w);
            b.cut(at(0.0, 12.0, -8.3), sz(3.4, 3.2, 1.8), id, Vec2::ONE, Sw::Black.hat(), WHITE, &w);
            b.cut(at(0.0, 12.0, -9.3), sz(2.4, 2.2, 0.4), id, Vec2::ONE, Sw::Glow.hat(), WHITE, &w);
        }
        Form::Kabuto => {
            shell(b, 3.8, 1.2, a, None);
            for q in [1.0f32, -1.0] {
                b.tiled(at(8.2 * q, 7.6, 1.4), sz(1.0, 6.0, 9.0), Quat::from_rotation_z(0.38 * q), Vec2::new(1.0, 1.15), a_d, WHITE, &w);
                b.cut(at(3.0 * q, 16.2, -7.6), sz(1.3, 6.4, 0.8), Quat::from_rotation_z(-0.5 * q), Vec2::ONE, Sw::MetalLight.hat(), WHITE, &w);
            }
            b.tiled(at(0.0, 7.0, 8.4), sz(13.0, 7.0, 1.0), Quat::from_rotation_x(-0.35), Vec2::ONE, a_d, WHITE, &w);
        }
        Form::Beret => {
            // a band round the head, and the rest of it pulled over to one side
            b.tiled(at(0.0, 12.9, 0.0), sz(15.2, 1.5, 15.2), Quat::from_rotation_z(-0.07), Vec2::ONE, a_d, WHITE, &w);
            b.tiled(at(1.3, 14.5, 0.3), sz(17.4, 2.4, 16.6), Quat::from_rotation_z(-0.13), Vec2::splat(0.84), a, WHITE, &w);
            b.tiled(at(1.7, 16.0, 0.3), sz(1.0, 1.2, 1.0), id, Vec2::ONE, a_d, WHITE, &w);
        }
        Form::Bonnet | Form::Coif | Form::HoodUp => {
            let keep = |i: usize, r: f32| i > 1 || r < 1.6;
            shell(b, 11.5, if d.form == Form::HoodUp { 2.3 } else { 1.9 }, a, Some(&keep));
        }
        Form::Crown => {
            for i in 0..12 {
                let t = i as f32 / 12.0 * std::f32::consts::TAU;
                let h = if i % 3 == 0 { 3.6 } else { 2.2 };
                b.cut(at(t.sin() * 7.0, 11.4 + h * 0.5, -t.cos() * 7.0), sz(3.9, h, 0.7), Quat::from_rotation_y(-t), Vec2::ONE, Sw::MetalLight.hat(), if i % 2 == 0 { WHITE } else { [230; 4] }, &w);
            }
            b.tiled(at(0.0, 13.2, -7.6), sz(1.4, 1.4, 0.7), Quat::from_rotation_z(0.785), Vec2::ONE, sec, WHITE, &w);
        }
        Form::Lobes => super::gown::lobes(b, s, a, a_d),
        Form::Folded => super::gown::folded(b, s, a, a_d),
        Form::Headset => {
            b.tiled(at(0.0, 14.2, 0.0), sz(15.6, 0.9, 2.0), id, Vec2::ONE, a, WHITE, &w);
            for q in [1.0f32, -1.0] {
                b.tiled(at(7.9 * q, 9.6, 0.0), sz(0.9, 9.4, 2.0), id, Vec2::ONE, a, WHITE, &w);
                b.tiled(at(8.2 * q, 5.8, 0.2), sz(2.0, 4.2, 4.2), id, Vec2::ONE, a_d, WHITE, &w);
                b.cut(at(9.3 * q, 5.8, 0.2), sz(0.4, 2.4, 2.4), id, Vec2::ONE, Sw::Glow.hat(), WHITE, &w);
            }
        }
        _ => {}
    }
}

pub(crate) fn face_wear(b: &mut Builder, s: &Shape, g: &Garment) {
    let k = s.head_h / 13.0;
    let l = Layer::Skin;
    let w = |_: Vec3| W::one(B::Head);
    let z = -s.head_d * 0.5 / k - 0.75;
    let at = |x: f32, y: f32, dz: f32| Vec3::new(x * k, s.chin + y * k, (z + dz) * k);
    let sz = |x: f32, y: f32, zz: f32| Vec3::new(x, y, zz) * k;
    let id = Quat::IDENTITY;
    // painted per item: the skin layer has neutral metal, leather, black and glass
    let tint = |c: Rgb| [c.0, c.1, c.2, 255];
    let white = Sw::White.uv(l);
    let c = tint(g.a);
    let temples = |b: &mut Builder, y: f32, c: [u8; 4]| {
        for q in [1.0f32, -1.0] {
            b.slab(Vec3::new(q * (s.head_w * 0.5 + 0.3 * k), s.chin + y * k, -2.6 * k), sz(0.4, 0.5, 8.6), id, Vec2::ONE, white, c, &w);
        }
    };
    let ring = |b: &mut Builder, x: f32, y: f32, ww: f32, h: f32, c: [u8; 4]| {
        for (dx, dy, a, d) in [(0.0, h * 0.5, ww + 0.45, 0.5), (0.0, -h * 0.5, ww + 0.45, 0.45), (ww * 0.5, 0.0, 0.45, h), (-ww * 0.5, 0.0, 0.45, h)] {
            b.slab(at(x + dx, y + dy, -0.15), sz(a, d, 0.45), id, Vec2::ONE, white, c, &w);
        }
    };
    let ey = 3.75;
    match g.def().form {
        Form::Glasses | Form::Round => {
            let h = if g.def().form == Form::Round { 3.6 } else { 3.1 };
            for q in [1.0f32, -1.0] {
                ring(b, 3.25 * q, ey, 3.9, h, c);
            }
            b.slab(at(0.0, ey + 0.6, -0.15), sz(2.4, 0.4, 0.4), id, Vec2::ONE, white, c, &w);
            temples(b, ey + 0.6, c);
        }
        Form::Shades => {
            for q in [1.0f32, -1.0] {
                b.cut(at(3.25 * q, ey, -0.2), sz(4.4, 3.0, 0.5), Quat::from_rotation_z(0.05 * q), Vec2::new(0.88, 1.0), Sw::Black.uv(l), WHITE, &w);
            }
            b.slab(at(0.0, ey + 0.9, -0.2), sz(3.0, 0.6, 0.5), id, Vec2::ONE, white, c, &w);
            temples(b, ey + 0.8, c);
        }
        Form::Goggles => {
            for q in [1.0f32, -1.0] {
                b.cut(at(3.2 * q, 9.3, -0.7), sz(4.6, 3.8, 1.6), id, Vec2::ONE, Sw::Metal.uv(l), WHITE, &w);
                b.cut(at(3.2 * q, 9.3, -1.6), sz(3.4, 2.7, 0.3), id, Vec2::ONE, Sw::Glass.uv(l), WHITE, &w);
            }
            for (x, zz, sx, szz) in [(0.0f32, 7.0f32, 14.4f32, 0.5f32), (7.0, 0.0, 0.5, 14.0), (-7.0, 0.0, 0.5, 14.0)] {
                b.slab(Vec3::new(x * k, s.chin + 9.3 * k, (zz - 0.35) * k), sz(sx, 1.4, szz), id, Vec2::ONE, white, c, &w);
            }
        }
        Form::Monocle => {
            ring(b, -3.25, ey, 3.7, 3.5, tint(Rgb::hex(0xD8B863)));
            b.slab(at(-5.4, ey - 3.6, 0.0), sz(0.25, 4.6, 0.25), Quat::from_rotation_z(-0.12), Vec2::ONE, white, tint(Rgb::hex(0xD8B863)), &w);
        }
        Form::Patch => {
            b.cut(at(3.2, ey, -0.1), sz(4.6, 3.9, 0.6), id, Vec2::new(0.8, 1.0), Sw::Black.uv(l), WHITE, &w);
            b.cut(at(0.0, ey + 2.6, 0.05), sz(13.2, 0.6, 0.4), Quat::from_rotation_z(-0.16), Vec2::ONE, Sw::Black.uv(l), WHITE, &w);
        }
        Form::Mask | Form::Bandana => {
            b.slab(at(0.0, 0.9, -0.1), sz(12.6, 3.0, 0.7), id, Vec2::new(0.92, 1.0), white, c, &w);
            for q in [1.0f32, -1.0] {
                b.slab(Vec3::new(q * (s.head_w * 0.5 + 0.2 * k), s.chin + 1.4 * k, -2.8 * k), sz(0.5, 1.8, 7.4), id, Vec2::ONE, white, c, &w);
            }
            if g.def().form == Form::Bandana {
                b.slab(at(0.0, -1.2, 0.3), sz(8.0, 2.6, 0.5), id, Vec2::new(0.4, 1.0), white, c, &w);
            }
        }
        Form::Respirator => {
            b.cut(at(0.0, 1.0, -0.7), sz(6.6, 3.2, 2.0), id, Vec2::new(0.8, 0.9), Sw::Black.uv(l), WHITE, &w);
            for q in [1.0f32, -1.0] {
                b.cut(at(4.0 * q, 0.6, -1.1), sz(2.9, 2.9, 1.8), Quat::from_rotation_z(0.785), Vec2::ONE, Sw::Metal.uv(l), WHITE, &w);
            }
        }
        Form::Visor => {
            b.cut(at(0.0, ey + 0.2, -0.55), sz(14.2, 3.6, 1.5), id, Vec2::ONE, Sw::Black.uv(l), WHITE, &w);
            b.cut(at(0.0, ey + 0.2, -1.4), sz(12.4, 1.0, 0.3), id, Vec2::ONE, Sw::Glow.uv(Layer::Skin), tint(g.b), &w);
        }
        _ => {}
    }
}

/// Paint the four layers.
fn atlas(p: &PersonLook, s: &Shape) -> Canvas {
    let mut c = Canvas::new(ATLAS, ATLAS);
    let tone_ = tone::skin(p.pheno.skin);
    let base = [0x6F7785, 0x8C8274, 0x5E6B66, 0x7A6E7E][(p.seed % 4) as usize];
    // (what has healed belongs to the skin, and lies under whatever is worn next to it)
    let old: Vec<Mark> = p.marks.iter().filter(|m| m.heal >= 1.0).copied().collect();
    paint::skin(&mut c, &SkinLook { marks: &old, skin: tone_, shape: s, muscle: p.cond.muscle, freckle: p.pheno.freckle, age: p.cond.age, seed: p.seed, base: Rgb::hex(base) });
    for slot in [Slot::InnerBottom, Slot::InnerTop, Slot::FeetInner] {
        if let Some(g) = p.shown(slot) {
            paint::garment(&mut c, Layer::Skin, g);
        }
    }
    if let Some(g) = &p.guise {
        g.paint(&mut c);
    }
    for (slot, l) in [(Slot::OuterBottom, Layer::Bottom), (Slot::OuterTop, Layer::Top)] {
        if let Some(g) = p.shown(slot) {
            paint::garment(&mut c, l, g);
        }
    }
    // three slots share the outermost layer; they never overlap in the layout
    for slot in [Slot::FeetOuter, Slot::Hands, Slot::Jacket] {
        if let Some(g) = p.shown(slot) {
            paint::garment(&mut c, Layer::Over, g);
        }
    }
    if let Some(g) = p.outfit.get(Slot::Hat) {
        paint::hat(&mut c, g);
    }
    let hc = tone::hair(&p.pheno, p.cond.age);
    paint::hair(&mut c, hc, p.hair.dye, p.pheno.curl, p.hair.seed);
    for m in p.marks.iter().filter(|m| m.heal < 1.0) {
        mark(&mut c, m);
    }
    c
}

/// What there is to see of a wound or a scar: on the skin, and as long as it is fresh through whatever is worn over it.
/// (The hole it made in what they had on then is that garment's own: `tear`.)
pub(super) fn mark(c: &mut Canvas, m: &Mark) {
    stamp(&mut Brush::on(c, Layer::Skin, m), m);
    let runs = matches!(m.kind, MarkKind::Bullet | MarkKind::Slash | MarkKind::Pellets | MarkKind::Exit | MarkKind::Bite);
    if !runs || m.heal > 0.28 {
        return;
    }
    let r = m.size.max(0.5);
    for l in [Layer::Top, Layer::Bottom, Layer::Over] {
        let b = &mut Brush::on(c, l, m);
        round(m, r * 1.7 + 1.0, |dx, dy, d, n| {
            if d < r * (0.7 + 0.9 * n) || dy > 0 && dx.abs() <= 1 && d < r * 1.7 && n < 0.6 {
                b.soak(m.x as i32 + dx, m.y as i32 + dy, Rgb::hex(0x5E0F14), 0.62 * (1.0 - m.heal * 3.0).max(0.2));
            }
        });
    }
}

/// The same wound in what was worn over it, for good: a hole, its edges and what ran out of it. `m.heal` is how far that
/// has been washed out.
pub fn tear(c: &mut Canvas, l: Layer, m: &Mark) {
    if l != Layer::Skin {
        stamp(&mut Brush::on(c, l, m), m);
    }
}

fn stamp(b: &mut Brush, m: &Mark) {
    let (fresh, r) = (1.0 - m.heal, m.size.max(0.5));
    match m.kind {
        MarkKind::Welt => welt(b, m, r, fresh),
        MarkKind::Prongs => prongs(b, m, r, fresh),
        MarkKind::Scorch => scorch(b, m, r, fresh),
        MarkKind::Pellets => pellets(b, m, r, fresh),
        MarkKind::Exit => exit(b, m, r, fresh),
        MarkKind::Frost => frost(b, m, r, fresh),
        MarkKind::Acid => acid(b, m, r, fresh),
        MarkKind::Bandage => bandage(b, m, r, fresh),
        _ => old(b, m, r, fresh),
    }
}

/// One wound on one layer: paints round the part and never off the end of it, and only where there is something to
/// paint.
struct Brush<'a> {
    c: &'a mut Canvas,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    cloth: bool,
    /// how many squares of the painting go to one of the body's, each way: the face is painted finer than the rest
    fine: i32,
}
impl<'a> Brush<'a> {
    fn on(c: &'a mut Canvas, l: Layer, m: &Mark) -> Brush<'a> {
        let part = PART_LIST[m.part as usize % PART_LIST.len()];
        let (u, (ox, oy)) = (paint::unwrap(part), l.at());
        Brush { c, x0: ox + u.x as i32, y0: oy + u.y as i32, w: u.width() as i32, h: paint::rows_of(part), cloth: l != Layer::Skin, fine: 1 }
    }
    fn at(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if y < 0 || y >= self.h {
            return None;
        }
        let x = x.rem_euclid(self.w);
        if self.fine > 1 && x >= paint::HEAD.front as i32 {
            return None;
        }
        let (px, py) = (self.x0 + x * self.fine, self.y0 + y * self.fine);
        (self.c.get(px, py)[3] > 0).then_some((px, py))
    }
    fn soak(&mut self, x: i32, y: i32, col: Rgb, a: f32) {
        if let Some((x, y)) = self.at(x, y) {
            for i in 0..self.fine * self.fine {
                self.c.over(x + i % self.fine, y + i / self.fine, col, a);
            }
        }
    }
    /// Through cloth. Skin has no holes in it, only what is painted there.
    fn hole(&mut self, x: i32, y: i32) {
        if let Some((x, y)) = self.at(x, y).filter(|_| self.cloth) {
            self.c.put(x, y, [0; 4]);
        }
    }
}

/// A wound on the front of the head, where the living face is painted and not the skin of the body.
pub fn on_face(c: &mut Canvas, m: &Mark) {
    let fine = super::face::FACE / paint::HEAD.front as i32;
    stamp(&mut Brush { c, x0: 0, y0: 0, w: paint::HEAD.width() as i32, h: paint::rows_of(Part::Head), cloth: false, fine }, m);
}

/// A lash: right round whatever it struck, and down it as it goes.
fn welt(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    let long = (4.0 + r * 7.0) as i32;
    let tilt = 0.22 + 0.30 * hash01(m.seed as u64, &[3, 5]);
    let tilt = if m.seed & 4 == 0 { tilt } else { -tilt };
    for k in -long..=long {
        let t = k as f32 / long as f32;
        let e = 1.0 - t * t;
        let bow = (k as f32 * 0.35 + (m.seed % 7) as f32).sin() * 0.6;
        let (x, y) = (m.x as i32 + k, m.y as i32 + (k as f32 * tilt + bow).round() as i32);
        let n = hash01(m.seed as u64, &[k as i64]);
        if b.cloth {
            // a hard one cuts what is worn; any leaves a line of dust
            if r > 2.0 && e > 0.35 && n < 0.75 {
                b.hole(x, y);
            }
            b.soak(x, y - 1, Rgb::hex(0x3A2A24), 0.25 * e * fresh);
            b.soak(x, y + 1, Rgb::hex(0x3A2A24), 0.35 * e * fresh);
        } else {
            let raw = if r > 1.6 && n < 0.55 { Rgb::hex(0x7A1018) } else { Rgb::hex(0xC2424A) };
            b.soak(x, y, raw.mix(Rgb::hex(0xF0D2C6), m.heal), if e > 0.2 { 0.95 } else { 0.55 });
            b.soak(x, y - 1, Rgb::hex(0xF0A79C).mix(Rgb::hex(0xEBCFC2), m.heal), 0.75 * e * (1.0 - 0.6 * m.heal));
            b.soak(x, y + 1, Rgb::hex(0xA23A44).mix(Rgb::hex(0xC88A7C), m.heal), 0.65 * e * (1.0 - 0.35 * m.heal));
        }
    }
}

/// Two poles, and the fern the current draws under the skin from each. The fern is gone in a
/// day or two; the two spots stay.
fn prongs(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    const GAP: i32 = 4;
    let h = |p: &[i64]| hash01(m.seed as u64, p);
    for q in [-1i32, 1] {
        let (px, py) = (m.x as i32 + q * GAP / 2, m.y as i32);
        let fade = 1.0 - m.heal * 1.6;
        if !b.cloth && fade > 0.0 {
            for i in 0..2 + (r > 1.9) as i64 {
                // stems leave a pole on its own side, up and down
                let mut a = if q > 0 { 0.0 } else { std::f32::consts::PI } + [-0.95, 0.8, -0.1, 1.7][i as usize] * q as f32 + (h(&[q as i64, i, 1]) - 0.5) * 0.7;
                let long = (3.0 + r * (2.2 + 1.6 * h(&[q as i64, i, 2]))) as i64;
                let (mut x, mut y) = (px as f32 + 0.5, py as f32 + 0.5);
                for s in 1..=long {
                    a += (h(&[q as i64, i, s, 3]) - 0.5) * 0.55;
                    (x, y) = (x + a.cos(), y + a.sin() * 0.85);
                    let f = 1.0 - s as f32 / (long + 1) as f32;
                    b.soak(x.floor() as i32, y.floor() as i32, Rgb::hex(0xB8323E), (0.22 + 0.46 * f) * fade);
                    if s % 2 == 0 {
                        // and a twig to one side and then the other
                        let e = a + if (s / 2 + i) % 2 == 0 { -0.95 } else { 0.95 };
                        for g in 1..2 + ((long - s) as f32 * 0.45) as i32 {
                            let (tx, ty) = (x + e.cos() * g as f32, y + e.sin() * 0.85 * g as f32);
                            b.soak(tx.floor() as i32, ty.floor() as i32, Rgb::hex(0xD0605E), (0.14 + 0.30 * f) * (1.0 - 0.18 * g as f32).max(0.0) * fade);
                        }
                    }
                }
            }
        }
        for (dx, dy) in (-2i32..=2).flat_map(|y| (-2i32..=2).map(move |x| (x, y))) {
            let (x, y) = (px + dx, py + dy);
            match (b.cloth, dx * dx + dy * dy) {
                (_, 6..) => {}
                (true, 0) => b.hole(x, y),
                (true, 1) => b.soak(x, y, Rgb::hex(0x2A1C14), 0.85 * fresh),
                (true, 2) => b.soak(x, y, Rgb::hex(0x5A4028), 0.35 * fresh),
                (true, _) => {}
                // two craters on the day; two pale round spots with a rim for the rest of their life
                (_, 0) => b.soak(x, y, Rgb::hex(0xE9DFD2).mix(Rgb::hex(0xFFF6EE), m.heal), 1.0),
                (_, 1) => b.soak(x, y, Rgb::hex(0x6A1E1A).mix(Rgb::hex(0xFAE9DE), m.heal), 0.95),
                (_, 2) => b.soak(x, y, Rgb::hex(0x8A3A34).mix(Rgb::hex(0xF3DDD0), m.heal), 0.25 + 0.55 * m.heal),
                (_, d) => b.soak(x, y, Rgb::hex(0xA8685C), if d == 4 { 0.36 } else { 0.24 } * m.heal),
            }
        }
    }
}

/// Burnt through: a hole in the cloth with a black edge and a brown one round that, and what
/// the fire found underneath.
fn scorch(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    round(m, r * 2.2, |dx, dy, d, n| {
        let (x, y) = (m.x as i32 + dx, m.y as i32 + dy);
        if b.cloth {
            if d < r * (0.45 + 0.45 * n) {
                b.hole(x, y);
            } else if d < r * (1.0 + 0.4 * n) {
                b.soak(x, y, Rgb::hex(0x17110E), 0.92);
            } else if d < r * (1.45 + 0.6 * n) {
                b.soak(x, y, Rgb::hex(0x5A3A20), 0.6);
            } else if dy < 0 && (dx.abs() as f32) < r * 0.9 && n < 0.5 {
                b.soak(x, y, Rgb::hex(0x2A2320), 0.35); // soot goes up
            }
        } else if d < r * (0.5 + 0.35 * n) {
            let raw = if n < 0.35 { Rgb::hex(0x3A1512) } else { Rgb::hex(0xA83A30) };
            b.soak(x, y, raw.mix(Rgb::hex(0xD9A596), m.heal), 0.95);
        } else if d < r * (1.05 + 0.5 * n) {
            let raw = if n < 0.7 { Rgb::hex(0xD8705E) } else { Rgb::hex(0xF0D9B8) }; // blisters
            b.soak(x, y, raw.mix(Rgb::hex(0xE2B8A8), m.heal), 0.8 * (1.0 - 0.35 * m.heal));
        } else if d < r * 1.9 {
            b.soak(x, y, Rgb::hex(0xE08A7A), 0.35 * fresh);
        }
    });
}

/// A charge of shot, a little spread: many small holes.
fn pellets(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    let h = |p: &[i64]| hash01(m.seed as u64, p);
    for i in 0..5 + (r * 2.0) as i64 {
        let (a, q) = (h(&[i, 1]) * std::f32::consts::TAU, r * 2.1 * h(&[i, 2]).sqrt());
        let (x, y) = (m.x as i32 + (q * a.cos()).round() as i32, m.y as i32 + (q * a.sin() * 0.9).round() as i32);
        b.hole(x, y);
        if !b.cloth {
            b.soak(x, y, Rgb::hex(0x2A0508).mix(Rgb::hex(0xC98A7E), m.heal), 1.0);
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            b.soak(x + dx, y + dy, Rgb::hex(0x6E0F15), if h(&[i, dx as i64, dy as i64]) < 0.6 { 0.75 } else { 0.35 } * fresh);
        }
    }
}

/// Where it came out again: larger, torn, and it runs.
fn exit(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    round(m, r * 2.2 + 2.0, |dx, dy, d, n| {
        let (x, y) = (m.x as i32 + dx, m.y as i32 + dy);
        let turn = (dy as f32).atan2(dx as f32) * 2.5 + (m.seed % 6) as f32;
        let star = 0.62 + 0.42 * turn.sin().abs() + 0.25 * n;
        if d < r * star {
            if b.cloth {
                b.hole(x, y);
            } else {
                let deep = if d < r * 0.45 { Rgb::hex(0x1E0306) } else if n > 0.93 { Rgb::hex(0xE6D6C4) } else { Rgb::hex(0x5A0A10) };
                b.soak(x, y, deep.mix(Rgb::hex(0xC98A7E), m.heal), 1.0);
            }
        } else if d < r * (star + 0.38) {
            if !b.cloth {
                b.soak(x, y, Rgb::hex(0xB02B2C).mix(Rgb::hex(0xDDA796), m.heal), 0.95);
            } else if n < 0.3 {
                b.soak(x, y, Rgb::hex(0xD8CDB4), 0.55 * fresh); // frayed outward
            } else {
                b.soak(x, y, Rgb::hex(0x6E0F15), 0.9 * fresh);
            }
        } else if d < r * (1.5 + n * 0.8) || dy > 0 && (dx.abs() as f32) < r * 0.8 && hash01(m.seed as u64, &[dx as i64, 77]) < 0.55 {
            b.soak(x, y, Rgb::hex(0x6E0F15), 0.85 * fresh);
        }
    });
}

/// Bitten by cold: white and blue first, dark after, and pink for good.
fn frost(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    round(m, r * 2.1, |dx, dy, d, n| {
        let (x, y) = (m.x as i32 + dx, m.y as i32 + dy);
        if b.cloth {
            if d < r * (1.1 + n) {
                b.soak(x, y, Rgb::hex(0xEAF4FA), if n < 0.45 { 0.75 } else { 0.35 } * fresh);
            }
        } else if d < r * (0.8 + 0.5 * n) {
            let ice = if n < 0.6 { Rgb::hex(0xC9D6E6) } else { Rgb::hex(0x8E9CC0) };
            let col = if m.heal < 0.5 { ice.mix(Rgb::hex(0x6A3A50), m.heal * 2.0) } else { Rgb::hex(0x6A3A50).mix(Rgb::hex(0xE0BFB4), m.heal * 2.0 - 1.0) };
            b.soak(x, y, col, 0.85);
        } else if d < r * (1.5 + 0.5 * n) {
            b.soak(x, y, Rgb::hex(0xD87A86), 0.5 * fresh);
        }
    });
}

/// It runs, and eats as it goes.
fn acid(b: &mut Brush, m: &Mark, r: f32, _fresh: f32) {
    let h = |p: &[i64]| hash01(m.seed as u64, p);
    let wide = (r * 1.4) as i32;
    for dx in -wide..=wide {
        let e = (1.0 - dx.abs() as f32 / (r * 1.5)).max(0.0);
        let top = -((r * e * (0.6 + 0.6 * h(&[dx as i64, 2]))) as i32) - 1;
        let foot = (r * (1.0 + 3.2 * h(&[dx as i64])) * e) as i32 + 1;
        for dy in top..=foot {
            let (x, y) = (m.x as i32 + dx, m.y as i32 + dy);
            let (n, edge) = (h(&[dx as i64, dy as i64]), dy == top || dy == foot || dx.abs() == wide);
            match (b.cloth, edge) {
                (true, true) => b.soak(x, y, Rgb::hex(0xB9A24A), 0.75),
                (true, _) if n < 0.72 => b.hole(x, y),
                (true, _) => b.soak(x, y, Rgb::hex(0x6A5A26), 0.9),
                (_, true) => b.soak(x, y, Rgb::hex(0xE8D98A).mix(Rgb::hex(0xDDB3A2), m.heal), 0.7),
                _ => b.soak(x, y, if n < 0.7 { Rgb::hex(0xB23A30) } else { Rgb::hex(0xF0E6C8) }.mix(Rgb::hex(0xDDB3A2), m.heal), 0.9),
            }
        }
    }
}

/// Every texel within `far` of the middle: how far aside and down, how far off, and a number of
/// its own, 0..1.
fn round(m: &Mark, far: f32, mut f: impl FnMut(i32, i32, f32, f32)) {
    let k = far as i32;
    for dy in -k..=k {
        for dx in -k..=k {
            f(dx, dy, ((dx * dx + dy * dy) as f32).sqrt(), hash01(m.seed as u64, &[dx as i64, dy as i64]));
        }
    }
}

/// The column that is `turn` of the way round from the middle of the front, by way of their own right. (Columns run the
/// other way, and begin at the right-hand edge of the front.)
pub fn column(u: Unwrap, turn: f32) -> i16 {
    let (f, s) = (u.front, u.side);
    let (right, ahead) = (turn * std::f32::consts::TAU).sin_cos();
    let x = if ahead.abs() >= right.abs() {
        let across = right / ahead.abs();
        if ahead > 0.0 { (0.5 - 0.5 * across) * f } else { f + s + (0.5 + 0.5 * across) * f }
    } else {
        let deep = 0.5 - 0.5 * ahead / right.abs();
        if right < 0.0 { f + deep * s } else { 2.0 * f + s + (1.0 - deep) * s }
    };
    (x as i32).clamp(0, u.width() as i32 - 1) as i16
}

/// Linen, wound round it and round again, and what has come through.
fn bandage(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    if b.cloth {
        return;
    }
    let tall = (2.0 + r * 0.6) as i32;
    for dy in -tall..=tall {
        for x in 0..b.w {
            let d = (x - m.x as i32).rem_euclid(b.w);
            let d = d.min(b.w - d);
            let slant = (d as f32 * 0.22) as i32;
            let n = hash01(m.seed as u64, &[x as i64, dy as i64]);
            let turn = (dy + slant).rem_euclid(3);
            let cloth = if turn == 0 { Rgb::hex(0xC9BEA6) } else if n < 0.18 { Rgb::hex(0xDDD4BF) } else { Rgb::hex(0xECE5D3) };
            b.soak(x, m.y as i32 + dy, cloth, 1.0);
            let far = ((d * d + dy * dy) as f32).sqrt();
            if far < r * (0.7 + 0.5 * n) * (0.4 + 0.6 * fresh) {
                b.soak(x, m.y as i32 + dy, Rgb::hex(0x8A2A22), 0.75);
            }
        }
    }
}

/// The kinds there have been from the beginning.
fn old(b: &mut Brush, m: &Mark, r: f32, fresh: f32) {
    round(m, r * 2.2 + 2.0, |dx, dy, d, n| {
        let (x, y) = (m.x as i32 + dx, m.y as i32 + dy);
        match m.kind {
            MarkKind::Bullet => {
                if d < (r * 0.45).max(0.5) {
                    if b.cloth { b.hole(x, y) } else { b.soak(x, y, Rgb::hex(0x2A0508).mix(Rgb::hex(if d < 0.5 { 0x9E5E54 } else { 0xE3B9AB }), m.heal), 1.0 - 0.15 * m.heal) }
                } else if m.heal >= 1.0 {
                    // (what it leaves is a dimple, and the skin round it drawn tight and puckered)
                    if !b.cloth && d < 1.5 && r > 1.0 {
                        b.soak(x, y, Rgb::hex(0xF1DACE), 0.75);
                    } else if !b.cloth && d < 2.3 && r > 1.6 && n < 0.6 {
                        b.soak(x, y, Rgb::hex(0xB98078), 0.32);
                    }
                } else if d < r * (1.1 + n * 1.2) {
                    b.soak(x, y, Rgb::hex(0x6E0F15), fresh * 0.9);
                } else if dy > 0 && dx.abs() <= 1 && n < 0.8 {
                    b.soak(x, y, Rgb::hex(0x7E1218), fresh * 0.8);
                }
            }
            MarkKind::Slash => {
                let q = (dx as f32 * 0.5 + dy as f32).abs();
                if q < 0.7 && dx.abs() as f32 <= r * 1.8 {
                    if b.cloth { b.hole(x, y) } else { b.soak(x, y, Rgb::hex(0x4A0A0E).mix(Rgb::hex(0xD9A093), m.heal), 0.95) }
                } else if q < 1.8 && dx.abs() as f32 <= r * 1.8 && n < 0.75 {
                    b.soak(x, y, Rgb::hex(0x86141A), fresh * 0.75);
                }
            }
            MarkKind::Bruise if !b.cloth => {
                if d < r * (1.2 + n * 0.4) {
                    let col = Rgb::hex(0x66365E).mix(Rgb::hex(0xA8904A), m.heal);
                    b.soak(x, y, col, 0.5 * (1.0 - m.heal * 0.8));
                }
            }
            MarkKind::Burn | MarkKind::Shock => {
                if d < r * (0.8 + n * 0.7) {
                    let col = if n < 0.4 { Rgb::hex(0x2A1814) } else { Rgb::hex(0x9A3A2C) };
                    b.soak(x, y, col.mix(Rgb::hex(0xCF9A8A), m.heal), if b.cloth { 0.8 * fresh } else { 0.85 });
                }
            }
            MarkKind::Bite => {
                let ring = (d - r).abs();
                if ring < 0.6 && (dx + dy) % 2 == 0 {
                    b.soak(x, y, Rgb::hex(0x5E0D12), 0.4 + 0.6 * fresh);
                }
            }
            MarkKind::Suture if !b.cloth => {
                if dy == 0 && dx.abs() as f32 <= r * 2.0 {
                    b.soak(x, y, Rgb::hex(0xA85A52), 0.9);
                } else if dy.abs() == 1 && dx.rem_euclid(2) == 0 && dx.abs() as f32 <= r * 2.0 {
                    b.soak(x, y, Rgb::hex(0x23191C), 0.9);
                }
            }
            MarkKind::Graft if !b.cloth => {
                // machine tissue taking hold: ribbed, wet, wrong
                if d < r * (1.0 + n * 0.8) {
                    let col = if dy.rem_euclid(3) == 0 { Rgb::hex(0x22262B) } else if n > 0.8 { Rgb::hex(0x9A3040) } else { Rgb::hex(0x5B626A) };
                    b.soak(x, y, col, 0.95);
                }
            }
            MarkKind::Tattoo if !b.cloth => {
                if ((dx * 3 + dy * 5 + m.seed as i32) % 7).abs() < 2 && d < r * 1.6 {
                    b.soak(x, y, Rgb::hex(0x25303E), 0.75);
                }
            }
            MarkKind::Barcode if !b.cloth => {
                if dy.abs() <= 1 && dx.abs() <= 4 && hash01(m.seed as u64, &[dx as i64]) < 0.6 {
                    b.soak(x, y, Rgb::hex(0x1C1D22), 0.9);
                }
            }
            _ => {}
        }
    });
}

/// A face by itself, with nobody behind it: as somebody has kept it in mind, and the look that it had.
pub fn remembered(p: &PersonLook, st: &super::face::FaceState) -> Canvas {
    super::face::paint(&face_look(p), st)
}
pub(super) fn face_look(p: &PersonLook) -> FaceLook {
    let g = &p.pheno;
    let adult = p.cond.age >= 18.0;
    let given = p.guise.as_ref().and_then(|g| g.eyes);
    let iris = given.unwrap_or_else(|| tone::iris(g.iris_mel, g.iris_yel));
    let other = if g.hetero { tone::iris((g.iris_mel + 0.5) % 1.0, g.iris_yel) } else { iris };
    let mk = if adult { p.makeup } else { 0.0 };
    let pick = |k: i64| hash01(p.seed, &[k]);
    let paint_on = p.outfit.get(Slot::Face).is_some_and(|x| x.def().form == Form::Makeup);
    let accent = p.outfit.get(Slot::Face).filter(|_| paint_on).map(|x| x.a);
    FaceLook {
        skin: tone::skin(g.skin),
        hair: p.hair.dye.unwrap_or_else(|| tone::hair(g, p.cond.age)),
        iris: [iris, other],
        male: g.male,
        age: p.cond.age,
        eye_w: 1.0 + 0.045 * g.eye_w + if g.male { -0.05 } else { 0.0 },
        eye_h: 1.0 + 0.055 * g.eye_h + if g.male && adult { -0.14 } else { 0.0 } + if adult { 0.0 } else { 0.06 },
        eye_gap: 0.55 * g.eye_gap,
        tilt: 0.55 * g.eye_tilt,
        lash: if g.male { 0.0 } else { (0.7 + 0.35 * g.lash + mk * 0.5).clamp(0.0, 1.8) },
        brow: 0.6 * g.brow,
        arch: 0.4 * g.brow_arch,
        nose: g.nose,
        lip: 0.5 * g.lip + mk * 0.5,
        freckle: g.freckle,
        liner: mk,
        shadow: accent.or((mk > 0.62).then(|| Rgb::hsv(pick(5), 0.35, 0.62))),
        lipstick: accent.filter(|_| !g.male).or((mk > 0.5).then(|| Rgb::hex([0xA3172E, 0xC2455A, 0x8A2F4F, 0xB85A48][(pick(6) * 4.0) as usize % 4]))),
        stubble: if !adult || !g.male { 0.0 } else { match p.hair.beard { Beard::Stubble => 0.85, Beard::None => 0.22 * g.beard, _ => 0.55 } },
        mole: (pick(7) < 0.10).then(|| ((12.0 + pick(8) * 28.0) as i32, 45)),
        // (whatever reaches round to the front of the head is painted there)
        marks: p.marks.iter().filter(|m| PART_LIST[m.part as usize % PART_LIST.len()] == Part::Head).copied().collect(),
        seed: p.seed,
        mask: None,
        born: Some(Arc::new(super::folk::Features::of(g, &super::folk::Measure::of(g, &p.cond)))),
        shade: match p.hair.beard { _ if !adult || !g.male => Shadow::None, Beard::None | Beard::Stubble => Shadow::Stubble, Beard::Goatee => Shadow::Goatee, Beard::Moustache => Shadow::Moustache, _ => Shadow::Full },
        paint: None,
    }
}

impl PersonLook {
    /// The reference character, used as the standard to judge every change against.
    pub fn reference(pheno: Pheno) -> PersonLook {
        let mut o = Outfit::default();
        o.put(Garment::named("mockneck", 0x26262C, 0x26262C, Pattern::Solid, 1));
        o.put(Garment::named("briefs", 0x6F7785, 0xE4E6EA, Pattern::Solid, 1));
        o.put(Garment::named("alexshirt", 0x788E5C, 0x1E1D20, Pattern::Yoke, 1));
        o.put(Garment::named("trousers", 0x53413A, 0x40332E, Pattern::Solid, 1));
        o.put(Garment::named("socks", 0xE4E6EA, 0x2E3038, Pattern::Solid, 1));
        o.put(Garment::named("slateboots", 0x34363F, 0x24262C, Pattern::Solid, 1));
        PersonLook {
            pheno,
            cond: Condition { age: 25.0, fat: 0.33, muscle: 0.42, pregnant: 0.0 },
            hair: HairStyle::default(),
            outfit: o,
            seed: 4,
            makeup: 0.0,
            marks: vec![],
            severed: vec![],
            guise: None,
            droid: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::*;
    use crate::rng::Rng;

    #[test]
    fn builds_everyone_quickly() {
        let mut r = Rng::new(5);
        // (the quickest of them: whatever else the machine is busy with is not our doing)
        let mut took = vec![];
        for i in 0..120 {
            let t = std::time::Instant::now();
            let g = Genome::founder(&HUMAN, &Population::default(), i % 2 == 0, &mut r);
            let ph = Pheno::of(&g);
            let mut look = PersonLook::reference(ph);
            look.outfit = dress(i % 2 == 0, true, &[(["hearth", "kuro", "yuki", "grau"][i % 4], 1.0)], r.f32(), r.f32(), r.f32(), &mut r);
            look.cond.age = 18.0 + r.f32() * 60.0;
            let m = build(&look);
            took.push(t.elapsed().as_secs_f32() * 1000.0);
            assert!(m.body.pos.len() > 800 && m.body.idx.len() % 3 == 0);
            for w in &m.body.wgt {
                assert!((w.iter().sum::<f32>() - 1.0).abs() < 0.01);
            }
            for p in &m.body.pos {
                assert!(p.iter().all(|c| c.is_finite() && c.abs() < 4.0));
            }
        }
        took.sort_by(f32::total_cmp);
        let ms = took[..20].iter().sum::<f32>() / 20.0;
        assert!(ms < 40.0, "{ms} ms each");
        eprintln!("{ms:.2} ms per person");
    }

    /// Whatever has been done to somebody shows where it was done and nowhere else, and goes no deeper than it went.
    #[test]
    fn wounds_stay_where_they_are() {
        let kinds = [MarkKind::Bullet, MarkKind::Slash, MarkKind::Bruise, MarkKind::Burn, MarkKind::Bite, MarkKind::Shock, MarkKind::Suture, MarkKind::Graft, MarkKind::Welt, MarkKind::Prongs, MarkKind::Scorch, MarkKind::Pellets, MarkKind::Exit, MarkKind::Frost, MarkKind::Acid, MarkKind::Bandage];
        let cut = [MarkKind::Bullet, MarkKind::Slash, MarkKind::Prongs, MarkKind::Scorch, MarkKind::Pellets, MarkKind::Exit, MarkKind::Acid, MarkKind::Welt];
        let blank = Canvas::filled(ATLAS, ATLAS, Rgb::hex(0x808080));
        for (pi, part) in PART_LIST.iter().enumerate() {
            let u = paint::unwrap(*part);
            for kind in kinds {
                for (n, heal) in [0.0f32, 0.5, 1.0].into_iter().enumerate() {
                    let (x, y) = (((n * 7 + pi * 3) as i32 % u.width() as i32) as i16, ((n * 5 + pi) as i32 % paint::rows_of(*part)) as i16);
                    let m = Mark { part: pi as u8, x, y, kind, size: 2.4, heal, seed: (pi * 31 + n) as u32 };
                    let (mut skin, mut shirt) = (blank.clone(), blank.clone());
                    mark(&mut skin, &m);
                    tear(&mut shirt, Layer::Top, &m);
                    let inside = |l: Layer, x: i32, y: i32| {
                        let (ox, oy) = l.at();
                        let (x, y) = (x - ox - u.x as i32, y - oy - u.y as i32);
                        (0..u.width() as i32).contains(&x) && (0..paint::rows_of(*part)).contains(&y)
                    };
                    let mut holes = 0;
                    for y in 0..ATLAS {
                        for x in 0..ATLAS {
                            let (a, b) = (skin.get(x, y), shirt.get(x, y));
                            assert!(a[3] == 255, "{kind:?} makes a hole in somebody's skin");
                            let on = [Layer::Skin, Layer::Top, Layer::Bottom, Layer::Over].into_iter().find(|l| inside(*l, x, y));
                            assert!(a == blank.get(x, y) || on.is_some(), "{kind:?} on the {part:?} paints something else");
                            assert!(a == blank.get(x, y) || heal < 0.3 || on == Some(Layer::Skin), "an old {kind:?} still bleeds through the shirt");
                            assert!(b == blank.get(x, y) || on == Some(Layer::Top), "{kind:?} on the {part:?} tears something else");
                            holes += (b[3] == 0) as i32;
                        }
                    }
                    assert!(heal > 0.0 || (holes > 0) == cut.contains(&kind), "{kind:?} on the {part:?}: {holes} holes");
                }
            }
        }
    }

    /// A hole is in whatever was worn that day: it goes where the coat goes, and a new coat has none.
    #[test]
    fn a_hole_belongs_to_the_coat() {
        let shot = Mark { part: 0, x: 4, y: 5, kind: MarkKind::Bullet, size: 2.4, heal: 0.0, seed: 9 };
        let piece = |id: &str| Garment::named(id, 0x506070, 0x203040, Pattern::Solid, 1);
        let mut o = Outfit::default();
        for id in ["tshirt", "longcoat", "jeans"] {
            o.put(piece(id));
        }
        // (told of the same wound twice over)
        o.tear(&shot);
        o.tear(&shot);
        let torn = |o: &Outfit, s: Slot| o.get(s).map_or(0, |g| g.torn.len());
        assert_eq!([Slot::OuterTop, Slot::Jacket, Slot::OuterBottom].map(|s| torn(&o, s)), [1, 1, 0]);
        let holes = |g: &Garment| {
            let mut c = Canvas::new(ATLAS, ATLAS);
            paint::garment(&mut c, Layer::Over, g);
            (0..20).flat_map(|y| (0..44).map(move |x| (x, y))).filter(|(x, y)| c.get(128 + x, 128 + y)[3] == 0).count()
        };
        assert!(holes(o.get(Slot::Jacket).unwrap()) > holes(&piece("longcoat")));
        o.put(piece("longcoat"));
        assert_eq!(torn(&o, Slot::Jacket), 0);
        // a leg has a skirt round it
        let mut o = Outfit::default();
        o.put(piece("longskirt"));
        for (part, x) in [(1u8, 4i16), (2, 4), (1, 29), (2, 12)] {
            o.tear(&Mark { part, x, y: 6, seed: part as u32 * 100 + x as u32, ..shot });
        }
        let s = &o.get(Slot::OuterBottom).unwrap().torn;
        assert!(s.len() == 4 && s.iter().all(|m| m.part == 11), "{s:?}");
        // the right leg to the right of the middle, the left leg to the left, and each its own side
        assert!(s[0].x > 56 && s[1].x < 8 && (44..52).contains(&s[2].x) && (12..20).contains(&s[3].x), "{s:?}");
        // whole clothes are written as they always were, and read
        let j = serde_json::to_string(&piece("tshirt")).unwrap();
        assert!(!j.contains("torn") && serde_json::from_str::<Garment>(&j).unwrap() == piece("tshirt"));
    }

    /// Round a body by way of their own right, whatever the part: the middles of its four sides.
    #[test]
    fn the_way_round_somebody() {
        let of = |p: Part| [0.0, 0.25, 0.5, 0.75].map(|t| column(paint::unwrap(p), t));
        assert_eq!(of(Part::Torso), [7, 40, 29, 18]);
        assert_eq!(of(Part::Leg(1)), [4, 29, 21, 12]);
        // a little to their right is the lower columns in front and the higher ones behind
        let u = paint::unwrap(Part::Torso);
        assert!(column(u, 0.06) < 7 && column(u, 0.44) > 29 && column(u, 0.94) > 7);
    }

    #[test]
    fn severing_removes_the_limb() {
        let mut r = Rng::new(6);
        let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r));
        let whole = build(&PersonLook::reference(ph.clone())).body.idx.len();
        let mut l = PersonLook::reference(ph);
        l.severed.push(B::FArmL);
        assert!(build(&l).body.idx.len() < whole);
        assert!(descends(B::ThumbL, B::FArmL) && !descends(B::UArmL, B::FArmL));
    }
}
