# bloom_mill/src/station/cradle.rs
P=[("""/// How a hand lies on the cloth.
const LIES:""","""/// Where the floor under the middle of it is while it travels, measured from the place at which its rail has it.
pub fn under_the_rail() -> Vec3 {
    Vec3::new(-RING[0], -UNDER, 0.0)
}
/// The same as [`Table::sets`], for whoever draws the way: the chair as whoever sits there wants it, and leads, collar, loops and straps only where there is somebody for them.
pub fn laid_out(rig: &Rig, p: &mut Pose, tall: f32, has: u8) {
    let (q, is) = (sits(tall), |w: Part| has & w.bit() != 0);
    p.slide(rig.bone("cradle.seat"), Vec3::new(q.stool[0], q.stool[1], 0.0));
    for (i, (arm, strap)) in [(Part::ArmL, "cradle.strap.l"), (Part::ArmR, "cradle.strap.r")].into_iter().enumerate() { if !is(arm) || !is(Part::Torso) { p.turn(rig.bone(strap), Vec3::X, OPEN[i]); } }
    let mut gone = |n: &str, on: bool| if !on { p.grow[rig.bone(n) as usize] = Vec3::splat(GONE); };
    gone("cradle.chair", q.chair);
    gone("cradle.collar", is(Part::Torso));
    gone("cradle.loop", is(Part::LegL) || is(Part::LegR));
    gone("cradle.sheet", false);
    let leads = is(Part::Head) && is(Part::Torso);
    gone("cradle.laid", leads);
    for i in 0..3 { for (n, k) in [("a", A.0), ("b", B.0)] { for l in 0..k { gone(&format!("cradle.lead.{n}{i}.{l}"), leads); } } }
}
/// How a hand lies on the cloth.
const LIES:""")]
