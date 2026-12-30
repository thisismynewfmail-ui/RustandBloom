P=[
("""    Hung(Option<Box<Drawn>>, Arc<Rig>, Vec<Affine3A>, Affine3A),
}""","""    Hung(Option<Box<Drawn>>, Arc<Rig>, Vec<Affine3A>, Affine3A),
    /// somebody who hangs in one and has never had a doll: how they hang there is worked out for this (`great_far.rs`)
    Due(Box<Due>),
}"""),
("""fn seen(l: Look, frame: &mut Option<(Arc<Rig>, Arc<Canvas>)>) -> Seen {
    match l {""","""fn seen(l: Look, frame: &mut Option<(Arc<Rig>, Arc<Canvas>)>, plain: &mut [Option<Frame>; 2]) -> Seen {
    match l {
        Look::Due(q) => {
            let f = plain[q.black as usize & 1].get_or_insert_with(|| Frame::of(q.black));
            let who = q.is.make.filter(|k| k.on).map(|k| (k.class, k.model));
            let Some((a, node)) = great_far::hangs(&q, f) else { return Seen { parts: vec![], root: Affine3A::IDENTITY, looks: None } };
            let (rig, bones) = (f.rig.clone(), f.bones.clone());
            seen(Look::Hung(Some(Box::new((q.mesh, a.frames.clone(), a.face, node, who))), rig, bones, Affine3A::IDENTITY), frame, plain)
        }"""),
("""        let mut frame = None;
        while let Ok(j) = rx.recv() {
            let v: Vec<Seen> = j.v.into_iter().map(|l| seen(l.1, &mut frame)).collect();""","""        let (mut frame, mut plain) = (None, [None, None]);
        while let Ok(j) = rx.recv() {
            let v: Vec<Seen> = j.v.into_iter().map(|l| seen(l.1, &mut frame, &mut plain)).collect();"""),
("""/// The same for whoever hangs in a frame, and for the frame (""","""/// Somebody who hangs in a frame and has no doll: what there is of them already. `black`: the look of the house.
pub fn as_due(cast: &Cast, id: Id, black: u8) -> Option<Look> {
    let (look, mesh, is) = cast.made(id)?;
    Some(Look::Due(Box::new(Due { mesh: mesh.clone(), look: look.clone(), is: is.clone(), black })))
}
/// The same for whoever hangs in a frame, and for the frame ("""),
("""use crate::cast::Cast;
""","""use crate::cast::Cast;
use crate::great_far::{self, Due, Frame};
"""),
]
