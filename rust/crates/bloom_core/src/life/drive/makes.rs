//! Everything there is to ride in, on or behind: what it weighs, how it goes, where one sits.
//!
//! Lengths are in texels, 32 to the metre, measured from the ground under the middle, front
//! toward -z. `world/wheels.rs` builds the body to these numbers and `motion.rs` moves it by them,
//! so that what is seen and what is bumped into are the same thing.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What makes it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// petrol or a battery, as `Vehicle::electric` says
    Motor,
    /// coal and water
    Steam,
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
    /// behind a wheel, feet on the pedals
    Wheel,
    /// beside or behind whoever drives
    Along,
    /// astride, hands on the bars, feet on the pegs
    Bars,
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
    /// laid out on a stretcher
    Laid,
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
    pub boot: usize,
    pub tail: f32,
    pub price: f32,
    /// share of a full tank it drinks in a kilometre
    pub thirst: f32,
    /// how badly it takes to soft ground: 0 does not notice .. 1 bogs down
    pub bogs: f32,
    /// not for anybody under eighteen
    pub grown: bool,
    /// beasts in front
    pub team: usize,
}

macro_rules! makes {
    ($($id:ident $n:literal $p:ident $m:literal [$t0:literal $t1:literal] $pull:literal $stop:literal [$w:literal $h:literal $l:literal] ($f:literal $r:literal $tr:literal $rf:literal $rr:literal $wd:literal) $lock:literal
        hull $hull:expr; seats $seats:expr; $boot:literal $tail:literal, $price:literal $thirst:literal $bogs:literal $grown:literal $team:literal;)*) => {
        /// Saved by name: add wherever it reads best, and rename none of them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum Make { $($id),* }
        impl Make {
            pub const ALL: &'static [Make] = &[$(Make::$id),*];
            pub fn spec(self) -> &'static Spec {
                static T: &[Spec] = &[$(Spec {
                    name: $n, power: Power::$p, mass: $m, top: [$t0, $t1], pull: $pull, stop: $stop, size: [$w, $h, $l], axle: [$f, $r, $tr, $rf, $rr, $wd], lock: $lock,
                    hull: { const H: &[[f32; 6]] = &$hull; H }, seats: { const S: &[Seat] = &$seats; S }, boot: $boot, tail: $tail, price: $price, thirst: $thirst, bogs: $bogs, grown: $grown, team: $team,
                }),*];
                &T[self as usize]
            }
        }
    };
}
use How::*;

