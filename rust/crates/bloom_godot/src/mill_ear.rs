//! What is heard of the machines, on its way to the scripts (`godot/scripts/mill_noise.gd`); and one machine that is only heard, with nothing drawn at all, to try out how it
//! sounds (`godot/scripts/studio_noise.gd`).

use crate::conv;
use bloom_core::sound::arms::mill;
use bloom_mill::check;
use bloom_mill::heard::{self, Ear, Heard, Hums, Sight};
use bloom_mill::rig::Rig;
use bloom_mill::score::Score;
use bloom_mill::station::{self, Job, Make, Spec};
use godot::prelude::*;

/// As the scripts want it: `[[name, at, loud, pitch], ..]` of what has happened, `[[key, name, at, loud, pitch], ..]` of what goes on, and the names of what is
/// going to be wanted soon.
pub fn told(heard: &[Heard], hums: &[Hums], soon: &[&'static str]) -> VarArray {
    let once: VarArray = heard.iter().map(|(n, at, loud, pitch)| varray![*n, conv::v3(*at), *loud, *pitch].to_variant()).collect();
    let on: VarArray = hums.iter().map(|(key, n, at, loud, pitch)| varray![*key as i64, *n, conv::v3(*at), *loud, *pitch].to_variant()).collect();
    let soon: PackedStringArray = soon.iter().map(|n| GString::from(*n)).collect();
    varray![&once, &on, &soon]
}

/// One machine, and an ear to it.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
pub struct MillEar {
    base: Base<RefCounted>,
    is: Option<(&'static Make, Spec, Rig, Score)>,
    ear: Ear,
}
#[godot_api]
impl MillEar {
    /// Every sound there is, once and going on: what the mill's own list has.
    #[func]
    fn all() -> PackedStringArray {
        mill::all().iter().map(GString::from).collect()
    }
    /// Everything that a machine of that make may ever ask for: to be made before it begins.
    #[func]
    fn names(id: GString) -> PackedStringArray {
        station::by_id(&id.to_string()).map(|m| heard::names(m, &Spec { long: 6.0, ..Default::default() })).unwrap_or_default().into_iter().map(GString::from).collect()
    }
    /// Set one up, with the words of `MillShow::set_up`. Says how long it takes.
    #[func]
    fn set_up(&mut self, id: GString, o: VarDictionary) -> f32 {
        let n = |k: &str, d: f32| o.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
        let Some(make) = station::by_id(&id.to_string()) else { return 0.0 };
        let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
        let rig = make.bones(&spec);
        let job = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: n("tall", 1.65), grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), ..Default::default() };
        let score = (make.score)(&rig, &spec, &job);
        self.ear = Ear::default();
        let long = score.long;
        self.is = Some((make, spec, rig, score));
        long
    }
    /// What is heard of it between two moments of its score, `dt` seconds after one listened last, while it runs at `rate`; it stands at `at`.
    #[func]
    fn listen(&mut self, from: f32, to: f32, dt: f32, rate: f32, at: Transform3D, key: i64) -> VarArray {
        let Some((make, spec, rig, score)) = &self.is else { return told(&[], &[], &[]) };
        let fig = bloom_mill::body::Figure::new(1.65);
        let (pose, frame, who) = check::moment(make, spec, rig, Some(score), &fig, to);
        let (mut heard, mut hums) = (vec![], vec![]);
        self.ear.listen(&Sight { id: make.id, rig, score: Some(score), pose: &pose, frame: &frame, who: &who, at: &conv::af(&at) }, from, to, dt, rate, (key as u64) << 8, &mut heard, &mut hums);
        told(&heard, &hums, &std::mem::take(&mut self.ear.soon))
    }
}
