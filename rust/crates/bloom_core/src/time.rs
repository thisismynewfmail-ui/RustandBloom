//! The calendar. One in-game minute lasts one second at normal speed.

use serde::{Deserialize, Serialize};

pub const HOUR: f64 = 60.0;
pub const DAY: f64 = 24.0 * HOUR;

pub const MONTHS: [&str; 12] = [
    "Thaw", "Seed", "Blossom", "Honey", "Highsun", "Sickle", "Cask", "Rust", "Smoke", "Fallow", "Longnight", "Glass",
];
pub const DAYS: [&str; 7] = ["Moonday", "Ashday", "Wellday", "Grainday", "Forgeday", "Marketday", "Restday"];

/// World time. `t` counts in-game minutes since the first day of year zero.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    pub t: f64,
    /// Length of a month in days. Four keeps a year playable.
    pub month: u32,
    /// A season pinned in place; less than nothing while the year turns freely.
    #[serde(default = "free")]
    pub hold: f32,
    /// How many times as fast as the calendar the seasons go by, since when, and how far ahead of
    /// it they were then. (See `race`.)
    #[serde(default = "steady")]
    pub turn: f32,
    #[serde(default)]
    pub from: f64,
    #[serde(default)]
    pub ahead: f32,
}
fn free() -> f32 {
    -1.0
}
fn steady() -> f32 {
    1.0
}

impl Clock {
    pub fn new(year: i64, month: u32) -> Clock {
        // start the story on a spring morning
        Clock { t: ((year as f64 * 12.0 + 2.0) * month as f64) * DAY + 7.0 * HOUR, month, hold: free(), turn: steady(), from: 0.0, ahead: 0.0 }
    }
    pub fn day(&self) -> i64 {
        (self.t / DAY).floor() as i64
    }
    /// 0..24
    pub fn hour(&self) -> f32 {
        ((self.t / HOUR) % 24.0) as f32
    }
    pub fn year_days(&self) -> i64 {
        12 * self.month as i64
    }
    pub fn year(&self) -> i64 {
        self.day().div_euclid(self.year_days())
    }
    pub fn month_index(&self) -> usize {
        (self.day().rem_euclid(self.year_days()) / self.month as i64) as usize
    }
    pub fn month_day(&self) -> i64 {
        self.day().rem_euclid(self.month as i64) + 1
    }
    pub fn weekday(&self) -> usize {
        self.day().rem_euclid(7) as usize
    }
    /// 0 mid-spring, 1 mid-summer, 2 mid-autumn, 3 mid-winter; wraps at 4.
    pub fn season(&self) -> f32 {
        if self.hold >= 0.0 {
            return self.hold;
        }
        let since = if self.turn == 1.0 { 0.0 } else { self.ahead as f64 + self.seasons(self.t - self.from) * (self.turn as f64 - 1.0) };
        (self.by_the_calendar() + since).rem_euclid(4.0) as f32
    }
    /// What the season would be if nobody had meddled with it.
    fn by_the_calendar(&self) -> f64 {
        let y = (self.t / DAY).rem_euclid(self.year_days() as f64) / self.year_days() as f64;
        (y * 4.0 + 3.5) % 4.0
    }
    fn seasons(&self, minutes: f64) -> f64 {
        minutes / (DAY * self.year_days() as f64) * 4.0
    }
    /// Let the seasons go by so many times as fast as the calendar has them, beginning with the
    /// one it is now. Once is with the calendar again, and at the season it says. The date is not
    /// touched, and nobody grows older for it.
    pub fn race(&mut self, times: f32) {
        let now = self.season() as f64;
        (self.hold, self.turn) = (free(), times.max(1.0));
        (self.from, self.ahead) = if self.turn == 1.0 { (0.0, 0.0) } else { (self.t, (now - self.by_the_calendar()) as f32) };
    }
    pub fn season_name(&self) -> &'static str {
        season_name(self.season())
    }
    pub fn date(&self) -> String {
        format!("{}, {} {} of {}", DAYS[self.weekday()], self.month_day(), MONTHS[self.month_index()], self.year())
    }
    pub fn clock(&self) -> String {
        let h = self.hour();
        format!("{:02}:{:02}", h as i32, ((h % 1.0) * 60.0) as i32)
    }
    /// 1 at noon, -1 at midnight; daylight is longer in summer.
    pub fn sun_height(&self) -> f32 {
        sun_height(self.hour(), self.season())
    }
    pub fn is_night(&self) -> bool {
        self.sun_height() < -0.05
    }
    /// Days lived since `born`.
    pub fn since(&self, born: f64) -> f64 {
        (self.t - born) / DAY
    }
    /// Age in years for someone born at `born`.
    pub fn age(&self, born: f64) -> f32 {
        ((self.t - born) / (DAY * self.year_days() as f64)) as f32
    }
}

pub fn season_name(s: f32) -> &'static str {
    ["spring", "summer", "autumn", "winter"][((s + 0.5) as usize) % 4]
}

/// How far summer is from winter: 1 midsummer, -1 midwinter.
pub fn warmth(season: f32) -> f32 {
    ((season - 1.0) * std::f32::consts::FRAC_PI_2).cos()
}

pub fn sun_height(hour: f32, season: f32) -> f32 {
    let a = (hour - 12.0) / 12.0 * std::f32::consts::PI;
    a.cos() * 0.90 + warmth(season) * 0.13 + 0.05
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_turns_over() {
        // the story opens on the first of Blossom, in spring
        let mut c = Clock::new(600, 4);
        assert_eq!((c.year(), c.month_index(), c.month_day()), (600, 2, 1));
        assert_eq!(c.season_name(), "spring");
        c.t += DAY * 4.0;
        assert_eq!((c.month_index(), c.month_day()), (3, 1));
        c.t += DAY * 8.0;
        assert_eq!(c.season_name(), "summer");
        c.t += DAY * 28.0;
        assert_eq!((c.year(), c.month_index()), (601, 0));
        assert_eq!(c.season_name(), "spring", "the thaw opens the year");
        assert!((c.age(c.t - DAY * 48.0 * 20.0) - 20.0).abs() < 1e-3);
        assert!(sun_height(12.0, 1.0) > sun_height(12.0, 3.0));
    }

    #[test]
    fn seasons_can_race() {
        let mut c = Clock::new(600, 4);
        let (spring, day) = (c.season(), c.date());
        c.race(12.0);
        assert!((c.season() - spring).abs() < 1e-4, "nothing jumps when it begins");
        c.t += DAY;
        assert!((c.season() - spring - 1.0).abs() < 1e-3, "a season a day");
        // from one held where it is, and faster still
        c.hold = 3.25;
        c.race(288.0);
        assert!((c.season() - 3.25).abs() < 1e-3 && c.season_name() == "winter");
        c.t += HOUR * 2.0;
        assert!((c.season() - 1.25).abs() < 1e-2, "two hours, two seasons: {}", c.season());
        assert!(c.date() != day && c.month_index() == 2, "the date goes its own way");
        // and with the calendar again
        c.race(1.0);
        assert!(c.season() < 0.3 && c.season_name() == "spring");
        // an old world knows nothing of all this
        let old: Clock = serde_json::from_str(r#"{"t": 1.0, "month": 4}"#).unwrap();
        assert!(old.turn == 1.0 && old.hold < 0.0);
    }
}