makes! {
    // ---- with a motor
    City "city car" Motor 980.0 [21.0 5.0] 3.6 8.5 [56.0 53.0 120.0] (-37.0 36.0 46.0 10.0 10.0 8.0) 36.0
        hull [[-28.0, 6.0, -61.0, 28.0, 30.0, 61.0], [-25.0, 30.0, -22.0, 25.0, 53.0, 44.0]];
        seats [s(-11.5, 9.0, -1.0, 9.0, Wheel), s(11.5, 9.0, -1.0, 9.0, Along), s(-11.0, 9.0, 25.0, 9.0, Along), s(11.0, 9.0, 25.0, 9.0, Along)]; 12 1.0, 900.0 0.045 0.55 true 0;
    Estate "estate car" Motor 1350.0 [22.0 5.0] 3.2 8.0 [58.0 55.0 144.0] (-46.0 42.0 48.0 10.5 10.5 8.5) 35.0
        hull [[-29.0, 6.0, -73.0, 29.0, 31.0, 73.0], [-26.0, 31.0, -30.0, 26.0, 55.0, 68.0]];
        seats [s(-12.0, 9.5, -9.0, 9.0, Wheel), s(12.0, 9.5, -9.0, 9.0, Along), s(-12.0, 9.5, 17.0, 9.0, Along), s(12.0, 9.5, 17.0, 9.0, Along)]; 27 1.0, 1300.0 0.050 0.50 true 0;
    Pickup "pickup" Motor 1550.0 [22.0 5.0] 3.4 7.6 [60.0 58.0 150.0] (-47.0 45.0 50.0 12.0 12.0 9.0) 34.0
        hull [[-30.0, 9.0, -76.0, 30.0, 34.0, 76.0], [-27.0, 34.0, -30.0, 27.0, 58.0, 12.0]];
        seats [s(-12.0, 13.0, -10.0, 9.0, Wheel), s(12.0, 13.0, -10.0, 9.0, Along), s(-11.0, 19.0, 34.0, 1.5, Boards), s(11.0, 19.0, 48.0, 1.5, Boards)]; 24 1.0, 1100.0 0.060 0.22 true 0;
    Taxi "taxi" Motor 1250.0 [22.0 5.0] 3.3 8.2 [58.0 54.0 136.0] (-43.0 41.0 48.0 10.0 10.0 8.0) 40.0
        hull [[-29.0, 6.0, -69.0, 29.0, 30.0, 69.0], [-26.0, 30.0, -27.0, 26.0, 54.0, 41.0]];
        seats [s(-12.0, 9.0, -6.0, 9.0, Wheel), s(12.0, 9.0, -6.0, 9.0, Along), s(-12.0, 9.0, 21.0, 9.0, Along), s(12.0, 9.0, 21.0, 9.0, Along)]; 15 1.0, 1100.0 0.048 0.55 true 0;
    Cruiser "watch cruiser" Motor 1450.0 [29.0 6.0] 5.2 9.2 [58.0 54.0 136.0] (-43.0 41.0 48.0 10.5 10.5 8.5) 37.0
        hull [[-29.0, 6.0, -69.0, 29.0, 30.0, 69.0], [-26.0, 30.0, -27.0, 26.0, 54.0, 41.0]];
        seats [s(-12.0, 9.0, -6.0, 9.0, Wheel), s(12.0, 9.0, -6.0, 9.0, Along), s(-12.0, 9.0, 21.0, 9.0, Along), s(12.0, 9.0, 21.0, 9.0, Along)]; 15 1.0, 2400.0 0.055 0.50 true 0;
    Ambulance "ambulance" Motor 2500.0 [24.0 5.0] 3.2 7.6 [64.0 76.0 164.0] (-54.0 46.0 54.0 11.0 11.0 9.0) 36.0
        hull [[-32.0, 6.0, -83.0, 32.0, 40.0, 83.0], [-31.0, 40.0, -44.0, 31.0, 76.0, 82.0]];
        seats [s(-14.0, 14.0, -31.0, 10.0, Wheel), s(14.0, 14.0, -31.0, 10.0, Along), s(9.0, 14.0, 34.0, 13.0, Laid), b(-15.0, 14.0, 20.0, 11.0, Along)]; 18 1.0, 3000.0 0.070 0.55 true 0;
    FireEngine "fire engine" Motor 6200.0 [22.0 4.0] 2.6 6.6 [66.0 82.0 180.0] (-58.0 46.0 54.0 13.5 13.5 10.0) 36.0
        hull [[-33.0, 8.0, -91.0, 33.0, 60.0, 91.0], [-32.0, 60.0, -90.0, 32.0, 82.0, -32.0]];
        seats [s(-15.0, 18.0, -66.0, 10.0, Wheel), s(15.0, 18.0, -66.0, 10.0, Along), s(-15.0, 18.0, -42.0, 10.0, Along), s(15.0, 18.0, -42.0, 10.0, Along)]; 27 1.0, 6000.0 0.110 0.60 true 0;
    Lorry "box lorry" Motor 4200.0 [19.0 4.0] 2.6 6.4 [70.0 92.0 204.0] (-72.0 52.0 56.0 14.0 14.0 10.0) 34.0
        hull [[-34.0, 8.0, -103.0, 34.0, 66.0, -50.0], [-35.0, 14.0, -50.0, 35.0, 92.0, 102.0]];
        seats [s(-15.0, 20.0, -74.0, 10.0, Wheel), s(15.0, 20.0, -74.0, 10.0, Along)]; 45 1.0, 2600.0 0.100 0.65 true 0;
    Kei "kei van" Motor 760.0 [18.0 4.0] 3.2 8.0 [47.0 60.0 106.0] (-38.0 34.0 38.0 9.0 9.0 6.5) 40.0
        hull [[-23.5, 6.0, -54.0, 23.5, 60.0, 54.0]];
        seats [s(-9.5, 11.0, -21.0, 9.5, Wheel), s(9.5, 11.0, -21.0, 9.5, Along)]; 21 1.0, 700.0 0.035 0.55 true 0;
    Motorbike "motorbike" Motor 210.0 [30.0 1.4] 6.4 8.5 [26.0 36.0 70.0] (-24.0 23.0 0.0 10.0 10.0 5.0) 36.0
        hull [[-7.0, 6.0, -34.0, 7.0, 34.0, 34.0]];
        seats [s(0.0, 9.0, 3.0, 16.5, Bars), s(0.0, 9.0, 16.0, 18.0, Pillion)]; 4 1.0, 600.0 0.022 0.45 true 0;
    Scooter "scooter" Motor 105.0 [15.0 1.2] 3.6 7.0 [22.0 36.0 56.0] (-19.0 17.0 0.0 7.0 7.0 4.0) 42.0
        hull [[-6.0, 5.0, -27.0, 6.0, 30.0, 27.0]];
        seats [s(0.0, 7.0, 8.0, 17.0, Bars), s(0.0, 7.0, 19.0, 17.5, Pillion)]; 4 1.0, 260.0 0.015 0.65 true 0;
    // ---- by coal
    SteamWagon "steam wagon" Steam 3800.0 [8.0 2.5] 1.9 3.6 [66.0 92.0 176.0] (-60.0 48.0 54.0 13.0 19.0 9.0) 32.0
        hull [[-33.0, 10.0, -86.0, 33.0, 44.0, 88.0], [-31.0, 44.0, -30.0, 31.0, 92.0, 14.0]];
        seats [s(-13.0, 26.0, -1.0, 12.0, Wheel), s(13.0, 26.0, -1.0, 12.0, Along)]; 36 1.0, 1500.0 0.090 0.50 true 0;
    // ---- by leg
    Bicycle "bicycle" Legs 15.0 [8.6 0.9] 1.7 5.5 [18.0 36.0 58.0] (-18.0 17.0 0.0 11.0 11.0 1.6) 46.0
        hull [[-4.0, 4.0, -28.0, 4.0, 32.0, 28.0]];
        seats [s(0.0, 5.0, 8.0, 22.5, Pedals), s(0.0, 5.0, 19.0, 19.0, Pillion)]; 4 -1.0, 40.0 0.0 0.45 false 0;
    HandCart "handcart" Hands 60.0 [3.4 1.4] 2.4 4.0 [36.0 30.0 74.0] (-30.0 8.0 32.0 9.5 9.5 3.0) 70.0
        hull [[-18.0, 6.0, -13.0, 18.0, 26.0, 30.0]];
        seats [s(0.0, 0.0, -30.0, 0.0, Shafts)]; 18 1.0, 26.0 0.0 0.30 false 0;
    // ---- with something in front of it
    Wain "cart" Beast 420.0 [5.2 0.8] 1.7 3.4 [52.0 52.0 104.0] (-86.0 12.0 44.0 9.0 18.0 4.0) 42.0
        hull [[-26.0, 14.0, -48.0, 26.0, 44.0, 52.0]];
        seats [s(-9.0, 24.0, -34.0, 11.0, Reins), s(9.0, 24.0, -34.0, 11.0, Along), s(-10.0, 25.0, 10.0, 2.0, Boards), s(10.0, 25.0, 28.0, 2.0, Boards)]; 36 1.0, 160.0 0.0 0.35 false 1;
    Coach "coach" Beast 760.0 [7.0 0.8] 1.9 3.4 [54.0 84.0 128.0] (-40.0 40.0 46.0 12.0 17.0 4.0) 40.0
        hull [[-27.0, 14.0, -58.0, 27.0, 80.0, 60.0]];
        seats [s(-9.0, 41.0, -44.0, 11.0, Reins), s(9.0, 41.0, -44.0, 11.0, Along), s(-10.0, 23.0, 21.0, 11.0, Along), s(10.0, 23.0, 21.0, 11.0, Along), b(-10.0, 23.0, -13.0, 11.0, Along), b(10.0, 23.0, -13.0, 11.0, Along)]; 18 1.0, 900.0 0.0 0.50 false 2;
    // ---- on the water
    Rowboat "rowing boat" Oars 110.0 [2.9 1.4] 0.9 0.8 [44.0 22.0 112.0] (-40.0 40.0 0.0 0.0 0.0 0.0) 0.0
        hull [[-19.0, 0.0, -52.0, 19.0, 16.0, 52.0]];
        seats [b(0.0, 7.0, 4.0, 8.0, Oars), s(0.0, 7.0, 30.0, 8.0, Along), b(0.0, 7.0, -26.0, 8.0, Along)]; 9 1.0, 40.0 0.0 0.0 false 0;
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
    /// A seat, on the side people of that country sit.
    pub fn seat(&self, i: usize, culture: u8) -> Seat {
        let mut s = self.seats[i.min(self.seats.len() - 1)];
        if crate::world::wheels::keeps_left(culture) && self.power == Power::Motor {
            s.at[0] = -s.at[0];
        }
        s
    }
    /// What is in front of it when there is something to pull it, as solid as the rest.
    pub fn beasts(&self) -> Option<[f32; 6]> {
        match self.team {
            0 => None,
            1 => Some([-10.0, 6.0, self.axle[0] - 30.0, 10.0, 52.0, self.axle[0] + 32.0]),
            _ => Some([-24.0, 6.0, self.axle[0] - 95.0, 24.0, 52.0, self.axle[0] - 30.0]),
        }
    }
    /// Has something in it that drinks fuel.
    pub fn motor(&self) -> bool {
        matches!(self.power, Power::Motor | Power::Steam)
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
        assert!(Make::ALL.len() >= 12);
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
            // whoever has no licence to have may ride a bicycle, push a cart, drive a horse, row
            assert_eq!(s.grown, s.motor(), "{}", s.name);
        }
    }
}
