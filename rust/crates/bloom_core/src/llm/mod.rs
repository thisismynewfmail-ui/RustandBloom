//! A language model as somebody's voice, or as their whole mind.
//!
//! `wire` talks to the server, `calls` reads what a model has written out instead of calling for it, `prompt` says who is speaking, `tools` is what they can do
//! about it, `brain` keeps it all from ever holding anybody up, and `lore` lets the model
//! have a hand in the six centuries before the story starts. `quill` has what is written put in
//! the words of whoever wrote it, `signs` asks whoever keeps a business what stands over its door, and `counsel` asks those who
//! decide things before they do. `iron` and `clockwork` are what a mind is told of weapons, and of being one of those who were made; `theirs` is
//! what one that was born can do about one of those. And `agent` is somebody's whole mind: True LLM Mode, for one person at a time.
pub mod agent;
pub mod brain;
pub mod calls;
pub mod clockwork;
pub mod counsel;
pub mod iron;
pub mod lore;
pub mod prompt;
pub mod quill;
pub mod signs;
pub mod theirs;
pub mod tools;
pub mod wire;
