//! The plant as it stands: which machines there are in the house, what runs past them, and where each hands on what it is done with.
//!
//! Nobody writes down that the hanger puts people on the rail and that the rail goes past the valet. It is so because it stands there: the port of a
//! machine (`world::rig::Port`) lies on a track, or on the port of the next one, and a track ends over a hopper or runs into another. Whoever draws a
//! house (`civ::own::well`) has only to put things where they belong, and a test asks whether anything has been left lying about with no way out.

use crate::civ::canvas::Canvas;
use crate::civ::place::Placed;
use crate::civ::track::{How, Track, SHANK};
use crate::civ::ways::Walk;
use crate::world::props::{p, Prop};
use crate::world::rig::{self, Rig};
use glam::{Affine3A, Quat, Vec3};

/// Where something goes from there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum To {
    /// nowhere: it is the end of it
    #[default]
    Nowhere,
    /// on to that track, so many metres along it
    Track(u8, f32),
    /// straight into the hands of that machine
    Stand(u8),
}

/// A machine, and where it stands.
#[derive(Clone)]
pub struct Stand {
    pub rig: &'static Rig,
    pub q: Prop,
    /// from its own space to the world, metres; its own lengths are texels (`Stand::out`)
    pub at: Affine3A,
    /// port by port: where whatever is given away there goes. (By the first of them things come: that stands with the tracks.)
    pub outs: Vec<To>,
}
impl Stand {
    /// A place in the machine, in the world.
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.at.transform_point3(p / 32.0)
    }
    /// And the other way.
    pub fn own(&self, p: Vec3) -> Vec3 {
        self.at.inverse().transform_point3(p) * 32.0
    }
    pub fn port(&self, i: usize) -> Option<Vec3> {
        self.rig.ports.get(i).map(|p| self.out(p.at.into()))
    }
}

/// Where a track goes past a machine that takes things off it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub s: f32,
    /// where whatever it is still busy for waits. On a rail that is there: there is a yoke to keep the place. On a belt it is a step before the first of the places at which anything is
    /// put down there, by this machine or by the one across, or neither of them would ever get rid of what it has in its hands
    pub hold: f32,
    pub stand: u8,
    /// which way whoever hangs there is turned for it
    pub yaw: f32,
}
/// A track, in the world, and what there is along it.
#[derive(Clone, Debug)]
pub struct Line {
    pub t: Track,
    /// in the order one comes to them
    pub stops: Vec<Stop>,
    /// where another track goes off
    pub forks: Vec<(f32, u8)>,
    pub end: To,
}

#[derive(Clone, Default)]
pub struct Floor {
    pub stands: Vec<Stand>,
    pub lines: Vec<Line>,
    /// whatever nobody has found a way for: the test wants to know
    pub loose: Vec<String>,
    /// what of the belts is in one's way (`view::Picture::blocks`)
    pub blocks: Vec<[f32; 6]>,
    /// where one stands who minds a machine: two places to each
    pub beside: Vec<[Vec3; 2]>,
    /// the rail that goes round in the shop, and the one that goes round in the cold room; and the short one by which one gets off that again
    pub shop: Option<u8>,
    pub cold: Option<u8>,
    pub leaves: Option<u8>,
}

/// How far a port may be from the track or the port it belongs to, metres.
const NEAR: f32 = 0.55;

