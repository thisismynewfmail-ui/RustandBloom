//! The plant as it stands: which machines there are in the house, what runs past them, and where each hands on what it is done with.
//!
//! Nobody writes down that the hanger puts people on the rail and that the rail goes past the valet. It is so because it stands there: the port of a
//! machine (`world::rig::Port`) lies on a track, or on the port of the next one, and a track ends over a hopper or runs into another. Whoever draws a
//! house (`civ::own::well`) has only to put things where they belong, and a test asks whether anything has been left lying about with no way out.

use crate::civ::place::Placed;
use crate::civ::track::{How, Track, SHANK};
use crate::world::props::Prop;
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
        Floor::with(&props, house.plan.c.tracks.iter().map(|t| t.moved(out)).collect())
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
        f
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
        for i in 0..self.stands.len() {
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
                    if let Some((t, s, _)) = by { self.lines[t].stops.push(Stop { s, stand: i as u8, yaw }) }
                    continue;
                }
                let at = self.track_at(here, rail);
                let next = (0..self.stands.len()).filter(|o| *o != i).find(|o| self.stands[*o].port(0).is_some_and(|p| (p - here).length() < NEAR));
                self.stands[i].outs[k] = match (next, at) {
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
        // ---- does everything that is waited for ever come?
        for (i, s) in self.stands.iter().enumerate().filter(|s| !s.1.rig.ports.is_empty() && !s.1.rig.ways.is_empty()) {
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
