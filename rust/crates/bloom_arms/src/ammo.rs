//! What goes into them, and what that is made of.

use crate::class::Class;
use crate::kit::Bench;
use crate::model::Model;

macro_rules! ammo {
    ($($(#[$doc:meta])* $id:ident $name:literal $make:path;)*) => {
        /// (By name.)
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Ammo { $($(#[$doc])* $id),* }
        impl Ammo {
            pub const ALL: &'static [Ammo] = &[$(Ammo::$id),*];
            pub fn name(self) -> &'static str { match self { $(Ammo::$id => $name),* } }
            fn make(self) -> fn(&mut Bench) { match self { $(Ammo::$id => $make),* } }
        }
    };
}
ammo! {
    Round "cartridge" todo;
}
fn todo(b: &mut Bench) {
    let m = b.look.trim;
    b.oct([0.0, 0.0], 1.0, 2.0, -2.0, m);
}

impl Ammo {
    /// What a kind of weapon is fed with.
    pub fn of(_: Class) -> Option<Ammo> {
        None
    }
    pub fn model(self) -> Model {
        let look = (crate::finish::FINISHES[0].look)(&mut crate::dice::Dice::new(3));
        let mut b = Bench::new(look, crate::dice::Dice::new(self as u64 + 11));
        self.make()(&mut b);
        Model::of(b)
    }
}
