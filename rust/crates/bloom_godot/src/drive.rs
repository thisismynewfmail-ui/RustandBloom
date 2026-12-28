//! Riding, driving and rowing, as the scripts see them: what hands and feet do, what there is to
//! hear, and all there is to know about whatever stands nearest.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::life::drive::road::Cell;
use bloom_core::life::drive::{lane, make_of, right, Make, Power, Side, Vehicle, Vid};
use bloom_core::life::hands::Verb;
use bloom_core::life::live::yaw_of;
use bloom_core::life::person::PLAYER;
use glam::{Vec2, Vec3};
use godot::prelude::*;

/// Faster than this nobody gets out by choice, metres a second.
const LEAP: f32 = 7.0;

fn sort(p: Power) -> &'static str {
    match p {
        Power::Legs => "legs",
        Power::Hands => "hands",
        Power::Beast => "beast",
        Power::Oars => "oars",
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// First thing in every frame, before anybody asks where the player is.
    #[func]
    fn carry_on(&mut self, dt: f32) {
        if self.play.ride.is_some() {
            let still = self.cast.as_ref().is_some_and(|c| c.frozen);
            self.yard.carry(if still { 0.0 } else { dt });
        }
    }
    /// Hands and feet of whoever has the reins, the bars or the oars. A key is down or it is up; a
    /// hand is not.
    #[func]
    fn player_drive(&mut self, dt: f32, go: f32, turn: f32, hold: bool) {
        let v = self.play.ride.and_then(|r| self.yard.shape(r.0)).map_or(0.0, |s| s.vel.length());
        let q = &mut self.play.drive;
        let to = |a: f32, b: f32, up: f32, down: f32| {
            let r = if b == 0.0 || a * b < 0.0 { down } else { up };
            a + (b - a).clamp(-r * dt, r * dt)
        };
        q.0 = to(q.0, go.clamp(-1.0, 1.0), if go < 0.0 { 4.5 } else { 2.6 }, 6.0);
        // the faster it goes the more carefully it is turned
        q.1 = to(q.1, turn.clamp(-1.0, 1.0), 3.4 / (1.0 + v * 0.055), 4.6);
        q.2 = hold;
    }

    /// Out. Says where one stands then, or why not.
    #[func]
    fn player_leave(&mut self) -> VarDictionary {
        let Some(sim) = self.sim.clone().filter(|_| self.play.ride.is_some()) else { return VarDictionary::new() };
        let speed = self.play.vel.length();
        if speed > LEAP {
            return vdict! { "say" => "Not at this speed." };
        }
        let Some(at) = sim.stage.lock().you_out() else { return vdict! { "say" => "There is no room to get down here." } };
        let q = &mut self.play;
        (q.ride, q.left) = (None, 0.4);
        q.pos = at;
        q.vel = if speed > 2.5 { q.vel * 0.4 } else { Vec3::ZERO };
        q.eye = at + Vec3::Y * q.tall * 0.925;
        self.yard.mine = 0;
        vdict! { "out" => conv::v3(at) }
    }
    #[func]
    fn player_bell(&self) {
        self.stage(|st| st.your_bell());
    }
    /// The lantern, lit or put out. Something to say about it, now and then.
    #[func]
    fn player_lantern(&self) -> GString {
        self.stage(|st| st.your_lantern()).flatten().unwrap_or_default().into()
    }

    /// What one sits in, or walks in front of: nothing on foot. The lengths are for the eye behind.
    #[func]
    fn aboard(&self) -> VarDictionary {
        let Some((id, seat)) = self.play.ride else { return VarDictionary::new() };
        let Some(s) = self.yard.shape(id) else { return VarDictionary::new() };
        let spec = s.dress.make.spec();
        vdict! {
            "id" => id as i64, "name" => spec.name, "sort" => sort(spec.power), "seat" => seat as i64, "speed" => s.vel.length(), "top" => spec.top[0], "lit" => s.lit, "leans" => spec.leans(),
            "tall" => spec.half().y, "long" => spec.half().z + spec.fore(),
        }
    }

    /// The middle of what one sits in, on screen: for the eye behind it.
    #[func]
    fn aboard_at(&self) -> Vector3 {
        self.play.ride.and_then(|r| self.yard.stands(r.0)).map_or(conv::v3(self.play.pos), conv::v3)
    }

    /// Everything on wheels that can be heard from here, loudest first, and each of its sounds:
    /// which, at what pitch, how loud.
    #[func]
    fn rolling(&self, ear: Vector3) -> VarArray {
        let mine = self.play.ride.map_or(0, |r| r.0);
        self.yard
            .heard(conv::g3(ear))
            .into_iter()
            .take(9)
            .map(|h| {
                // (what one sits on one hears less of)
                let mine = h.id == mine;
                let v: VarArray = h.v.iter().map(|(n, p, l)| varray![*n, *p, *l * if mine { 0.42 } else { 1.0 }].to_variant()).collect();
                vdict! { "id" => h.id as i64, "at" => conv::v3(h.at), "sounds" => &v }.to_variant()
            })
            // (and whatever runs in a plant, the loudest of it: the engines of a place like that carry farther than a cart does)
            .chain(self.mills.loudest(conv::g3(ear)).into_iter().map(|h| vdict! { "id" => h.id as i64, "at" => conv::v3(h.at), "sounds" => &varray![&varray![h.name, h.pitch, h.loud]], "wide" => 9.0 }.to_variant()))
            .collect()
    }

    /// The nearest to a point, of one sort (`bicycle`, `cart`..) or of any: what it is, where, and where
    /// one would stand to get on.
    #[func]
    fn wheels_near(&self, at: Vector3, kind: GString) -> VarDictionary {
        let Some(s) = self.yard.nearest(conv::g3(at), &kind.to_string()) else { return VarDictionary::new() };
        let spec = s.dress.make.spec();
        let seat = spec.seats[0];
        // (between the shafts there is nothing to point at: the nearest bit of the cart)
        let z = seat.at[2].clamp(spec.hull[0][2] + 4.0, spec.hull[0][5] - 4.0) / 32.0;
        let q = glam::Quat::from_rotation_y(s.yaw);
        let out = q * Vec3::X * if seat.at[0] > 0.0 { 1.0 } else { -1.0 };
        let sill = s.pos + q * Vec3::new(seat.at[0] / 32.0, 0.0, z);
        vdict! {
            "id" => s.id as i64, "name" => spec.name, "at" => conv::v3(s.pos), "yaw" => s.yaw, "out" => conv::v3(out), "door" => conv::v3(s.pos + q * Vec3::new(0.0, 0.0, z) + out * (spec.half().x + 0.6)),
            "sill" => conv::v3(Vec3::new(sill.x, s.pos.y + spec.half().y * 0.5, sill.z)), "speed" => s.vel.length(), "sort" => sort(spec.power), "crewed" => !s.still,
        }
    }

    /// The nearest stretch of street at least so wide: a point in its lane, and which way that goes.
    #[func]
    fn road_near(&self, at: Vector3, wide: f32) -> VarDictionary {
        let p = Vec2::new(at.x, at.z);
        self.stage(|st| {
            let land = st.soc.land.clone();
            let t = land.towns.iter().min_by(|a, b| { let d = |t: &bloom_core::civ::town::Town| Vec2::new((t.x0 + t.n / 2) as f32 - p.x, (t.z0 + t.n / 2) as f32 - p.y).length(); d(a).total_cmp(&d(b)) })?;
            let net = st.soc.fleet.roads(&land, t.place);
            let best = net.links.iter().filter(|l| l.half * 2.0 >= wide && l.half < 20.0).map(|l| {
                let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]);
                let d = b - a;
                let u = ((p - a).dot(d) / d.length_squared().max(0.01)).clamp(0.12, 0.88);
                (a + d * u, d.normalize_or(Vec2::NEG_Y), l.half)
            });
            let (q, d, half) = best.min_by(|a, b| (a.0 - p).length_squared().total_cmp(&(b.0 - p).length_squared()))?;
            let q = q + right(d) * lane(half) * if net.left { -1.0 } else { 1.0 };
            let y = Cell::at(t, q).map_or(at.y, |c| c.h2 as f32 * 0.5 + 1.0);
            Some(vdict! { "at" => Vector3::new(q.x, y, q.y), "yaw" => yaw_of(Vec3::new(d.x, 0.0, d.y)), "wide" => half * 2.0 })
        })
        .flatten()
        .unwrap_or_default()
    }

    /// Put one down here for the player: a make by its name, or `like` for whatever people of that country and
    /// means would have. For the drill, for pictures, and for the gardener.
    #[func]
    fn loose_wheels(&self, make: GString, at: Vector3, yaw: f32, culture: i64, tier: i64, seed: i64) -> i64 {
        let name = make.to_string().replace('_', " ");
        self.stage(|st| {
            let make = Make::ALL.iter().copied().find(|m| m.spec().name == name).unwrap_or_else(|| make_of(bloom_core::world::props::p::CART, culture as u8, tier as u8, seed as u32));
            let mut v = Vehicle::new(0, make, culture as u8, tier.clamp(0, 4) as u8, seed as u32, conv::g3(at), yaw);
            (v.id, v.owner, v.touched) = (st.soc.fleet.number(), PLAYER, true);
            st.soc.fleet.put(v) as i64
        })
        .unwrap_or(0)
    }
    /// Straight into a seat of one of them, or something to say about it.
    #[func]
    fn climb_in(&self, id: i64, seat: i64) -> bool {
        self.stage(|st| {
            st.with_vehicle(Verb::Mount, id as Vid, Side::Seat(seat as u8));
            st.ridden().is_some()
        })
        .unwrap_or(false)
    }

    /// Everything about the nearest one, for F7: a heading, then lines of two halves.
    #[func]
    fn all_about(&self, at: Vector3) -> VarDictionary {
        let Some(id) = self.play.ride.map(|r| r.0).or_else(|| self.yard.nearest(conv::g3(at), "").map(|s| s.id)) else { return VarDictionary::new() };
        self.stage(|st| st.all_about(id).map(|(head, v)| {
            let v: VarArray = v.into_iter().map(|(a, b)| varray![a, b.as_str()].to_variant()).collect();
            vdict! { "id" => id as i64, "head" => head.as_str(), "lines" => &v }
        }))
        .flatten()
        .unwrap_or_default()
    }
}
