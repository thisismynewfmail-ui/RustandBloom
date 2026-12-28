//! The one hand on all of it: the same for the works one stands in and for those three countries away.

use bloom_mill::flow::Ms;
use bloom_mill::score::{Deed, Voice};

/// What is being played at a station: when what is done, what hurts, and what may be said.
#[derive(Clone, Debug, Default)]
pub struct Going {
    pub long: Ms,
    pub deeds: Vec<(Ms, Deed)>,
    pub hurts: Vec<(Ms, f32)>,
    pub says: Vec<(Ms, Voice, &'static str)>,
}

impl crate::life::society::Society {
    /// Where somebody is who is on the Line, and which way they look.
    pub(in crate::life) fn where_on_the_line(&self, key: u32, _tok: u32) -> Option<(glam::Vec3, f32)> {
        Some((self.entry(super::place_of(key)).into(), 0.0))
    }
}
