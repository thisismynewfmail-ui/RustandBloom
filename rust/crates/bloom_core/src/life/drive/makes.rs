//! Everything there is to ride in, on or behind: what it weighs, how it goes, where one sits.
//!
//! Lengths are in texels, 32 to the metre, measured from the ground under the middle, front
//! toward -z. `world/carts.rs` builds the body to these numbers and `motion.rs` moves it by them,
//! so that what is seen and what is bumped into are the same thing.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What makes it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// pedals
    Legs,
    /// somebody between the shafts
    Hands,
    /// something with four legs and a mind of its own
    Beast,
    Oars,
}

/// How one sits there, and what there is for the hands and feet to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// beside or behind whoever drives
    Along,
    /// astride behind somebody
    Pillion,
    /// astride, and going round
    Pedals,
    Oars,
    /// up in front with the reins
    Reins,
    /// on foot, between the shafts
    Shafts,
    /// on the boards at the back, holding on
    Boards,
}

#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// where their feet would be if they stood up: across, the floor, and along
    pub at: [f32; 3],
    /// the cushion, above that floor
    pub h: f32,
    pub how: How,
    /// facing the other way
    pub back: bool,
}
const fn s(x: f32, y: f32, z: f32, h: f32, how: How) -> Seat {
    Seat { at: [x, y, z], h, how, back: false }
}
const fn b(x: f32, y: f32, z: f32, h: f32, how: How) -> Seat {
    Seat { at: [x, y, z], h, how, back: true }
}

pub struct Spec {
    pub name: &'static str,
    pub power: Power,
    /// kilograms, empty
    pub mass: f32,
    /// flat out on a good road, forwards and back, metres a second
    pub top: [f32; 2],
    /// how hard it pulls away and how hard it can stop, metres a second a second
    pub pull: f32,
    pub stop: f32,
    /// width, height, length
    pub size: [f32; 3],
    /// front axle, rear axle; how far apart two wheels on one are (nought: there is only one);
    /// how big front and rear wheels are, and how wide
    pub axle: [f32; 6],
    /// degrees the front wheels turn
    pub lock: f32,
    /// what is solid of it, above the floor: from, to
    pub hull: &'static [[f32; 6]],
    pub seats: &'static [Seat],
    /// how many things fit in the back, and which end one gets at them from
    pub cargo: usize,
    pub tail: f32,
    pub price: f32,
    /// how badly it takes to soft ground: 0 does not notice .. 1 bogs down
    pub bogs: f32,
    /// beasts in front
    pub team: usize,
}

macro_rules! makes {
    ($($id:ident $n:literal $p:ident $m:literal [$t0:literal $t1:literal] $pull:literal $stop:literal [$w:literal $h:literal $l:literal] ($f:literal $r:literal $tr:literal $rf:literal $rr:literal $wd:literal) $lock:literal
        hull $hull:expr; seats $seats:expr; $cargo:literal $tail:literal, $price:literal $bogs:literal $team:literal;)*) => {
        /// Saved by name: add wherever it reads best, and rename none of them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum Make { $($id),* }
        impl Make {
            pub const ALL: &'static [Make] = &[$(Make::$id),*];
            pub fn spec(self) -> &'static Spec {
                static T: &[Spec] = &[$(Spec {
                    name: $n, power: Power::$p, mass: $m, top: [$t0, $t1], pull: $pull, stop: $stop, size: [$w, $h, $l], axle: [$f, $r, $tr, $rf, $rr, $wd], lock: $lock,
                    hull: { const H: &[[f32; 6]] = &$hull; H }, seats: { const S: &[Seat] = &$seats; S }, cargo: $cargo, tail: $tail, price: $price, bogs: $bogs, team: $team,
                }),*];
                &T[self as usize]
            }
        }
    };
}
use How::*;

