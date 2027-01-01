//! Nine ways of building.
//!
//! What a people thinks a house is: what it stands on, what holds it up, how one wall meets the next, how the light gets in,
//! what the rain runs off; and what turns over in the cellar at night. Each has a file here, and everything in it is theirs.

use super::roof::Form;
use super::wall::Face;
use super::Build;
use crate::civ::plan::Order;
use crate::world::block::State;

mod crown;
mod deep;
mod grau;
mod hearth;
mod kuro;
pub(crate) mod metro;
mod ossu;
mod salt;
mod yuki;

pub trait Tongue: Sync {
    /// The space it wants round its walls for what hangs out of them: N E S W.
    fn room(&self, o: &Order) -> [i32; 4];
    /// What it is made of.
    fn mats(&self, b: &mut Build);
    /// How the whole of it is heaped up: wings, floors, and which roof goes where.
    fn masses(&self, b: &mut Build);
    /// Every wall of it.
    fn skin(&self, b: &mut Build);
    /// What sits on the roof and hangs in the gables.
    fn tops(&self, b: &mut Build);
    /// The machine that keeps it going.
    fn heart(&self, b: &mut Build);
    /// The roof of a tower that stands on the walls `q` and has so many storeys.
    fn cap(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32) {
        b.top(Form::Pyramid(1.9), q, floor, true, 1.0);
    }
    /// The roof over a long wing of something large, whose last floor is that one: as they have always put roofs on large things.
    fn lid(&self, b: &mut Build, q: (i32, i32, i32, i32), floor: i32, along_x: bool) {
        b.top(Form::Gable(1.1), q, floor, along_x, 1.0);
    }
    /// A door in a bay of the ground floor: the cell it hangs in, and the bay.
    fn doorway(&self, b: &mut Build, q: &Face, d: i32, u: i32, w: i32);
    /// The way into something that wants to be looked up to, in the middle of a front.
    fn portal(&self, b: &mut Build, q: &Face) {
        b.temple_front(q);
    }
    /// What a letter means in the pictures of bays, where it means something only to them (`art`): at `u` along the wall, in such a storey.
    fn ink(&self, _: &Build, _: u8, _: i32, _: i32) -> Option<State> {
        None
    }
}

pub static ALL: [&dyn Tongue; 9] = [&hearth::Hearth, &crown::Crown, &metro::Metro, &kuro::Kuro, &grau::Grau, &yuki::Yuki, &deep::Deep, &salt::Salt, &ossu::Ossu];