impl Floor {
    pub fn of(house: &Placed) -> Floor {
        let s = &house.stand;
        let turn = -(s.rot as f32) * std::f32::consts::FRAC_PI_2;
        let out = |p: Vec3| { let (x, z) = s.point(p.x, p.z); Vec3::new(x, p.y + s.y as f32, z) };
        let _ = turn;
        let props = house.props();
        let mut f = Floor::with(&props, house.plan.c.tracks.iter().map(|t| t.moved(out)).collect());
        let own = Floor::drawn(&house.plan.c);
        if own.stands.len() == f.stands.len() { f.beside = own.beside.iter().map(|b| b.map(out)).collect() }
        f
    }
    /// The same of a house as it was drawn, wherever that is going to stand; and whoever minds a machine stands where they can get to on foot, round the belts and whatever else there is.
    pub fn drawn(c: &Canvas) -> Floor {
        let mut f = Floor::with(&c.props, c.tracks.clone());
        let k = Walk::among(c, &f.blocks);
        let goes = |p: Vec3| k.near(p.x.floor() as i32, p.y.round() as i32, p.z.floor() as i32);
        f.beside = (0..f.stands.len()).map(|k| [f.side_of(k, 1.0, &goes), f.side_of(k, -1.0, &goes)]).collect();
        f
    }
    /// Out of furniture and tracks, wherever they come from.
    pub fn with(props: &[Prop], tracks: Vec<Track>) -> Floor {
        let mut f = Floor::default();
        for q in props {
            if let Some(r) = rig::of(q.kind).filter(|r| (!r.ports.is_empty() || r.places > 0 || !r.ways.is_empty()) && q.def().tags.contains(&"mill")) {
                let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), Vec3::from(q.pos));
                f.stands.push(Stand { rig: r, q: q.clone(), at, outs: vec![To::Nowhere; r.ports.len()] });
            }
        }
        f.lines = tracks.into_iter().map(|t| Line { t, stops: vec![], forks: vec![], end: To::Nowhere }).collect();
        f.wire();
        f.blocks = super::view::Picture::blocks(&f);
        f.beside = (0..f.stands.len()).map(|k| [f.side_of(k, 1.0, &|_| true), f.side_of(k, -1.0, &|_| true)]).collect();
        f
    }
    /// Where somebody stands who minds one of them: beside it, a little before it, on that side if there is room. `goes`: whether one gets there.
    fn side_of(&self, k: usize, side: f32, goes: &dyn Fn(Vec3) -> bool) -> Vec3 {
        let s = &self.stands[k];
        let [w, _, d] = s.q.def().size;
        // (whoever hangs there comes by right in front: one keeps to the side of that)
        let front = s.rig.ports.first().map_or(-d * 0.5, |p| p.at[2]);
        let at = |x: f32, z: f32| { let p = s.out(Vec3::new(x, 0.0, z)); Vec3::new(p.x, s.at.translation.y, p.z) };
        // (nobody stands on a belt, or in the machine beside it)
        for z in [front - 24.0, front - 38.0, front + 30.0, 0.0, -d * 0.5 - 26.0, d * 0.5 + 12.0] {
            for x in [side * (w * 0.5 + 18.0), -side * (w * 0.5 + 18.0), side * w * 0.3, -side * w * 0.3] {
                let p = at(x, z);
                if (x.abs() > w * 0.5 + 10.0 || z.abs() > d * 0.5 + 10.0) && self.is_clear(p, 0.3) && goes(p) { return p }
            }
        }
        // (then from wherever one can see it, as near to its front as one gets, and rather on that side)
        let mut best: Option<(f32, Vec3)> = None;
        for i in -10..=10 {
            for j in -10..=10 {
                let (x, z) = (i as f32 * 14.0, front + j as f32 * 14.0);
                let far = x.hypot(z - front) + if x * side < 0.0 { 30.0 } else { 0.0 };
                let p = at(x, z);
                if (x.abs() > w * 0.5 + 8.0 || z.abs() > d * 0.5 + 8.0) && best.is_none_or(|b| far < b.0) && self.is_clear(p, 0.3) && goes(p) { best = Some((far, p)) }
            }
        }
        if let Some((_, p)) = best {
            return p;
        }
        at(side * (w * 0.5 + 18.0), (front - 24.0).max(-d * 0.5 - 26.0))
    }
    /// Is there room for somebody to stand there, so thick, with no belt under their feet and nothing that would have them by the sleeve? (Of the walls it knows nothing.)
    pub fn is_clear(&self, p: Vec3, r: f32) -> bool {
        let hits = |b: &[f32; 6]| p.x + r > b[0] && p.x - r < b[3] && p.z + r > b[2] && p.z - r < b[5] && p.y + 1.6 > b[1] && p.y + 0.3 < b[4];
        if self.blocks.iter().any(hits) {
            return false;
        }
        // (as those see it who go round there on foot: nobody walks in between the legs of anything that weighs two tons. `civ::ways`)
        use crate::life::space::{prop_box, solids, stands_there};
        let mut free = true;
        for s in self.stands.iter().filter(|s| stands_there(s.q.kind)) {
            if s.q.def().solid { free &= !hits(&prop_box(&s.q)) } else { solids(&s.q, |b| free &= !hits(&b)) }
        }
        free
    }
    /// (Whoever is on the rail hangs with the end of the neck at one of two heights, and everything else is lower, or falls, or lies between them.)
    fn by_rail(p: &rig::Port) -> bool {
        p.way[1] == 0.0 && ((p.at[1] - 90.0).abs() < 7.0 || (p.at[1] - 140.0).abs() < 7.0)
    }
    /// The nearest track to a port, if any is near enough: which, how far along.
    fn track_at(&self, p: Vec3, rail: bool) -> Option<(usize, f32)> {
        let p = if rail { p + Vec3::Y * SHANK } else { p };
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, l) in self.lines.iter().enumerate().filter(|(_, l)| (l.t.how == How::Rail) == rail) {
            let (s, off) = l.t.near(p);
            if off < NEAR && best.is_none_or(|b| off < b.2) {
                best = Some((i, s, off));
            }
        }
        best.map(|b| (b.0, b.1))
    }
    fn wire(&mut self) {
        // ---- from machine to machine, and from machine to track
        // (nobody stops at the points: they lie in the rail, and are looked for by themselves further down)
        for i in 0..self.stands.len() {
            if self.stands[i].q.kind == p::RAIL_FORK { continue }
            for (k, port) in self.stands[i].rig.ports.iter().enumerate() {
                let here = self.stands[i].out(port.at.into());
                let rail = Floor::by_rail(port);
                if k == 0 {
                    // (there may be more than one that ends there; and the nearest that goes by)
                    let p = if rail { here + Vec3::Y * SHANK } else { here };
                    let yaw = self.stands[i].q.yaw;
                    let mut by: Option<(usize, f32, f32)> = None;
                    for (t, l) in self.lines.iter_mut().enumerate().filter(|(_, l)| (l.t.how == How::Rail) == rail) {
                        let (s, off) = l.t.near(p);
                        if off >= NEAR { continue }
                        if !l.t.round && s > l.t.long() - 0.3 { l.end = To::Stand(i as u8) } else if by.is_none_or(|b| off < b.2) { by = Some((t, s, off)) }
                    }
                    if let Some((t, s, _)) = by { self.lines[t].stops.push(Stop { s, hold: s, stand: i as u8, yaw }) }
                    continue;
                }
                let at = self.track_at(here, rail);
                let next = (0..self.stands.len()).filter(|o| *o != i).find(|o| self.stands[*o].port(0).is_some_and(|p| (p - here).length() < NEAR));
                self.stands[i].outs[k] = match (next, at) {
                    // (two of them stand on either side of one belt, and each would wait for ever for the other to have its hands free)
                    (Some(_), Some((t, s))) if self.lines[t].t.how != How::Chute => To::Track(t as u8, s),
                    (Some(o), _) => To::Stand(o as u8),
                    (_, Some((t, s))) => To::Track(t as u8, s),
                    _ => To::Nowhere,
                };
                if self.stands[i].outs[k] == To::Nowhere {
                    self.loose.push(format!("port {k} of {} at {here:.1}", self.stands[i].rig.calls));
                }
            }
        }
        // ---- from track to track
        for i in 0..self.lines.len() {
            if self.lines[i].t.round {
                continue;
            }
            let (from, to) = (self.lines[i].t.at(0.0).0, self.lines[i].t.at(1e9).0);
            let near = |p: Vec3, me: usize, f: &Floor| f.lines.iter().enumerate().filter(|(k, l)| *k != me && (l.t.how == How::Rail) == (f.lines[me].t.how == How::Rail)).filter_map(|(k, l)| { let (s, off) = l.t.near(p); (off < NEAR).then_some((k, s, off)) }).min_by(|a, b| a.2.total_cmp(&b.2)).map(|b| (b.0, b.1));
            // (nothing is gained by going over to another one just where that ends)
            let on = |p: Vec3, me: usize, f: &Floor| f.lines.iter().enumerate().filter(|(k, l)| *k != me && (l.t.how == How::Rail) == (f.lines[me].t.how == How::Rail)).filter_map(|(k, l)| { let (s, off) = l.t.near(p); (off < NEAR && (l.t.round || s < l.t.long() - 0.3)).then_some((k, s, off)) }).min_by(|a, b| a.2.total_cmp(&b.2)).map(|b| (b.0, b.1));
            if self.lines[i].end == To::Nowhere {
                if let Some((k, s)) = on(to, i, self) {
                    self.lines[i].end = To::Track(k as u8, s);
                } else if self.lines[i].t.how == How::Rail {
                    // (a rail that ends over a shaft lets go of them there)
                    let under = |l: &Line| { let p = l.t.at(0.0).0; l.t.how == How::Chute && (p.x - to.x).hypot(p.z - to.z) < 0.8 && (0.0..4.5).contains(&(to.y - p.y)) };
                    if let Some(k) = self.lines.iter().position(under) { self.lines[i].end = To::Track(k as u8, 0.0) }
                }
            }
            // (it goes off another one where it begins, unless it begins where that one ends)
            if let Some((k, s)) = near(from, i, self).filter(|(k, s)| self.lines[*k].t.round || *s < self.lines[*k].t.long() - 0.3) {
                self.lines[k].forks.push((s, i as u8));
            }
        }
        for l in &mut self.lines {
            l.stops.sort_by(|a, b| a.s.total_cmp(&b.s));
            l.forks.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        // ---- one of those that go round is upstairs, in the light, and the other is not
        let mut round: Vec<(usize, f32)> = self.lines.iter().enumerate().filter(|(_, l)| l.t.round && l.t.how == How::Rail).map(|(i, l)| (i, l.t.at(0.0).0.y)).collect();
        round.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.shop = round.first().map(|q| q.0 as u8);
        self.cold = round.get(1).map(|q| q.0 as u8);
        self.leaves = self.cold.and_then(|k| self.lines[k as usize].forks.first()).map(|q| q.1);
        // ---- where one waits
        for (i, l) in self.lines.iter_mut().enumerate().filter(|(_, l)| l.t.how != How::Rail) {
            let mut v: Vec<f32> = l.stops.iter().map(|q| q.s).collect();
            v.extend(self.stands.iter().flat_map(|s| &s.outs).filter_map(|o| match o { To::Track(t, s) if *t as usize == i => Some(*s), _ => None }));
            for q in &mut l.stops {
                let mut first = q.s;
                while let Some(s) = v.iter().copied().filter(|s| *s < first - 1e-3 && first - *s < 1.2).min_by(f32::total_cmp) { first = s }
                q.hold = (first - super::run::BELT_GAP).max(0.0);
            }
        }
        // ---- do the points lie where one goes off another, and the way round that these two go?
        for s in self.stands.iter().filter(|s| s.q.kind == p::RAIL_FORK) {
            let at = |i: usize| s.port(i).unwrap_or(s.at.translation.into());
            // (in at the one end; and out at the other, or at the side)
            let fits = self.lines.iter().any(|l| {
                let (a, b) = (l.t.near(at(0)), l.t.near(at(1)));
                a.1 < 0.15 && b.1 < 0.15 && a.0 < b.0 && l.forks.iter().any(|q| (l.t.at(q.0).0 - at(0)).length() < 0.4 && self.lines[q.1 as usize].t.near(at(2)).1 < 0.3)
            });
            if !fits {
                let forks: Vec<String> = self.lines.iter().flat_map(|l| l.forks.iter().map(|q| format!("{:.1}", l.t.at(q.0).0))).collect();
                self.loose.push(format!("the points lie at {:.1}, out to {:.1} and {:.1}; one rail goes off another at {}", at(0), at(1), at(2), forks.join(", ")));
            }
        }
        // ---- does anything fall off the end of something?
        for i in 0..self.lines.len() {
            let l = &self.lines[i];
            let used = self.stands.iter().any(|s| s.outs.iter().any(|o| matches!(o, To::Track(t, _) if *t as usize == i))) || self.lines.iter().any(|o| matches!(o.end, To::Track(t, _) if t as usize == i));
            if used && !l.t.round && l.end == To::Nowhere && matches!(l.t.how, How::Belt | How::Chute) {
                self.loose.push(format!("track {i} ({:?}) ends in the air at {:.1}", l.t.how, l.t.at(1e9).0));
            }
        }
        // ---- does everything that is waited for ever come?
        for (i, s) in self.stands.iter().enumerate().filter(|s| !s.1.rig.ports.is_empty() && !s.1.rig.ways.is_empty() && s.1.q.kind != p::RAIL_FORK) {
            let fed = self.lines.iter().any(|l| l.end == To::Stand(i as u8) || l.stops.iter().any(|t| t.stand == i as u8)) || self.stands.iter().any(|o| o.outs.contains(&To::Stand(i as u8)));
            if !fed {
                self.loose.push(format!("nothing comes to {}", s.rig.calls));
            }
        }
    }
    /// The first machine of that kind, or the next after `from`.
    pub fn find(&self, kind: u16) -> Option<usize> {
        self.stands.iter().position(|s| s.q.kind == kind)
    }
    pub fn all(&self, kind: u16) -> impl Iterator<Item = usize> + '_ {
        self.stands.iter().enumerate().filter(move |s| s.1.q.kind == kind).map(|s| s.0)
    }
}
