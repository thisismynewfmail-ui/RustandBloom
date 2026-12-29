//! The two great works, one in each metropolis: a hall ninety-two metres square and a hundred and thirty high, most of it below the street, with a wall on either side down which people go and up which things come.
//!
//! What it is, and why it is like that, is written in docs/systems/great-works.md. The plan of it (which station, by which way) is `bloom_mill::plan_great`. Here is where all that stands:
//!
//! * `great/numbers.rs`: the grid, how far each storey of the black house is drawn in, where every machine stands and which way it looks, and everything that is solid;
//! * `great/ways.txt`: every way through the house, as points; `great/rails.rs`: what becomes of them on the way there: where frames come off a dock, how round a corner is, where somebody is who falls;
//! * `great/course.rs`: all of it together, as whoever asks for a works gets it ([`course::lay`]).
//!
//! Both houses come out of the same functions. Where they differ one asks [`numbers::Great`], and nothing is written down twice.

pub mod course;
pub mod numbers;
pub mod rails;
