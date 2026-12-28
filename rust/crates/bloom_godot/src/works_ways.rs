//! Everything of a scrap works that is under way, and everything that is kept there between two jobs: frames on the rail, cups on their chain, belts, chutes, lifts; and the
//! racks, the stack, the crop.
//!
//! What is where the simulation says ([`Look::ways`], [`Look::kept`](bloom_core::life::mill::look::Look)), and by which course it goes the house ([`Here::plan`]). `works.rs` calls this
//! twice in every picture: before people are drawn, for those whom something has hold of ([`Moment::holds`]), and after, for everything else.

use crate::works::{Here, Moment};

/// The ways of one house.
#[derive(Default)]
pub struct Ways {}

impl Ways {
    /// Before people are drawn: whoever hangs in a frame, rides in a cup, lies on a belt or on the stack is held there now.
    pub fn before(&mut self, h: &Here, m: &mut Moment) {
        let _ = (h, m);
    }
    /// After people have been drawn: frames and cups, the belts themselves, limbs, blocks and loads; what goes on is heard, and what drips drips.
    pub fn after(&mut self, h: &Here, m: &mut Moment) {
        let _ = (h, m);
    }
    /// One has gone too far away: whatever it has put on the sheet is taken off it. (Nodes go when this does.)
    pub fn leaves(&mut self, h: u64) {
        let _ = h;
    }
}
