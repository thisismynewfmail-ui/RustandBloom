//! The machines of the yard, and whatever has been built since to hold a head: what each looks like, and how it goes about it.
//!
//! A file to a machine, or to a few that belong together. In each of them: a function that draws it (it stands in the table of furniture in
//! `world/props.rs`, as everything does), the beats it knows, how its joints stand in each of them, and a line in `RIGS`. What a rig is,
//! and what there is to help with one, is in `world/rig.rs`; the shapes are in `shapes.rs`.
//!
//! Look at one: `cargo run --profile quick -p bloom_core --example rigs -- out.ppm "kind=disassembly frame"`.

use super::rig::Rig;

pub(crate) mod shapes;
pub mod assayer;
pub mod belts;
pub mod blanker;
pub mod caster;
pub mod choir;
pub mod compactor;
pub mod crown;
pub mod crucible;
pub mod desk;
pub mod front;
pub mod grab;
pub mod hammer;
pub mod hanger;
pub mod hose;
pub mod jaw;
pub mod ladle;
pub mod library;
pub mod parlour;
pub mod picker;
pub mod points;
pub mod quench;
pub mod reader;
pub mod separator;
pub mod shelves;
pub mod splicer;
pub mod spread;
pub mod stacker;
pub mod stitcher;
pub mod street;
pub mod stuff;
pub mod sump;
pub mod teeth;
pub mod throat;
pub mod twinner;
pub mod valet;
pub mod weigh;
pub mod winder;
pub mod yoke;

/// Every rig there is, file by file.
pub static ALL: [&[Rig]; 37] = [&assayer::RIGS, &belts::RIGS, &blanker::RIGS, &caster::RIGS, &choir::RIGS, &compactor::RIGS, &crown::RIGS, &crucible::RIGS, &desk::RIGS, &front::RIGS, &grab::RIGS, &hammer::RIGS, &hanger::RIGS, &hose::RIGS, &jaw::RIGS, &ladle::RIGS, &library::RIGS, &parlour::RIGS, &picker::RIGS, &points::RIGS, &quench::RIGS, &reader::RIGS, &separator::RIGS, &shelves::RIGS, &splicer::RIGS, &spread::RIGS, &stacker::RIGS, &stitcher::RIGS, &street::RIGS, &sump::RIGS, &teeth::RIGS, &throat::RIGS, &twinner::RIGS, &valet::RIGS, &weigh::RIGS, &winder::RIGS, &yoke::RIGS];
