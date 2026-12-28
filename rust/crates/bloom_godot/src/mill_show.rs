//! For the studio (`godot/scripts/studio_mill.gd`): one machine by itself, with nothing round it but a few lamps, at any moment of what it does.

use crate::conv;
use crate::mill::{Floor, Kind};
use crate::mill_air::{Air, Bare, Works};
use bloom_mill::station::{self, Now, Spec};
use glam::{Affine3A, Vec3};
use godot::prelude::*;

/// One machine by itself.
#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct MillShow {
    base: Base<Node3D>,
    floor: Floor,
    kind: Option<Kind>,
    score: Option<bloom_mill::score::Score>,
    lights: Vec<(Vec3, [f32; 3], f32)>,
    /// what it sprays, drips and lights up
    air: Air,
}
#[godot_api]
impl MillShow {
    /// Every make there is, by the names they are saved by.
    #[func]
    fn makes() -> PackedStringArray {
        station::ALL.iter().map(|m| GString::from(m.id)).collect()
    }
    /// Set one up: `{variant, house, long, option, seed, has, tall, grade, cruel, fight, much, idle}`. Says how long it takes.
    #[func]
    fn set_up(&mut self, id: GString, o: VarDictionary) -> f32 {
        let n = |k: &str, d: f32| o.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
        let Some(make) = station::by_id(&id.to_string()) else { return 0.0 };
        let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
        let kind = Kind::of(make.id, &spec);
        let mut me = self.base().clone().upcast::<Node3D>();
        self.floor.keep(|_| false);
        self.floor.put(1, kind, Affine3A::IDENTITY, &mut me, true);
        self.kind = Some(kind);
        let Some(rig) = self.floor.rig(1) else { return 0.0 };
        let job = station::Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: n("tall", 1.65), grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), ..Default::default() };
        self.score = (n("idle", 0.0) < 0.5).then(|| (make.score)(&rig, &spec, &job));
        self.score.as_ref().map_or(6.0, |s| s.long)
    }
    /// Light as a hall has it: from here, so bright in each colour, fading so far.
    #[func]
    fn lamp(&mut self, at: Vector3, hue: Color, far: f32) {
        self.lights.push((conv::g3(at), [hue.r, hue.g, hue.b], far));
        let l = self.lights.clone();
        self.floor.light(1, &mut |p| {
            let mut c = [0.0f32; 4];
            for (at, rgb, far) in &l {
                let k = (1.0 - (*at - p).abs().element_sum() / far).max(0.0);
                (0..3).for_each(|i| c[i] = c[i].max(rgb[i] * k));
            }
            c
        });
    }
    /// It stands in the works: by the light of a furnace that everything answers to, in air that is full of soot (`Works::bay`). For one of those that are shown, and
    /// it does for all of them.
    #[func]
    fn hall(&mut self) {
        let o = conv::g3(self.base().get_global_transform().origin);
        self.air.house(Some(Works::bay(o)));
    }
    /// How it is so many seconds into it.
    #[func]
    fn moment(&mut self, t: f32) {
        let (Some(kind), Some(rig)) = (self.kind, self.floor.rig(1)) else { return };
        let Some(make) = station::by_id(kind.make) else { return };
        let spec = kind.spec();
        let mut p = rig.still();
        (p.now, p.rate) = (t, 1.0);
        (make.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: self.score.as_ref().map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.3, awake: 1.0, seed: 1, ..Default::default() });
        if let Some(s) = &self.score {
            s.pose(&mut p, t);
        }
        let fig = bloom_mill::body::Figure::new(1.65);
        let mut who = vec![];
        let mut f = rig.solve(&p, &who);
        for _ in 0..3 {
            who = self.score.as_ref().map(|s| s.held(&rig, &p, &f, &who, t)).unwrap_or_default().iter().map(|h| fig.pose(h, t)).collect();
            f = rig.solve(&p, &who);
        }
        self.floor.pose(1, &p, &f);
        self.floor.flush();
        self.sprays(kind, &rig, t);
    }
}
impl MillShow {
    /// Everything that is in the air at that moment, and what flashes: one call to `Air::moment`, with a way to know how it all stood a moment ago.
    fn sprays(&mut self, kind: Kind, rig: &bloom_mill::rig::Rig, t: f32) {
        let Some(make) = station::by_id(kind.make) else { return };
        let (spec, score, fig) = (kind.spec(), self.score.as_ref(), bloom_mill::body::Figure::new(1.65));
        let at = conv::af(&self.base().get_global_transform());
        let mut me = self.base().clone().upcast::<Node3D>();
        let cell = self.lights.iter().fold([0.0f32; 3], |c, l| [0, 1, 2].map(|i| c[i] + l.1[i] * 0.22)).map(|v| (v.min(1.0) * 15.0) as u32);
        self.air.alone = true;
        self.air.begin(0.0, Vec3::from(at.translation) + Vec3::Y * 1.8, 2, false);
        self.air.moment(&mut me, 1, rig, score, at, t, &mut |t| {
            let mut p = rig.still();
            (p.now, p.rate) = (t, 1.0);
            (make.habit)(rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: score.map(|_| t), seed: 1, awake: 1.0, ..Default::default() });
            if let Some(s) = score { s.pose(&mut p, t); }
            let (mut f, mut who) = (rig.solve(&p, &[]), vec![]);
            for _ in 0..2 {
                who = score.map(|s| s.held(rig, &p, &f, &who, t)).unwrap_or_default().iter().map(|h| fig.pose(h, t)).collect();
                f = rig.solve(&p, &who);
            }
            (p, f, who)
        }, &mut Bare(at.translation.y, cell[0] << 8 | cell[1] << 4 | cell[2]));
    }
}
