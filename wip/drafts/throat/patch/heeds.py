# a part that goes by where somebody is: rig.rs works it out, score.rs says when
import sys
root = sys.argv[1]
def edit(path, pairs):
    p = root + '/src/' + path
    s = open(p).read(); was = s
    for mark, old, new in pairs:
        if mark in s: continue
        assert s.count(old) == 1, (path, mark, s.count(old))
        s = s.replace(old, new)
    if s != was: open(p, 'w').write(s); print('changed', path)
    else: print('nothing to do in', path)
edit('rig.rs', [
 ('pub struct Heeds {',
  "/// What somebody wants of every part.\n",
  """/// A part that goes by where somebody is, or something: it turns about its own upright axis until its front (-z) looks there, or leans out over it (about x, its head
/// towards its front), the more the nearer before it that place is. Laid over whatever else moves it.
#[derive(Clone, Copy, Debug)]
pub struct Heeds {
    pub bone: Id,
    pub from: Spot,
    pub to: Spot,
    pub mix: f32,
    /// so many degrees at most, to either side; and so many when that place is straight before it
    pub turns: f32,
    pub leans: f32,
    /// how much it minds, 0 .. 1
    pub much: f32,
}

/// What somebody wants of every part.
"""),
 ('    pub heeds: Vec<Heeds>,\n    /// how fast it is running',
  "    pub things: Vec<Rests>,\n    /// how fast it is running",
  "    pub things: Vec<Rests>,\n    pub heeds: Vec<Heeds>,\n    /// how fast it is running"),
 ('things: vec![], heeds: vec![], rate: 0.0',
  "things: vec![], rate: 0.0", "things: vec![], heeds: vec![], rate: 0.0"),
 ('let own = |i: usize| self.heeded(',
  "                Role::Plain => out.bones[i] = out.bones[b.on as usize] * b.rest * own(i),\n",
  "                Role::Plain => { let on = out.bones[b.on as usize] * b.rest; out.bones[i] = on * self.heeded(i, on, p, who, &out.bones) * own(i); }\n") if False else
 ('self.heeded(i, on, p, who, &out.bones)',
  "                Role::Plain => out.bones[i] = out.bones[b.on as usize] * b.rest * own(i),\n",
  "                Role::Plain => { let on = out.bones[b.on as usize] * b.rest; out.bones[i] = on * self.heeded(i, on, p, who, &out.bones) * own(i); }\n"),
 ('fn heeded(&self',
  "    /// The place and the directions of a spot, as far as the parts are known by now.\n",
  """    /// How a part turns or leans because of where somebody is.
    fn heeded(&self, i: usize, on: Affine3A, p: &Pose, who: &[Body], bones: &[Affine3A]) -> Affine3A {
        let mut q = Quat::IDENTITY;
        for h in p.heeds.iter().filter(|h| h.bone as usize == i && h.much > 0.0) {
            let at = |s: Spot| Vec3::from(self.frame(s, p, who, bones, 0).translation);
            let to = on.inverse().transform_point3(at(h.from).lerp(at(h.to), h.mix));
            let flat = to.x.hypot(to.z);
            // (whoever stands right under it is before it on no side)
            let near = (flat / 0.5).min(1.0) * h.much;
            q *= Quat::from_rotation_y((-to.x).atan2(-to.z).clamp(-h.turns.to_radians(), h.turns.to_radians()) * near);
            let c = (-to.z / flat.max(1e-3)).max(0.0);
            q *= Quat::from_rotation_x(-(h.leans * c * c * near).to_radians());
        }
        Affine3A::from_quat(q)
    }
    /// The place and the directions of a spot, as far as the parts are known by now.
"""),
])
edit('score.rs', [
 ('struct HeedPart {',
  "/// What a chamber does with whoever is in it.\n",
  "/// A part that minds where something is ([`Heeds`]).\n#[derive(Clone, Debug)]\nstruct HeedPart {\n    bone: Id,\n    turns: f32,\n    leans: f32,\n    to: Vec<Key<Spot>>,\n    much: Track,\n}\n/// What a chamber does with whoever is in it.\n"),
 ('    heeds: Vec<HeedPart>,\n    arms:', "    lamps: Vec<(usize, Track)>,\n    arms: Vec<ArmPart>,\n", "    lamps: Vec<(usize, Track)>,\n    heeds: Vec<HeedPart>,\n    arms: Vec<ArmPart>,\n"),
 ('lamps: vec![], heeds: vec![],', "lamps: vec![], arms:", "lamps: vec![], heeds: vec![], arms:"),
 ('use crate::rig::{Frame, Heeds,', "use crate::rig::{Frame, Pose, Reach, Rests, Rig, Spot, Way};", "use crate::rig::{Frame, Heeds, Pose, Reach, Rests, Rig, Spot, Way};"),
 ('pub fn heeds(&mut self',
  "    // ------------------------------------------------------------- arms\n\n    pub fn hand(",
  """    /// From `t` on a part minds where that is, and does so fully `long` later: it turns there about its own upright axis, `turns` degrees at most, and leans out by `leans` when it
    /// is straight before it. `None`: it minds nothing any more. The part may be moved otherwise as well.
    pub fn heeds(&mut self, b: Id, t: f32, long: f32, to: Option<Spot>, turns: f32, leans: f32) {
        let i = self.heeds.iter().position(|h| h.bone == b && h.turns == turns && h.leans == leans).unwrap_or_else(|| { self.heeds.push(HeedPart { bone: b, turns, leans, to: vec![], much: Track::default() }); self.heeds.len() - 1 });
        let h = &mut self.heeds[i];
        if let Some(at) = to {
            if let Some(v) = h.to.last().map(|k| k.v) { h.to.push(Key { t, v, e: Ease::Line }); }
            h.to.push(Key { t: t + if h.to.is_empty() { 0.0 } else { long.max(0.01) }, v: at, e: Ease::Soft });
        }
        h.much.go(t, long, if to.is_some() { 1.0 } else { 0.0 }, Ease::Soft);
        self.until(t + long);
    }

    // ------------------------------------------------------------- arms

    pub fn hand("""),
 ('p.heeds.push(Heeds {',
  "        for (i, a) in self.arms.iter().enumerate() {\n            if a.tip.len() < 2 && a.way.len() < 2 {\n",
  """        for h in self.heeds.iter().filter(|h| !h.to.is_empty()) {
            let k = h.to.partition_point(|k| k.t <= t).max(1);
            let (a, b) = (&h.to[k - 1], h.to.get(k).unwrap_or(&h.to[k - 1]));
            p.heeds.push(Heeds { bone: h.bone, from: a.v, to: b.v, mix: if b.t > a.t { b.e.at((t - a.t) / (b.t - a.t)) } else { 1.0 }, turns: h.turns, leans: h.leans, much: h.much.at(t) });
        }
        for (i, a) in self.arms.iter().enumerate() {
            if a.tip.len() < 2 && a.way.len() < 2 {
"""),
])
