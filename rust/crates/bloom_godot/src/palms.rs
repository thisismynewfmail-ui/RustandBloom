//! Somebody between the player's own hands, or a piece of somebody in them.
//!
//! A head that one carries about is as awake as one is oneself. It is held up before one, looks at one, blinks, says what it has to say,
//! and its hair swings when one turns round. So it lives once and is seen twice. Its own doll (`cast.rs`) does the living, out of
//! sight; and it has two doubles, which only look like it and stand as it does (`NpcRig::twin`): one with the arms that one sees of
//! oneself, through the same long lens, so that it does not sink into the wall one stands against; and one in the hands of the whole
//! of one, for shadows, for mirrors, and for whoever looks on from behind.
//!
//! Whom one has there is decided in the simulation (`Stage::mind_the_hand`), by the place on the belt that is chosen.

use crate::cast::{held_so, Cast};
use crate::conv;
use crate::parts::Bit;
use crate::play::ARM_LENS;
use crate::rig::NpcRig;
use bloom_core::anim::clip::Act;
use bloom_core::anim::servo::Make;
use bloom_core::anim::{laid, Animator, Drive, Stance};
use bloom_core::body::skeleton::B;
use bloom_core::droid::Lump;
use bloom_core::life::person::Id;
use bloom_core::world::lit::Lit;
use bloom_core::world::parts;
use glam::{Affine3A, Quat, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::prelude::*;

/// That lens makes everything half as large again as it is. Hands can bear that and a face cannot: at arm's length one would see nothing of
/// somebody but their fringe. So they are drawn as much smaller, about the point between the hands, and the hands are nearer to each other.
const SMALL: f32 = 0.64;

#[derive(Default)]
pub struct Palms {
    /// whom one has between one's hands
    pub id: Option<Id>,
    /// one has hold of them, and whatever they were in has not let go yet: both hands are at it, and there is nothing between them (`heads.rs`)
    pub yet: bool,
    /// and a piece of somebody, in one of them or in both
    pub part: Option<Lump>,
    /// as whom, and in which state, the doubles are dressed
    dressed: Option<(Id, u64)>,
    near: Option<Gd<NpcRig>>,
    whole: Option<Gd<NpcRig>>,
    bits: [Bit; 2],
    /// how far it is held up to one's face: 0 as one goes about, 1 while one is talking to it
    up: f32,
    /// where it is in the space of one's own arms, and of the whole of one, metres
    at: Affine3A,
    body: Affine3A,
    /// where it was a moment ago as one turns and walks, and how fast it was going: for its hair
    was: Vec3,
    went: Vec3,
}

fn metres(m: Affine3A) -> Affine3A {
    Affine3A { translation: m.translation / 32.0, ..m }
}
/// Held with its middle there, and looking up into that eye. (Nobody who is looked at from above looks quite so far up. But it is near by.)
fn looks_up(mid: Vec3, eye: Vec3, tall: f32) -> Affine3A {
    let to = eye - mid;
    let z = -Vec3::new(to.x, to.y * 0.92, to.z).normalize_or(Vec3::Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    let q = Quat::from_mat3(&glam::Mat3::from_cols(x, z.cross(x), z));
    Affine3A::from_rotation_translation(q, mid - q * Vec3::Y * tall * 0.5)
}
/// Where the middle of whoever is `tall` is between somebody's hands, texels.
fn between(a: &Animator, tall: f32) -> Vec3 {
    a.cradle(tall).transform_point3(Vec3::Y * tall * 0.5)
}

impl Palms {
    /// Is there anything there that both hands are wanted for?
    pub fn full(&self) -> bool {
        self.id.is_some() || self.part.as_ref().is_some_and(parts::both_hands)
    }
    /// Or anything at all?
    pub fn busy(&self) -> bool {
        self.id.is_some() || self.part.is_some()
    }

    /// Hold one's own arms out to it, `w` of the way: before one and a little below the eye, and up to one's face while one is talking to it.
    /// (Through that lens the picture ends where something is half as low as it is far off, and the belt stands before the last of that: so
    /// nobody would see the eyes of whoever is held as low as people do hold things. Nor is anybody's arm long enough to hold a face where one sees
    /// the whole of it. So one leans after it, and that is not seen: all that there is of one in this picture is two forearms.)
    pub fn reach(&mut self, a: &mut Animator, cast: Option<&mut Cast>, dt: f32, w: f32) {
        let (h, k) = (a.shape.h * 0.925, a.shape.h / 53.0);
        let talks = cast.as_ref().is_some_and(|c| c.scene.as_ref().is_some_and(|s| Some(s.id) == self.id));
        self.up += (if talks { 1.0 } else { 0.0 } - self.up) * (1.0 - (-dt * 5.0).exp());
        let u = self.up;
        // how broad it is, and how high whatever there is of it
        let of = self.id.zip(cast).and_then(|(id, c)| {
            let rig = c.doll_in_hand(id)?.0.bind();
            let q = rig.anim.as_ref()?;
            Some(if q.has_trunk() { (2.0 * q.shape.torso(3.0).hw + 1.0, true, None) } else { (q.shape.head_w, false, q.shape.block.map(|eyes| (q.shape.h, eyes))) })
        });
        match (of, &self.part) {
            (Some((wide, trunk, block)), _) => {
                // (while one talks to it there is a window across the lower part of the picture: over that)
                let low = match block {
                    // (a block is held so that one sees over it; and while one talks to whoever is in there, so that their eyes are before one's own)
                    Some((tall, eyes)) => { let (at, up) = (2.4 + tall * 0.5 * SMALL, (eyes - tall * 0.5) * SMALL); (at + (up - at) * u) / k }
                    None if trunk => 11.0 - 7.0 * u,
                    None => 3.6 - 5.6 * u,
                };
                let mid = Vec3::new(0.0, h - low * k, -21.0 * k);
                for side in [-1.0f32, 1.0] {
                    a.present(side > 0.0, mid + Vec3::new(side * (wide * 0.5 * SMALL + 0.6), -1.3 * k, 0.8), w, 0.10);
                }
                let after = glam::Vec3A::from((mid - between(a, 12.0)) * w.clamp(0.0, 1.0));
                a.frames.0.iter_mut().for_each(|f| f.translation += after);
            }
            (None, Some(l)) if parts::both_hands(l) => {
                let (lo, hi) = l.bulk();
                let size = (hi - lo) * 32.0;
                let long = size.y > 1.7 * size.x.max(size.z);
                // (what is long lies across one, and a body is held by its sides)
                let half = if long { (size.y * 0.24).clamp(4.0, 9.0 * k) } else { (size.x * 0.5 + 0.5).min(11.0 * k) };
                let mid = Vec3::new(0.0, h - if long { 7.2 } else { 13.0 } * k, -(20.0 + (size.z * 0.5 - 3.0).clamp(0.0, 4.0)) * k);
                for side in [-1.0f32, 1.0] {
                    a.present(side > 0.0, mid + Vec3::new(side * half, if long { side * -1.6 * k } else { 0.0 }, 0.0), w, if long { 0.7 } else { 0.25 });
                }
            }
            (None, Some(_)) => {
                a.present(true, Vec3::new(9.8 * k, h - 9.6 * k, -20.0 * k), w, 1.0);
                a.present(false, Vec3::new(-8.6 * k, h - 15.0 * k, -13.0 * k), w * 0.9, 0.35);
            }
            // (it is being made ready to be seen: the hands are out already)
            _ => for side in [-1.0f32, 1.0] {
                a.present(side > 0.0, Vec3::new(side * 6.4 * k, h - 9.0 * k, -22.0 * k), w, 0.10);
            },
        }
    }

    /// Show it, now that the arms have been posed: what is in the hands of `arms`, which one sees, and of `full`, which everybody else does.
    /// `look` is where one is looking, `vel` how one is going; `rides`: one's hands are on the reins, and it is in one's lap.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, arms: &mut Gd<NpcRig>, full: &mut Gd<NpcRig>, cast: &mut Cast, look: Vec3, vel: Vec3, rides: bool, light: &Lit) {
        // (a thing that has been pressed is taken by its sides, whatever it was)
        let broad = self.part.as_ref().filter(|l| l.pressed.is_some()).map_or(0.0, |l| { let (lo, hi) = l.bulk(); (hi.x - lo.x) * 16.0 + 0.5 });
        if let Some(a) = &mut full.bind_mut().anim { a.broad = broad; }
        for (i, (on, inset, layer)) in [(&mut *arms, Vector2::new(ARM_LENS, 0.92), 1), (&mut *full, Vector2::new(1.0, 0.0), 2)].into_iter().enumerate() {
            let held = on.bind().anim.as_ref().map(|a| ([a.grip(false), a.grip(true)], a.eye_pos()));
            let l = self.part.as_ref().filter(|_| !rides);
            if let Some((g, eyes)) = held {
                let mut on = on.clone().upcast::<Node3D>();
                self.bits[i].show(&mut on, l, &|lo, hi| held_so(l, &g, 1, eyes, lo, hi), inset, layer);
                self.bits[i].lit(light);
            }
        }

        let Some(id) = self.id.filter(|_| !self.yet) else {
            self.let_go();
            cast.palmed = None;
            return;
        };
        let (scene, wind) = (cast.scene.as_ref().filter(|s| s.id == id).map(|s| (s.talk > 0.0, s.act, s.mood)), cast.wind);
        let Some((rig, p, key)) = cast.doll_in_hand(id) else {
            // (nobody has made it a body yet)
            self.let_go();
            return;
        };
        let p = p.clone();
        for (slot, on, inset, layer, shadow) in [(&mut self.near, &mut *arms, Vector2::new(ARM_LENS, 0.92), 1, ShadowCastingSetting::OFF), (&mut self.whole, &mut *full, Vector2::new(1.0, 0.0), 2, ShadowCastingSetting::ON)] {
            if slot.is_none() {
                let mut r = NpcRig::new_alloc();
                {
                    let mut r = r.bind_mut();
                    (r.layer, r.inset) = (layer, inset);
                    r.cast_shadow(shadow);
                }
                on.add_child(&r);
                *slot = Some(r);
            }
        }
        let (Some(near), Some(whole)) = (&mut self.near, &mut self.whole) else { return };
        if self.dressed != Some((id, key)) {
            let of = rig.bind();
            near.bind_mut().twin(&of);
            whole.bind_mut().twin(&of);
            self.dressed = Some((id, key));
        }

        // ---- where it is between the hands: facing whoever has it
        let tall = rig.bind().anim.as_ref().map_or(13.0, |a| a.shape.h);
        // (in the arms that one sees oneself it looks at where one is looking from, and that does not lean)
        let near_by = arms.bind().anim.as_ref().map(|a| { let eye = Vec3::new(0.0, a.shape.h * 0.925, 0.0); (metres(looks_up(between(a, tall), eye, tall)), eye / 32.0) });
        // (and in those that everybody else sees it is as broad as it is)
        let broad = rig.bind().anim.as_ref().filter(|a| a.shape.block.is_some()).map_or(0.0, |a| a.shape.head_w * 0.5 + 0.5);
        if let Some(a) = &mut full.bind_mut().anim { a.broad = broad; }
        let sits = full.bind().anim.as_ref().map(|a| (metres(a.cradle(tall)), a.frames.pos(B::Pelvis) / 32.0, a.shape.s));
        let (Some((at, eyes)), Some((body, hips, s))) = (near_by, sits) else { return };
        self.at = at;
        // (in one's lap it looks where one is going)
        self.body = if rides { Affine3A::from_translation(hips + Vec3::new(0.0, 0.05, -0.24) * s) } else { body };

        // ---- it looks at one; and its hair hangs down, whichever way one is bent over it, and is left behind when one turns round
        let turn = { let l = look.normalize_or(Vec3::NEG_Z); Quat::from_rotation_y((-l.x).atan2(-l.z)) * Quat::from_rotation_x(l.y.clamp(-1.0, 1.0).asin()) };
        let place = turn * Vec3::from(self.at.translation);
        let goes = ((place - self.was) / dt.max(1e-3)).clamp_length_max(9.0) + vel;
        let jerk = ((goes - self.went) / dt.max(1e-3)).clamp_length_max(26.0);
        (self.was, self.went) = (place, goes);
        let lies = Affine3A::from_rotation_translation(turn * Quat::from_mat3a(&self.at.matrix3), Vec3::ZERO);
        let (_, wind) = laid::askew(&lies, Vec3::ZERO, 0.0, Vec3::ZERO, wind * 0.4 - jerk * 0.22);
        let gaze = self.at.inverse().transform_point3(eyes);

        let (talk, act, mood) = scene.map_or((p.talk, p.act, p.mood), |(t, a, m)| (if t { 1.0 } else { 0.0 }, a, m));
        let make = p.make.map(|m| Make { held: true, turn: None, ..m });
        let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut rig = rig.bind_mut();
        let Some(a) = &mut rig.anim else { return };
        a.update(dt, &Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: if a.has_trunk() { Act::None } else { act }, rate: p.rate.max(0.5), tgt: None, gaze: Some(gaze), mood, signs: p.signs, talk, hurt: p.hurt, shock: p.shock, seat: 0.0, wind,
            hold: [0; 2], arm: None, view: None, reel: p.reel, woe: p.woe, make: make.as_ref(), ground: &flat,
        });
        let fr = a.frames.clone();
        rig.show(Some(0.05));
        let wash = crate::blaze::wash(&p.woe, p.reel.as_ref());
        drop(rig);
        // (about the point between the hands, which is the middle of whoever it is: `Animator::cradle`)
        let mid = Affine3A::from_translation(Vec3::Y * tall / 64.0);
        let small = self.at * mid * Affine3A::from_scale(Vec3::splat(SMALL)) * mid.inverse();
        for (r, at, layer) in [(near, small, 1), (whole, self.body, if rides { 1 | 2 } else { 2 })] {
            r.set_transform(conv::xf(&at, 1.0));
            r.set_visible(true);
            let mut r = r.bind_mut();
            r.mimic(&fr);
            r.wash(wash);
            r.layers(layer);
            r.lit(light);
        }
        if let Some(n) = self.near.as_mut().filter(|_| rides) {
            n.set_visible(false);
        }
    }
    /// There is nobody there any more.
    fn let_go(&mut self) {
        if self.dressed.take().is_some() {
            for r in [&mut self.near, &mut self.whole].into_iter().flatten() {
                r.set_visible(false);
            }
        }
        self.up = 0.0;
    }

    /// Where it is seen to be in the world, once the camera has been placed: from its own space. `hand` is how the arms hang under the
    /// camera, and they are seen through a longer lens than everything else.
    pub fn seen(&self, cam: Transform3D, hand: Transform3D, full: Transform3D, outside: bool) -> Option<(Id, Affine3A)> {
        let id = self.id.filter(|_| self.dressed.is_some())?;
        if outside {
            return Some((id, conv::af(&(full * conv::xf(&self.body, 1.0)))));
        }
        let t = hand * conv::xf(&self.at, 1.0);
        // (its middle is where one sees it, and the rest of it about that)
        let mid = t * Vector3::new(0.0, 0.2, 0.0);
        let there = cam * Vector3::new(mid.x * ARM_LENS, mid.y * ARM_LENS, mid.z);
        let basis = cam.basis * t.basis;
        Some((id, conv::af(&Transform3D::new(basis, there - basis * Vector3::new(0.0, 0.2, 0.0)))))
    }
}
