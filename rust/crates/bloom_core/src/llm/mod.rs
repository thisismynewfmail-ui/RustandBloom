//! A language model as somebody's voice, or as their whole mind.
//!
//! `wire` talks to the server, `prompt` says who is speaking, `tools` is what they can do
//! about it, `brain` keeps it all from ever holding anybody up, and `lore` lets the model
//! have a hand in the six centuries before the story starts.
pub mod brain;
pub mod iron;
pub mod lore;
pub mod prompt;
pub mod tools;
pub mod wire;
