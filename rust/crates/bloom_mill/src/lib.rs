//! The millwright: machines made of parts that move, for Rust & Bloom.
//!
//! It knows nothing of the world, so that a machine can be looked at in a second or two. What there is:
//!
//! * `paint.rs`, `stuff.rs`: what things are made of, a square at a time;
//! * `kit.rs`, `shapes.rs`, `arm.rs`: the bench on which a machine is put together, and larger things to put it together from;
//! * `rig.rs`: a machine as it moves; `body.rs`: whoever is in it;
//! * `score.rs`: what it does with them, written anew each time out of a seed;
//! * `squash.rs`, `bale.rs`: what presses, jaws, rolls and heat make of them, who are still themselves;
//! * `heard.rs`: what is to be heard of it just now;
//! * `draw.rs`: a picture of it, without any engine; `shown.rs`: what whoever draws a whole works keeps in mind from one picture to the next;
//! * `plan.rs`, `flow.rs`, `works.rs`: which machines stand where in a works, by which ways everything gets from one to the next, what happens next, and to whom;
//! * `gears.rs`: what goes by the beat in a great house, all at once: its rings, wheels, walls and gates; `plan_great.rs` with `plan_great_ways.rs` and `plan_great_roads.rs`: its plan, its ways one by one, and what is made on
//!   which road; `works_great.rs`: what becomes of whom there; `plinth.rs`: what stands in its boxes until there is a machine;
//! * `ways.rs`, `ride.rs`: those ways as one sees them, and where whoever goes along them is between two words from there, and how they swing;
//! * `hall.rs`, `lights.rs`, `growth.rs`, `cage.rs`: the light and the air of a whole house, the lamps it hangs up, what has grown in it, and the cage in which one goes up and down there;
//! * `pulse.rs`: the one clock by which everything in a great house strikes, moves and is heard;
//! * `lay.rs`, `toy.rs`, `toy_great.rs`: how a way is laid through a room; and a whole works to play with, which the tests do.

pub mod arm;
pub mod bale;
pub mod body;
pub mod cage;
pub mod check;
pub mod coarse;
pub mod dice;
pub mod doll;
pub mod draw;
pub mod fall;
pub mod flow;
pub mod fly;
pub mod gears;
pub mod growth;
pub mod hall;
pub mod heard;
pub mod kit;
pub mod lay;
pub mod lights;
pub mod line;
pub mod nest;
pub mod paint;
pub mod peel;
pub mod phrases;
pub mod plan;
pub mod plan_great;
pub mod plan_great_roads;
pub mod plan_great_ways;
pub mod plinth;
pub mod pulse;
pub mod ride;
pub mod rig;
pub mod score;
pub mod shapes;
pub mod shown;
pub mod squash;
pub mod station;
pub mod stuff;
pub mod toy;
pub mod toy_great;
pub mod track;
pub mod ways;
pub mod works;
pub mod works_great;
