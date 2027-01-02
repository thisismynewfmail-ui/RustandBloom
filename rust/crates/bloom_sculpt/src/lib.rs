//! The sculptor: people with a smooth skin, hair in locks and clothes that fold.
//!
//! The simulation knows somebody by their genes, their years, their wardrobe and what has been done to them, and out of that everybody has always been drawn in blocks. Whoever plays may
//! have them drawn like this instead ("Realism"): it is the same people, the same clothes, the same bones and the same walk, and nothing here decides anything about anybody. It is told
//! plain numbers and hands over a mesh and a sheet of colour; it knows no engine and no simulation (`bloom_core::body::real` is who tells it).
//!
//! Lengths are centimetres, up is +y, they look towards -z, and their right hand is at +x.

pub mod body;
pub mod bones;
pub mod cloth;
pub mod hair;
pub mod head;
pub mod math;
pub mod mesh;
pub mod paint;
pub mod skin;
pub mod some;
pub mod wear;
