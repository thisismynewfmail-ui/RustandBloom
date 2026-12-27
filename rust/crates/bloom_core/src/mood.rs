//! What someone feels right now. Shared by the mind that produces it and the body
//! that shows it.

use serde::{Deserialize, Serialize};

macro_rules! mood {
    ($($f:ident),*) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Mood { $(pub $f: f32),* }
        impl Mood {
            pub const NAMES: &'static [&'static str] = &[$(stringify!($f)),*];
            pub fn list(&self) -> Vec<f32> { vec![$(self.$f),*] }
            pub fn get(&self, n: &str) -> f32 { match n { $(stringify!($f) => self.$f,)* _ => 0.0 } }
            pub fn add(&mut self, n: &str, v: f32) { match n { $(stringify!($f) => self.$f = (self.$f + v).clamp(0.0, 1.0),)* _ => {} } }
            /// Only so much of it is left.
            pub fn fade_one(&mut self, n: &str, k: f32) { match n { $(stringify!($f) => self.$f *= k,)* _ => {} } }
            /// Drift toward another mood.
            pub fn toward(&mut self, o: &Mood, k: f32) { $(self.$f += (o.$f - self.$f) * k;)* }
            pub fn fade(&mut self, k: f32) { $(self.$f *= k;)* }
            pub fn clamp(&mut self) { $(self.$f = self.$f.clamp(0.0, 1.0);)* }
            /// The loudest feeling and how loud it is.
            pub fn top(&self) -> (&'static str, f32) {
                let mut b = ("calm", 0.12);
                $(if self.$f > b.1 { b = (stringify!($f), self.$f); })*
                b
            }
        }
    };
}
mood!(joy, sadness, anger, fear, disgust, surprise, love, shame, pain, pride, boredom, grief);

impl Mood {
    /// Pleasantness, -1..1.
    pub fn valence(&self) -> f32 {
        (self.joy + self.love * 0.8 + self.pride * 0.5
            - self.sadness - self.anger * 0.8 - self.fear - self.disgust * 0.7 - self.shame * 0.7 - self.pain - self.grief - self.boredom * 0.3)
            .clamp(-1.0, 1.0)
    }
    /// Bodily activation, 0..1.
    pub fn arousal(&self) -> f32 {
        (self.fear + self.anger * 0.9 + self.surprise + self.joy * 0.4 + self.pain * 0.8 + self.love * 0.25).clamp(0.0, 1.0)
    }
}
