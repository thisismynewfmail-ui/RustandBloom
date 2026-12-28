// A bench for bodies and androids by themselves: everything else is taken from the core as it was built last.
#![allow(dead_code, unused_imports, unused)]
pub use bloom_core::{color, crew, genome, mood, noise, rng};
pub mod civ {
    pub use bloom_core::civ::*;
}
pub mod shim;
pub mod life {
    pub mod mill {
        pub mod victims {
            use serde::{Deserialize, Serialize};
            #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
            pub struct Marks {}
        }
    }
    pub use bloom_core::life::{med, person};
    pub mod double {
        use serde::{Deserialize, Serialize};
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        pub struct Twin {}
    }
}
pub mod body;
pub mod droid;
extern crate self as lab;
#[cfg(test)]
mod see;