makes! {
    // ---- by leg
    Bicycle "bicycle" Legs 15.0 [8.6 0.9] 1.7 5.5 [18.0 36.0 58.0] (-18.0 17.0 0.0 11.0 11.0 1.6) 46.0
        hull [[-4.0, 4.0, -28.0, 4.0, 32.0, 28.0]];
        seats [s(0.0, 5.0, 8.0, 22.5, Pedals), s(0.0, 5.0, 19.0, 19.0, Pillion)]; 4 -1.0, 40.0 0.45 0;
    // whoever has been made into two wheels (`life::wrought::ride`): what is here holds for the first of five builds, and nobody else fits on behind
    Roadster "roadster" Legs 15.0 [8.6 0.9] 1.7 5.5 [18.0 36.0 58.0] (-18.0 17.0 0.0 11.0 11.0 1.6) 46.0
        hull [[-4.0, 4.0, -28.0, 4.0, 32.0, 28.0]];
        seats [s(0.0, 5.0, 8.0, 22.5, Pedals)]; 6 -1.0, 48.0 0.45 0;
    HandCart "handcart" Hands 60.0 [3.4 1.4] 2.4 4.0 [36.0 30.0 74.0] (-30.0 8.0 32.0 9.5 9.5 3.0) 70.0
        hull [[-18.0, 6.0, -13.0, 18.0, 26.0, 30.0]];
        seats [s(0.0, 0.0, -30.0, 0.0, Shafts)]; 18 1.0, 26.0 0.30 0;
    // ---- with something in front of it
    Wain "cart" Beast 420.0 [5.2 0.8] 1.7 3.4 [52.0 52.0 104.0] (-86.0 12.0 44.0 9.0 18.0 4.0) 42.0
        hull [[-26.0, 14.0, -48.0, 26.0, 44.0, 52.0]];
        seats [s(-9.0, 24.0, -34.0, 11.0, Reins), s(9.0, 24.0, -34.0, 11.0, Along), s(-10.0, 25.0, 10.0, 2.0, Boards), s(10.0, 25.0, 28.0, 2.0, Boards)]; 36 1.0, 160.0 0.35 1;
    Coach "coach" Beast 760.0 [7.0 0.8] 1.9 3.4 [54.0 84.0 128.0] (-40.0 40.0 46.0 12.0 17.0 4.0) 40.0
        hull [[-27.0, 14.0, -58.0, 27.0, 80.0, 60.0]];
        seats [s(-9.0, 41.0, -44.0, 11.0, Reins), s(9.0, 41.0, -44.0, 11.0, Along), s(-10.0, 23.0, 21.0, 11.0, Along), s(10.0, 23.0, 21.0, 11.0, Along), b(-10.0, 23.0, -13.0, 11.0, Along), b(10.0, 23.0, -13.0, 11.0, Along)]; 18 1.0, 900.0 0.50 2;
    // ---- on the water
    Rowboat "rowing boat" Oars 110.0 [2.9 1.4] 0.9 0.8 [44.0 22.0 112.0] (-40.0 40.0 0.0 0.0 0.0 0.0) 0.0
        hull [[-19.0, 0.0, -52.0, 19.0, 16.0, 52.0]];
        seats [b(0.0, 7.0, 4.0, 8.0, Oars), s(0.0, 7.0, 30.0, 8.0, Along), b(0.0, 7.0, -26.0, 8.0, Along)]; 9 1.0, 40.0 0.0 0;
}

impl Spec {
    /// Half the width, the height and half the length, metres.
    pub fn half(&self) -> Vec3 {
        Vec3::new(self.size[0] * 0.5, self.size[1], self.size[2] * 0.5) / 32.0
    }
    /// Front axle to rear, metres.
    pub fn base(&self) -> f32 {
        (self.axle[1] - self.axle[0]) / 32.0
    }
    /// One wheel behind the other: it stands up because somebody balances it.
    pub fn leans(&self) -> bool {
        self.axle[2] == 0.0 && self.power != Power::Oars
    }
    pub fn floats(&self) -> bool {
        self.power == Power::Oars
    }
    /// What is in front of it when there is something to pull it, as solid as the rest, and with no
    /// gap between the two for a tree to be caught in.
    pub fn beasts(&self) -> Option<[f32; 6]> {
        let back = self.hull[0][2];
        match self.team {
            0 => None,
            1 => Some([-10.0, 6.0, self.axle[0] - 30.0, 10.0, 52.0, back]),
            _ => Some([-24.0, 6.0, self.axle[0] - 95.0, 24.0, 52.0, back]),
        }
    }
    /// From its middle to the foremost of it, beasts and all, metres.
    pub fn fore(&self) -> f32 {
        self.half().z.max(self.beasts().map_or(0.0, |b| -b[2] / 32.0))
    }
    /// Where a wheel meets the road, seen from above: left front, right front, left rear, right
    /// rear; two of them are the same on anything that leans.
    pub fn wheel(&self, i: usize) -> [f32; 2] {
        let x = self.axle[2] * 0.5 * if i % 2 == 0 { -1.0 } else { 1.0 };
        [x, self.axle[i / 2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_fits() {
        for m in Make::ALL {
            let s = m.spec();
            assert_eq!(*m, serde_json::from_str::<Make>(&serde_json::to_string(m).expect("a name")).expect("and back"));
            assert!(!s.seats.is_empty() && s.mass > 0.0 && s.top[0] > s.top[1] && s.price > 0.0, "{}", s.name);
            let half = s.half() * 32.0;
            for q in s.seats.iter().filter(|q| q.how != Shafts) {
                assert!(q.at[0].abs() < half.x && q.at[2].abs() < half.z, "{}: a seat outside it", s.name);
            }
            for h in s.hull {
                assert!((0..3).all(|k| h[k] < h[k + 3]) && h[3] <= half.x + 0.1 && h[4] <= half.y + 1.0 && h[5] <= half.z + 2.0, "{}: {h:?}", s.name);
            }
        }
    }
}
