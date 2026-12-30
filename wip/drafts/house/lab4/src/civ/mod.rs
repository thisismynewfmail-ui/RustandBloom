#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_core/src/civ/canvas.rs"] pub mod canvas;
pub mod mover;
pub mod own;
pub mod face;
pub mod style { pub const METRO: u8 = 2; pub const KURO: u8 = 3; }
pub mod ways;
pub mod plan { use super::canvas::Canvas; pub struct Order { pub arch: u16, pub culture: u8, pub tier: u8, pub seed: u64, pub attached: [bool; 4], pub w: i32, pub d: i32, pub look: u8, pub wear: u8, pub fit: Option<()> } pub struct Plan { pub c: Canvas } pub fn build(o: &Order) -> Plan { let mut r = crate::rng::Rng::new(5); let mut k = super::own::kit::Work::new(92, 92, &mut r); super::own::great::draw(&mut k, if o.arch == 323 { 2 } else { 3 }); Plan { c: k.c } } }
