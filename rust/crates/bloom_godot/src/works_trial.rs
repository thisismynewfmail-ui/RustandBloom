//! A stand-in: as long as nobody says what goes on in a scrap works (`life/mill/run.rs`), nothing does.

use bloom_core::life::mill::look::Look;
use bloom_core::life::stage::Stage;
use std::sync::Arc;

/// Everything there is to be seen of the works that is near, new at every step.
pub fn looks(_: &mut Stage) -> Vec<Arc<Look>> {
    vec![]
}
