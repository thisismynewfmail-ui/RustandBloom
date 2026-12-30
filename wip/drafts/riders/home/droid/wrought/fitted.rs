//! Whoever stands at home with somebody, as she stands there: for a card, for the square in a bag, and for the felt while it is being made.
//!
//! In a room it is a machine like any other that runs on a head (`bloom_mill::station::fixture`), with her head on its neck and her own arm, or both, where it has them (`rust/crates/bloom_godot/src/lent.rs`). For a picture
//! all of that is taken as it stands when nobody asks anything of it, and is one still shape. As long as it is being made there is nothing of it on the felt but what is hers.

use super::*;
use crate::world::berths;
use bloom_mill::score::Share as Of;
use bloom_mill::station::{self, fixture, Make, Mind, Now, Spec};

/// The machine as it stands still, in its own room: where all its parts are, and how each of the arms in it is bent.
fn stands(make: &Make, d: &Drawn) -> (bloom_mill::rig::Rig, bloom_mill::rig::Pose, Vec<Affine3A>) {
    let spec = Spec { house: d.steel as u8, ..Default::default() };
    let rig = make.rig(&spec);
    let mut now = Now { clock: 4.0, run: 4.0, rate: 1.0, awake: d.awake as u8 as f32, seed: d.no, ..Default::default() };
    now.heads[0] = Mind { there: true, on: d.awake, size: berths::HEAD, ..Default::default() };
    let mut pose = rig.still();
    (make.habit)(&rig, &spec, &mut pose, &now);
    let bones = rig.solve(&pose, &[]).bones;
    (rig, pose, bones)
}
/// Her arms, the right one first: as many as it has room for.
fn hers(d: &Drawn) -> Vec<Limb> {
    let mut v: Vec<Limb> = d.parts.iter().filter(|l| l.seat.arm()).copied().collect();
    v.sort_by_key(|l| l.seat == Seat::ArmL);
    v.truncate(if d.kind == "journeyman" { 2 } else { 1 });
    v
}
pub(super) fn at_home(w: &mut Work) {
    let d = w.d;
    let Some(make) = station::by_id(d.kind) else { return };
    let arms = hers(d);
    w.grip = Affine3A::IDENTITY;
    if !w.at(5) {
        for l in &arms {
            let q = loose_as(&Lump::from(*l), &Bent::default());
            let mut s = q.body;
            put_there(&mut s, &(Affine3A::from_translation(Vec3::new(if arms.len() > 1 { l.seat.side() * 0.12 } else { 0.0 }, 0.06, 0.0)) * Affine3A::from_rotation_x(std::f32::consts::FRAC_PI_2) * Affine3A::from_translation(-q.mid)));
            w.bits.push((s, q.atlas));
        }
        return;
    }
    let (rig, pose, bones) = stands(make, d);
    // ---- what the machine is
    let mut s = Surf::default();
    for v in &rig.verts {
        let b = &bones[v.bone as usize];
        s.pos.push(b.transform_point3(v.p).into());
        s.nrm.push(b.transform_vector3(v.n).normalize_or(Vec3::Y).into());
        s.uv.push(v.uv.into());
        s.col.push([v.tint[0], v.tint[1], v.tint[2], 255]);
        s.bone.push([0; 4]);
        s.wgt.push([1.0, 0.0, 0.0, 0.0]);
    }
    s.idx.extend(rig.idx.iter().chain(&rig.open));
    // (what shines by itself is written down in another way there)
    let px = rig.px.iter().map(|p| if (128..255).contains(&p[3]) { [p[0], p[1], p[2], 240] } else { *p }).collect();
    w.bits.push((s, Canvas { w: rig.w, h: rig.h, px }));
    // ---- her head on its neck
    if let Some(n) = rig.sockets.iter().find(|n| n.name == "neck.0") {
        roadster::head(w, bones[n.bone as usize] * Affine3A::from_translation(n.at));
    }
    // ---- and her arms, where it has them and as it has them bent
    let share = fixture::share(make.id);
    for (i, l) in arms.iter().enumerate() {
        let (Some(hand), Some(bent)) = (rig.has(&format!("hand.{i}")), rig.has(&format!("bent.{i}"))) else { continue };
        let deg = fixture::bent(&pose, bent).map(|v| v.unwrap_or(0.0).round() as i16);
        let q = bit(l, deg, if share == Of::All { Share::All } else { Share::Lower });
        w.limb(&q, bones[hand as usize] * Affine3A::from_quat(fixture::turned(l.seat != Seat::ArmL, share)) * q.end.inverse());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::Class;

    /// An arm that a machine bends joint by joint is, corner for corner, the arm as it is drawn bent like that at once: with nothing torn at the elbow, and the thumb on its own side.
    #[test]
    fn an_arm_bent_by_its_joints_is_the_arm_that_is_drawn_bent() {
        let deg = [40i16, 12, 50, 30];
        for c in Class::ALL {
            for seat in [Seat::ArmL, Seat::ArmR] {
                let l = Limb::new(c, 0, seat, 9);
                let (q, (s, _, j)) = (bit(&l, deg, Share::All), straight(&l, Share::All));
                assert_eq!(q.s.pos.len(), s.pos.len(), "{c:?}");
                let (now, back) = (j.moved(deg.map(|d| d as f32)), q.end.inverse());
                for i in 0..s.pos.len() {
                    let by = |k: usize| now.iter().find(|n| n.0 == s.bone[i][k]).map_or(Affine3A::IDENTITY, |n| n.1).transform_point3(s.pos[i].into()) * s.wgt[i][k];
                    let is: Vec3 = (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(by).sum();
                    let ought = back.transform_point3(q.s.pos[i].into());
                    assert!((is - ought).length() < 0.003, "{c:?} {seat:?}: a corner is at {is}, and drawn at {ought}");
                }
            }
        }
    }
    /// For a card she stands there as she stands in the room: the machine, her head, and as many of her arms as it has brackets for. On the felt there are only the arms.
    #[test]
    fn a_picture_of_whoever_stands_at_home_has_her_head_and_her_arms_in_it() {
        for kind in ["doorward", "nightwatch", "journeyman", "wireless"] {
            for c in [Class::Nandroid, Class::Labor] {
                let arm = |s: Seat| Limb::new(c, 1, s, 5);
                let d = Drawn { kind, head: Some(Limb { seat: Seat::Head, ..arm(Seat::ArmR) }), parts: vec![arm(Seat::ArmL), arm(Seat::ArmR)], ..Drawn::default() };
                let q = shaped(&d);
                assert!(!q.loose.face.idx.is_empty() && q.loose.body.idx.len() > 3000, "{kind} out of {c:?}");
                assert!(q.loose.body.pos.iter().all(|p| Vec3::from(*p).is_finite()), "{kind} out of {c:?}");
                let room = station::by_id(kind).expect("a make").room;
                let high = q.loose.hi.y - q.loose.lo.y;
                assert!(high > room[2] * 0.7 && high < room[2] * 1.15 || high > 1.5, "{kind} out of {c:?} is {high:.2} m high, and its room {:.2}", room[2]);
                let felt = shaped(&Drawn { step: 2, ..d.clone() });
                assert!(felt.loose.face.idx.is_empty() && !felt.loose.body.idx.is_empty(), "{kind} out of {c:?} on the felt");
            }
        }
    }
}
